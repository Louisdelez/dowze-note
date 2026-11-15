//! Backend mémoire, toutes cibles (dont `wasm32`) : mêmes règles que SQLite, données en
//! `BTreeMap`. Chaque écriture marque les lignes touchées ; [`MemStore::take_changes`] produit
//! le lot de lignes à persister (IndexedDB sur le web, voir `idb`), et
//! [`MemStore::from_records`] recharge une base persistée.

use std::collections::{BTreeMap, BTreeSet};

use nb_model::ids::{AssetHash, OpId, Uuid};
use nb_model::op::{Op, Payload};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::store::{decode_op, encode_op, filter_sort, sha512, sort_organizers, Store};
use crate::types::*;

const MAX_SEARCHES: usize = 20;

/// Table persistée (un object store IndexedDB par table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Table {
    /// État global.
    Library,
    /// Espaces de travail.
    Workspace,
    /// Organiseurs.
    Organizer,
    /// Résumés de notes.
    Note,
    /// Journal d'ops.
    Op,
    /// Instantanés.
    Snapshot,
    /// Assets.
    Asset,
    /// Vignettes.
    Thumbnail,
    /// Flux audio.
    AudioStream,
    /// Segments audio.
    AudioSegment,
    /// Mutations en attente.
    Mutation,
    /// Réglages.
    Setting,
    /// Recherches récentes.
    Search,
}

impl Table {
    /// Toutes les tables.
    pub const ALL: [Table; 13] = [
        Table::Library,
        Table::Workspace,
        Table::Organizer,
        Table::Note,
        Table::Op,
        Table::Snapshot,
        Table::Asset,
        Table::Thumbnail,
        Table::AudioStream,
        Table::AudioSegment,
        Table::Mutation,
        Table::Setting,
        Table::Search,
    ];

    /// Nom de l'object store.
    pub fn name(self) -> &'static str {
        match self {
            Table::Library => "library",
            Table::Workspace => "workspace",
            Table::Organizer => "organizer",
            Table::Note => "note",
            Table::Op => "op",
            Table::Snapshot => "snapshot",
            Table::Asset => "asset",
            Table::Thumbnail => "thumbnail",
            Table::AudioStream => "audioStream",
            Table::AudioSegment => "audioSegment",
            Table::Mutation => "mutation",
            Table::Setting => "setting",
            Table::Search => "recentSearch",
        }
    }
}

/// Ligne à écrire (`Some`) ou à effacer (`None`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Table.
    pub table: Table,
    /// Clé encodée.
    pub key: Vec<u8>,
    /// Valeur encodée, ou `None` pour une suppression.
    pub value: Option<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct OpRow {
    note: NoteId,
    id: OpId,
    seq: u32,
    time: i64,
    server_seq: Option<u64>,
    upload: UploadState,
    bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct AssetRow {
    mime: String,
    upload: UploadState,
    bytes: Vec<u8>,
}

fn enc<T: Serialize + ?Sized>(v: &T) -> Vec<u8> {
    postcard::to_allocvec(v).expect("sérialisation en mémoire")
}

fn dec<T: DeserializeOwned>(b: &[u8]) -> Result<T> {
    postcard::from_bytes(b).map_err(|e| StoreError::Corrupt(e.to_string()))
}

/// Stockage en mémoire.
#[derive(Clone, Debug, Default)]
pub struct MemStore {
    library: LibraryState,
    workspaces: BTreeMap<Uuid, Workspace>,
    organizers: BTreeMap<Uuid, Organizer>,
    notes: BTreeMap<NoteId, NoteSummary>,
    ops: BTreeMap<u64, OpRow>,
    op_index: BTreeMap<(NoteId, OpId), u64>,
    next_local: u64,
    snapshots: BTreeMap<(NoteId, u64), (i64, Vec<u8>)>,
    assets: BTreeMap<AssetHash, AssetRow>,
    thumbnails: BTreeMap<NoteId, Thumbnail>,
    streams: BTreeMap<Uuid, AudioStream>,
    segments: BTreeMap<(Uuid, i64, Uuid), Vec<u8>>,
    mutations: BTreeMap<Uuid, Mutation>,
    settings: BTreeMap<String, Vec<u8>>,
    searches: BTreeMap<String, (String, i64)>,
    dirty: BTreeSet<(Table, Vec<u8>)>,
}

impl MemStore {
    /// Base vide.
    pub fn new() -> Self {
        Self::default()
    }

    fn mark<K: Serialize + ?Sized>(&mut self, t: Table, key: &K) {
        self.dirty.insert((t, enc(key)));
    }

    fn row_value(&self, t: Table, key: &[u8]) -> Result<Option<Vec<u8>>> {
        Ok(match t {
            Table::Library => Some(enc(&self.library)),
            Table::Workspace => self.workspaces.get(&dec::<Uuid>(key)?).map(enc),
            Table::Organizer => self.organizers.get(&dec::<Uuid>(key)?).map(enc),
            Table::Note => self.notes.get(&dec::<Uuid>(key)?).map(enc),
            Table::Op => self.ops.get(&dec::<u64>(key)?).map(enc),
            Table::Snapshot => self.snapshots.get(&dec::<(NoteId, u64)>(key)?).map(enc),
            Table::Asset => self.assets.get(&dec::<AssetHash>(key)?).map(enc),
            Table::Thumbnail => self.thumbnails.get(&dec::<Uuid>(key)?).map(enc),
            Table::AudioStream => self.streams.get(&dec::<Uuid>(key)?).map(enc),
            Table::AudioSegment => self.segments.get(&dec::<(Uuid, i64, Uuid)>(key)?).map(|v| enc(v.as_slice())),
            Table::Mutation => self.mutations.get(&dec::<Uuid>(key)?).map(enc),
            Table::Setting => self.settings.get(&dec::<String>(key)?).map(|v| enc(v.as_slice())),
            Table::Search => self.searches.get(&dec::<String>(key)?).map(enc),
        })
    }

    /// Lignes modifiées depuis le dernier appel (à persister dans une seule transaction).
    pub fn take_changes(&mut self) -> Result<Vec<Change>> {
        let dirty = core::mem::take(&mut self.dirty);
        dirty.into_iter().map(|(table, key)| Ok(Change { value: self.row_value(table, &key)?, table, key })).collect()
    }

    /// Remet des lignes dans l'état « à persister » (écriture échouée).
    pub fn remark(&mut self, changes: &[Change]) {
        for c in changes {
            self.dirty.insert((c.table, c.key.clone()));
        }
    }

    /// Toutes les lignes (export complet).
    pub fn records(&self) -> Result<Vec<Change>> {
        let mut keys: Vec<(Table, Vec<u8>)> = vec![(Table::Library, enc(&()))];
        keys.extend(self.workspaces.keys().map(|k| (Table::Workspace, enc(k))));
        keys.extend(self.organizers.keys().map(|k| (Table::Organizer, enc(k))));
        keys.extend(self.notes.keys().map(|k| (Table::Note, enc(k))));
        keys.extend(self.ops.keys().map(|k| (Table::Op, enc(k))));
        keys.extend(self.snapshots.keys().map(|k| (Table::Snapshot, enc(k))));
        keys.extend(self.assets.keys().map(|k| (Table::Asset, enc(k))));
        keys.extend(self.thumbnails.keys().map(|k| (Table::Thumbnail, enc(k))));
        keys.extend(self.streams.keys().map(|k| (Table::AudioStream, enc(k))));
        keys.extend(self.segments.keys().map(|k| (Table::AudioSegment, enc(k))));
        keys.extend(self.mutations.keys().map(|k| (Table::Mutation, enc(k))));
        keys.extend(self.settings.keys().map(|k| (Table::Setting, enc(k))));
        keys.extend(self.searches.keys().map(|k| (Table::Search, enc(k))));
        keys.into_iter().map(|(table, key)| Ok(Change { value: self.row_value(table, &key)?, table, key })).collect()
    }

    /// Recharge une base à partir de lignes persistées.
    pub fn from_records(records: impl IntoIterator<Item = (Table, Vec<u8>, Vec<u8>)>) -> Result<Self> {
        let mut s = MemStore::default();
        for (t, k, v) in records {
            match t {
                Table::Library => s.library = dec(&v)?,
                Table::Workspace => {
                    s.workspaces.insert(dec(&k)?, dec(&v)?);
                }
                Table::Organizer => {
                    s.organizers.insert(dec(&k)?, dec(&v)?);
                }
                Table::Note => {
                    s.notes.insert(dec(&k)?, dec(&v)?);
                }
                Table::Op => {
                    let ls: u64 = dec(&k)?;
                    let row: OpRow = dec(&v)?;
                    s.op_index.insert((row.note, row.id), ls);
                    s.next_local = s.next_local.max(ls);
                    s.ops.insert(ls, row);
                }
                Table::Snapshot => {
                    s.snapshots.insert(dec(&k)?, dec(&v)?);
                }
                Table::Asset => {
                    s.assets.insert(dec(&k)?, dec(&v)?);
                }
                Table::Thumbnail => {
                    s.thumbnails.insert(dec(&k)?, dec(&v)?);
                }
                Table::AudioStream => {
                    s.streams.insert(dec(&k)?, dec(&v)?);
                }
                Table::AudioSegment => {
                    s.segments.insert(dec(&k)?, dec(&v)?);
                }
                Table::Mutation => {
                    s.mutations.insert(dec(&k)?, dec(&v)?);
                }
                Table::Setting => {
                    s.settings.insert(dec(&k)?, dec(&v)?);
                }
                Table::Search => {
                    s.searches.insert(dec(&k)?, dec(&v)?);
                }
            }
        }
        Ok(s)
    }

    fn update_op(&mut self, note: NoteId, id: OpId, f: impl FnOnce(&mut Op, &mut OpRow)) -> Result<bool> {
        let Some(ls) = self.op_index.get(&(note, id)).copied() else { return Ok(false) };
        let row = self.ops.get_mut(&ls).expect("index cohérent");
        let mut op = decode_op(&row.bytes)?;
        f(&mut op, row);
        row.bytes = encode_op(&op);
        row.time = op.time();
        self.mark(Table::Op, &ls);
        Ok(true)
    }
}

impl Store for MemStore {
    fn library_state(&self) -> Result<LibraryState> {
        Ok(self.library.clone())
    }

    fn set_library_state(&mut self, s: &LibraryState) -> Result<()> {
        self.library = s.clone();
        self.mark(Table::Library, &());
        Ok(())
    }

    fn put_workspace(&mut self, w: &Workspace) -> Result<()> {
        self.workspaces.insert(w.id, w.clone());
        self.mark(Table::Workspace, &w.id);
        Ok(())
    }

    fn workspaces(&self) -> Result<Vec<Workspace>> {
        Ok(self.workspaces.values().cloned().collect())
    }

    fn delete_workspace(&mut self, id: Uuid) -> Result<()> {
        self.workspaces.remove(&id);
        self.mark(Table::Workspace, &id);
        Ok(())
    }

    fn put_organizer(&mut self, o: &Organizer) -> Result<()> {
        self.organizers.insert(o.id, o.clone());
        self.mark(Table::Organizer, &o.id);
        Ok(())
    }

    fn organizer(&self, id: Uuid) -> Result<Option<Organizer>> {
        Ok(self.organizers.get(&id).cloned())
    }

    fn organizers(&self, workspace: Option<Uuid>) -> Result<Vec<Organizer>> {
        let mut v: Vec<Organizer> = self.organizers.values().filter(|o| workspace.is_none_or(|w| o.workspace == w)).cloned().collect();
        sort_organizers(&mut v);
        Ok(v)
    }

    fn delete_organizer(&mut self, id: Uuid, now: i64) -> Result<()> {
        let Some(o) = self.organizers.remove(&id) else { return Ok(()) };
        self.mark(Table::Organizer, &id);
        let children: Vec<Uuid> = self.organizers.values().filter(|c| c.parent == Some(id)).map(|c| c.id).collect();
        for c in children {
            let x = self.organizers.get_mut(&c).expect("présent");
            x.parent = o.parent;
            x.updated_at = now;
            self.mark(Table::Organizer, &c);
        }
        let notes: Vec<NoteId> = self.notes.values().filter(|n| n.organizer == Some(id)).map(|n| n.id).collect();
        for n in notes {
            let x = self.notes.get_mut(&n).expect("présente");
            x.organizer = o.parent;
            x.updated_at = now;
            self.mark(Table::Note, &n);
        }
        Ok(())
    }

    fn put_note(&mut self, n: &NoteSummary) -> Result<()> {
        self.notes.insert(n.id, n.clone());
        self.mark(Table::Note, &n.id);
        Ok(())
    }

    fn note(&self, id: NoteId) -> Result<Option<NoteSummary>> {
        Ok(self.notes.get(&id).cloned())
    }

    fn list_notes(&self, filter: &NoteFilter, sort: NoteSort) -> Result<Vec<NoteSummary>> {
        Ok(filter_sort(self.notes.values().cloned().collect(), filter, sort))
    }

    fn purge_note(&mut self, id: NoteId) -> Result<()> {
        self.notes.remove(&id);
        self.mark(Table::Note, &id);
        let ops: Vec<(OpId, u64)> = self.op_index.range((id, OpId::ZERO)..).take_while(|((n, _), _)| *n == id).map(|((_, o), ls)| (*o, *ls)).collect();
        for (o, ls) in ops {
            self.op_index.remove(&(id, o));
            self.ops.remove(&ls);
            self.mark(Table::Op, &ls);
        }
        let snaps: Vec<(NoteId, u64)> = self.snapshots.range((id, 0)..=(id, u64::MAX)).map(|(k, _)| *k).collect();
        for k in snaps {
            self.snapshots.remove(&k);
            self.mark(Table::Snapshot, &k);
        }
        self.thumbnails.remove(&id);
        self.mark(Table::Thumbnail, &id);
        let streams: Vec<Uuid> = self.streams.values().filter(|s| s.note == id).map(|s| s.id).collect();
        for s in streams {
            self.remove_audio_stream(s)?;
        }
        Ok(())
    }

    fn append_ops(&mut self, note: NoteId, ops: &[Op], upload: UploadState) -> Result<usize> {
        let mut n = 0;
        for op in ops.iter().filter(|o| !o.is_transient()) {
            if self.op_index.contains_key(&(note, op.id)) {
                continue;
            }
            self.next_local += 1;
            let ls = self.next_local;
            self.op_index.insert((note, op.id), ls);
            self.ops.insert(ls, OpRow { note, id: op.id, seq: op.seq, time: op.time(), server_seq: None, upload, bytes: encode_op(op) });
            self.mark(Table::Op, &ls);
            n += 1;
        }
        // Références d'assets relevées à l'écriture (ops locales et distantes).
        let metas = crate::store::asset_metas(ops);
        if !metas.is_empty() {
            self.add_asset_refs(note, &metas)?;
        }
        Ok(n)
    }

    fn ops_after(&self, note: NoteId, after: u64) -> Result<Vec<StoredOp>> {
        self.ops
            .range(after + 1..)
            .filter(|(_, r)| r.note == note)
            .map(|(ls, r)| Ok(StoredOp { op: decode_op(&r.bytes)?, server_seq: r.server_seq, upload: r.upload, local_seq: *ls }))
            .collect()
    }

    fn tail_size(&self, note: NoteId, after: u64) -> Result<(u64, u64)> {
        let mut c = 0;
        let mut b = 0;
        for r in self.ops.range(after + 1..).map(|(_, r)| r).filter(|r| r.note == note) {
            c += 1;
            b += r.bytes.len() as u64;
        }
        Ok((c, b))
    }

    fn notes_with_pending_ops(&self) -> Result<Vec<NoteId>> {
        let set: std::collections::BTreeSet<NoteId> = self.ops.values().filter(|r| r.upload == UploadState::Pending).map(|r| r.note).collect();
        Ok(set.into_iter().collect())
    }

    fn pending_ops(&self, note: NoteId) -> Result<Vec<Op>> {
        self.ops.values().filter(|r| r.note == note && r.upload == UploadState::Pending).map(|r| decode_op(&r.bytes)).collect()
    }

    fn mark_uploaded(&mut self, note: NoteId, receipts: &[OpReceipt]) -> Result<()> {
        for r in receipts {
            self.update_op(note, r.id, |op, row| {
                if r.server_time.is_some() {
                    op.server_time = r.server_time;
                }
                row.upload = UploadState::Uploaded;
                if r.server_seq.is_some() {
                    row.server_seq = r.server_seq;
                }
            })?;
        }
        Ok(())
    }

    fn rewrite_pending_ops(&mut self, note: NoteId, changes: &[(OpId, Op)]) -> Result<usize> {
        // Tout vérifier avant d'écrire (atomicité).
        for (old, new) in changes {
            if old != &new.id && self.op_index.contains_key(&(note, new.id)) {
                return Err(StoreError::Corrupt(format!("identifiant {} déjà utilisé", new.id)));
            }
        }
        let mut n = 0;
        for (old, new) in changes {
            let Some(ls) = self.op_index.get(&(note, *old)).copied() else { continue };
            let row = self.ops.get_mut(&ls).expect("index cohérent");
            if row.upload != UploadState::Pending {
                continue;
            }
            row.id = new.id;
            row.seq = new.seq;
            row.time = new.time();
            row.bytes = encode_op(new);
            self.op_index.remove(&(note, *old));
            self.op_index.insert((note, new.id), ls);
            self.mark(Table::Op, &ls);
            n += 1;
        }
        Ok(n)
    }

    fn neutralize_op(&mut self, note: NoteId, id: OpId) -> Result<()> {
        if self.update_op(note, id, |op, row| {
            op.payload = Payload::Neutralized;
            row.upload = UploadState::Uploaded;
        })? {
            Ok(())
        } else {
            Err(StoreError::NotFound("op"))
        }
    }

    fn prune_ops(&mut self, note: NoteId, through: u64, before: i64) -> Result<u64> {
        let victims: Vec<(u64, OpId)> = self
            .ops
            .range(..=through)
            .filter(|(_, r)| r.note == note && r.upload == UploadState::Uploaded && r.time < before)
            .map(|(ls, r)| (*ls, r.id))
            .collect();
        for (ls, id) in &victims {
            self.ops.remove(ls);
            self.op_index.remove(&(note, *id));
            self.mark(Table::Op, ls);
        }
        Ok(victims.len() as u64)
    }

    fn put_snapshot(&mut self, note: NoteId, s: &SnapshotRecord, keep: usize) -> Result<()> {
        self.snapshots.insert((note, s.covered), (s.created_at, s.bytes.clone()));
        self.mark(Table::Snapshot, &(note, s.covered));
        let keys: Vec<(NoteId, u64)> = self.snapshots.range((note, 0)..=(note, u64::MAX)).map(|(k, _)| *k).collect();
        let excess = keys.len().saturating_sub(keep.max(1));
        for k in keys.into_iter().take(excess) {
            self.snapshots.remove(&k);
            self.mark(Table::Snapshot, &k);
        }
        Ok(())
    }

    fn latest_snapshot(&self, note: NoteId) -> Result<Option<SnapshotRecord>> {
        Ok(self
            .snapshots
            .range((note, 0)..=(note, u64::MAX))
            .next_back()
            .map(|((_, covered), (created_at, bytes))| SnapshotRecord { covered: *covered, created_at: *created_at, bytes: bytes.clone() }))
    }

    fn put_asset(&mut self, bytes: &[u8], mime: &str) -> Result<AssetHash> {
        let h = sha512(bytes);
        if let std::collections::btree_map::Entry::Vacant(e) = self.assets.entry(h) {
            e.insert(AssetRow { mime: mime.to_owned(), upload: UploadState::Pending, bytes: bytes.to_vec() });
            self.mark(Table::Asset, &h);
        }
        Ok(h)
    }

    fn asset(&self, hash: &AssetHash) -> Result<Option<Vec<u8>>> {
        Ok(self.assets.get(hash).map(|a| a.bytes.clone()))
    }

    fn asset_info(&self, hash: &AssetHash) -> Result<Option<AssetInfo>> {
        Ok(self.assets.get(hash).map(|a| AssetInfo { hash: *hash, mime: a.mime.clone(), size: a.bytes.len() as u64, upload: a.upload }))
    }

    fn set_asset_upload(&mut self, hash: &AssetHash, state: UploadState) -> Result<()> {
        if let Some(a) = self.assets.get_mut(hash) {
            a.upload = state;
            self.mark(Table::Asset, hash);
        }
        Ok(())
    }

    fn pending_assets(&self) -> Result<Vec<AssetInfo>> {
        let mut v: Vec<AssetInfo> = self
            .assets
            .iter()
            .filter(|(_, a)| a.upload == UploadState::Pending)
            .map(|(h, a)| AssetInfo { hash: *h, mime: a.mime.clone(), size: a.bytes.len() as u64, upload: a.upload })
            .collect();
        v.sort_by_key(|a| a.hash.to_bytes());
        Ok(v)
    }

    fn put_thumbnail(&mut self, t: &Thumbnail) -> Result<bool> {
        if self.thumbnails.get(&t.note).is_some_and(|c| c.timestamp > t.timestamp) {
            return Ok(false);
        }
        self.thumbnails.insert(t.note, t.clone());
        self.mark(Table::Thumbnail, &t.note);
        Ok(true)
    }

    fn thumbnail(&self, note: NoteId) -> Result<Option<Thumbnail>> {
        Ok(self.thumbnails.get(&note).cloned())
    }

    fn set_thumbnail_upload(&mut self, note: NoteId, state: UploadState) -> Result<()> {
        if let Some(t) = self.thumbnails.get_mut(&note) {
            t.upload = state;
            self.mark(Table::Thumbnail, &note);
        }
        Ok(())
    }

    fn pending_thumbnails(&self) -> Result<Vec<NoteId>> {
        Ok(self.thumbnails.values().filter(|t| t.upload == UploadState::Pending).map(|t| t.note).collect())
    }

    fn create_audio_stream(&mut self, s: &AudioStream) -> Result<()> {
        self.streams.insert(s.id, s.clone());
        self.mark(Table::AudioStream, &s.id);
        Ok(())
    }

    fn append_audio_segment(&mut self, stream: Uuid, segment: Uuid, timestamp: i64, data: &[u8], duration_ms: u64) -> Result<()> {
        let s = self.streams.get_mut(&stream).ok_or(StoreError::NotFound("flux audio"))?;
        s.last_update = timestamp;
        s.total_ms += duration_ms;
        self.mark(Table::AudioStream, &stream);
        if !self.segments.keys().any(|(_, _, id)| *id == segment) {
            self.segments.insert((stream, timestamp, segment), data.to_vec());
            self.mark(Table::AudioSegment, &(stream, timestamp, segment));
        }
        Ok(())
    }

    fn audio_streams(&self, note: Option<NoteId>) -> Result<Vec<AudioStream>> {
        Ok(self.streams.values().filter(|s| note.is_none_or(|n| s.note == n)).cloned().collect())
    }

    fn audio_data(&self, stream: Uuid) -> Result<Vec<u8>> {
        let lo = (stream, i64::MIN, Uuid::NIL);
        let hi = (stream, i64::MAX, Uuid(u128::MAX));
        Ok(self.segments.range(lo..=hi).flat_map(|(_, d)| d.iter().copied()).collect())
    }

    fn remove_audio_stream(&mut self, stream: Uuid) -> Result<()> {
        self.streams.remove(&stream);
        self.mark(Table::AudioStream, &stream);
        let lo = (stream, i64::MIN, Uuid::NIL);
        let hi = (stream, i64::MAX, Uuid(u128::MAX));
        let keys: Vec<(Uuid, i64, Uuid)> = self.segments.range(lo..=hi).map(|(k, _)| *k).collect();
        for k in keys {
            self.segments.remove(&k);
            self.mark(Table::AudioSegment, &k);
        }
        Ok(())
    }

    fn enqueue_mutation(&mut self, m: &Mutation) -> Result<()> {
        if let std::collections::btree_map::Entry::Vacant(e) = self.mutations.entry(m.key) {
            e.insert(m.clone());
            self.mark(Table::Mutation, &m.key);
        }
        Ok(())
    }

    fn pending_mutations(&self) -> Result<Vec<Mutation>> {
        let mut v: Vec<Mutation> = self.mutations.values().cloned().collect();
        v.sort_by(|a, b| a.timestamp.cmp(&b.timestamp).then(a.key.0.to_be_bytes().cmp(&b.key.0.to_be_bytes())));
        Ok(v)
    }

    fn remove_mutations(&mut self, keys: &[Uuid]) -> Result<()> {
        for k in keys {
            self.mutations.remove(k);
            self.mark(Table::Mutation, k);
        }
        Ok(())
    }

    fn set_setting(&mut self, key: &str, value: &[u8]) -> Result<()> {
        self.settings.insert(key.to_owned(), value.to_vec());
        self.mark(Table::Setting, key);
        Ok(())
    }

    fn setting(&self, key: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.settings.get(key).cloned())
    }

    fn settings_with_prefix(&self, prefix: &str) -> Result<Vec<(String, Vec<u8>)>> {
        Ok(self.settings.range(prefix.to_owned()..).take_while(|(k, _)| k.starts_with(prefix)).map(|(k, v)| (k.clone(), v.clone())).collect())
    }

    fn delete_setting(&mut self, key: &str) -> Result<()> {
        self.settings.remove(key);
        self.mark(Table::Setting, key);
        Ok(())
    }

    fn add_recent_search(&mut self, query: &str, at: i64) -> Result<()> {
        let q = query.trim();
        if q.is_empty() {
            return Ok(());
        }
        let k = q.to_lowercase();
        self.searches.insert(k.clone(), (q.to_owned(), at));
        self.mark(Table::Search, &k);
        let mut all: Vec<(String, i64)> = self.searches.iter().map(|(k, (_, at))| (k.clone(), *at)).collect();
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (k, _) in all.into_iter().skip(MAX_SEARCHES) {
            self.searches.remove(&k);
            self.mark(Table::Search, &k);
        }
        Ok(())
    }

    fn recent_searches(&self, limit: usize) -> Result<Vec<String>> {
        let mut all: Vec<(&String, &(String, i64))> = self.searches.iter().collect();
        all.sort_by(|a, b| b.1 .1.cmp(&a.1 .1).then(a.0.cmp(b.0)));
        Ok(all.into_iter().take(limit).map(|(_, (q, _))| q.clone()).collect())
    }

    fn clear_recent_searches(&mut self) -> Result<()> {
        let keys: Vec<String> = self.searches.keys().cloned().collect();
        for k in keys {
            self.searches.remove(&k);
            self.mark(Table::Search, &k);
        }
        Ok(())
    }
}
