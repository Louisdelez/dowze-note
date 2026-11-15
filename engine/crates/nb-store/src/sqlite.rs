//! Backend natif : SQLite (rusqlite, SQLite embarqué), mode WAL, migrations versionnées.
//!
//! Une table par store de `persistance.md` §2.2, mêmes clés et index. Identifiants en BLOB
//! (UUID 16 octets, SHA-512 64 octets), ops en BLOB postcard.

use std::path::Path;

use nb_model::ids::{AssetHash, OpId, SiteId, Uuid};
use nb_model::op::{Op, Payload};
use rusqlite::{params, Connection, OptionalExtension, Transaction};

use crate::store::{decode_op, encode_op, filter_sort, sha512, sort_organizers, Store};
use crate::types::*;

/// Version du schéma (`PRAGMA user_version`).
pub const SCHEMA_VERSION: u32 = 1;

/// Migrations, dans l'ordre : la migration *i* fait passer de la version *i* à *i + 1*.
const MIGRATIONS: &[&str] = &[r#"
CREATE TABLE library (id INTEGER PRIMARY KEY CHECK (id = 1), state BLOB NOT NULL);
CREATE TABLE workspace (id BLOB PRIMARY KEY, kind INTEGER NOT NULL, name TEXT NOT NULL, updated_at INTEGER NOT NULL);
CREATE TABLE organizer (
  id BLOB PRIMARY KEY, kind INTEGER NOT NULL, title TEXT NOT NULL, parent_id BLOB, workspace_id BLOB NOT NULL,
  color TEXT, emoji TEXT, locked INTEGER NOT NULL DEFAULT 0, sibling_order REAL NOT NULL, updated_at INTEGER NOT NULL);
CREATE INDEX organizer_workspace ON organizer(workspace_id);
CREATE INDEX organizer_parent ON organizer(parent_id);
CREATE INDEX organizer_kind ON organizer(kind);
CREATE INDEX organizer_locked ON organizer(locked);
CREATE TABLE note (
  id BLOB PRIMARY KEY, title TEXT NOT NULL, organizer_id BLOB, workspace_id BLOB NOT NULL,
  created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, last_opened INTEGER, deleted_at INTEGER,
  favorite INTEGER NOT NULL DEFAULT 0, has_recordings INTEGER NOT NULL DEFAULT 0, page_count INTEGER NOT NULL DEFAULT 0,
  preview TEXT NOT NULL DEFAULT '', legacy_note_id BLOB);
CREATE INDEX note_workspace ON note(workspace_id);
CREATE INDEX note_organizer ON note(organizer_id);
CREATE INDEX note_favorite ON note(favorite);
CREATE INDEX note_recordings ON note(has_recordings);
CREATE INDEX note_deleted ON note(deleted_at);
CREATE INDEX note_opened ON note(last_opened);
CREATE TABLE op (
  local_seq INTEGER PRIMARY KEY AUTOINCREMENT, note_id BLOB NOT NULL, site INTEGER NOT NULL, counter INTEGER NOT NULL,
  seq INTEGER NOT NULL, time INTEGER NOT NULL, server_seq INTEGER, upload INTEGER NOT NULL, bytes BLOB NOT NULL,
  UNIQUE (note_id, site, counter));
CREATE INDEX op_note ON op(note_id, local_seq);
CREATE INDEX op_upload ON op(note_id, upload);
CREATE TABLE snapshot (note_id BLOB NOT NULL, covered INTEGER NOT NULL, created_at INTEGER NOT NULL, bytes BLOB NOT NULL,
  PRIMARY KEY (note_id, covered));
CREATE TABLE asset (hash BLOB PRIMARY KEY, mime TEXT NOT NULL, size INTEGER NOT NULL, upload INTEGER NOT NULL, bytes BLOB NOT NULL);
CREATE INDEX asset_upload ON asset(upload);
CREATE TABLE thumbnail (note_id BLOB PRIMARY KEY, site INTEGER NOT NULL, timestamp INTEGER NOT NULL, png BLOB NOT NULL,
  upload INTEGER NOT NULL);
CREATE INDEX thumbnail_upload ON thumbnail(upload);
CREATE TABLE audio_stream (id BLOB PRIMARY KEY, note_id BLOB NOT NULL, start_time INTEGER NOT NULL,
  last_update INTEGER NOT NULL, mime TEXT NOT NULL, total_ms INTEGER NOT NULL);
CREATE INDEX audio_stream_note ON audio_stream(note_id);
CREATE INDEX audio_stream_update ON audio_stream(last_update);
CREATE TABLE audio_segment (id BLOB PRIMARY KEY, stream_id BLOB NOT NULL REFERENCES audio_stream(id) ON DELETE CASCADE,
  timestamp INTEGER NOT NULL, data BLOB NOT NULL);
CREATE INDEX audio_segment_stream ON audio_segment(stream_id, timestamp);
CREATE TABLE mutation (key BLOB PRIMARY KEY, timestamp INTEGER NOT NULL, kind TEXT NOT NULL, payload BLOB NOT NULL);
CREATE INDEX mutation_timestamp ON mutation(timestamp);
CREATE TABLE setting (key TEXT PRIMARY KEY, value BLOB NOT NULL);
CREATE TABLE recent_search (key TEXT PRIMARY KEY, query TEXT NOT NULL, at INTEGER NOT NULL);
CREATE INDEX recent_search_at ON recent_search(at);
"#];

const MAX_SEARCHES: usize = 20;

/// Stockage SQLite.
pub struct SqliteStore {
    conn: Connection,
}

fn sql(e: rusqlite::Error) -> StoreError {
    StoreError::Sqlite(e.to_string())
}

fn uid(u: Uuid) -> [u8; 16] {
    u.0.to_be_bytes()
}

fn uid_from(b: Vec<u8>) -> Result<Uuid> {
    let a: [u8; 16] = b.try_into().map_err(|_| StoreError::Corrupt("UUID".into()))?;
    Ok(Uuid(u128::from_be_bytes(a)))
}

fn opt_uid(b: Option<Vec<u8>>) -> Result<Option<Uuid>> {
    b.map(uid_from).transpose()
}

fn hash_from(b: Vec<u8>) -> Result<AssetHash> {
    let a: [u8; 64] = b.try_into().map_err(|_| StoreError::Corrupt("SHA-512".into()))?;
    Ok(AssetHash::from_bytes(&a))
}

fn ws_kind(k: WorkspaceKind) -> i64 {
    match k {
        WorkspaceKind::Private => 0,
        WorkspaceKind::SharedWithMe => 1,
        WorkspaceKind::Team => 2,
    }
}

fn ws_kind_from(k: i64) -> WorkspaceKind {
    match k {
        1 => WorkspaceKind::SharedWithMe,
        2 => WorkspaceKind::Team,
        _ => WorkspaceKind::Private,
    }
}

fn org_kind(k: OrganizerKind) -> i64 {
    match k {
        OrganizerKind::Folder => 0,
        OrganizerKind::Subject => 1,
        OrganizerKind::Divider => 2,
    }
}

fn org_kind_from(k: i64) -> OrganizerKind {
    match k {
        1 => OrganizerKind::Subject,
        2 => OrganizerKind::Divider,
        _ => OrganizerKind::Folder,
    }
}

const NOTE_COLS: &str = "id, title, organizer_id, workspace_id, created_at, updated_at, last_opened, deleted_at, favorite, has_recordings, page_count, preview, legacy_note_id";

fn note_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<(Vec<u8>, NoteSummaryRaw)> {
    Ok((
        r.get(0)?,
        NoteSummaryRaw {
            title: r.get(1)?,
            organizer: r.get(2)?,
            workspace: r.get(3)?,
            created_at: r.get(4)?,
            updated_at: r.get(5)?,
            last_opened: r.get(6)?,
            deleted_at: r.get(7)?,
            favorite: r.get(8)?,
            has_recordings: r.get(9)?,
            page_count: r.get(10)?,
            preview: r.get(11)?,
            legacy: r.get(12)?,
        },
    ))
}

struct NoteSummaryRaw {
    title: String,
    organizer: Option<Vec<u8>>,
    workspace: Vec<u8>,
    created_at: i64,
    updated_at: i64,
    last_opened: Option<i64>,
    deleted_at: Option<i64>,
    favorite: bool,
    has_recordings: bool,
    page_count: i64,
    preview: String,
    legacy: Option<Vec<u8>>,
}

impl NoteSummaryRaw {
    fn into_summary(self, id: Vec<u8>) -> Result<NoteSummary> {
        Ok(NoteSummary {
            id: uid_from(id)?,
            title: self.title,
            organizer: opt_uid(self.organizer)?,
            workspace: uid_from(self.workspace)?,
            created_at: self.created_at,
            updated_at: self.updated_at,
            last_opened: self.last_opened,
            deleted_at: self.deleted_at,
            favorite: self.favorite,
            has_recordings: self.has_recordings,
            page_count: self.page_count as u32,
            preview: self.preview,
            legacy_note_id: opt_uid(self.legacy)?,
        })
    }
}

impl SqliteStore {
    /// Ouvre (ou crée) une base fichier : WAL, `synchronous = NORMAL` (aucune perte en cas
    /// d'arrêt brutal de l'application ; les dernières transactions peuvent être perdues sur
    /// coupure de courant), clés étrangères, migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path).map_err(sql)?;
        conn.pragma_update(None, "journal_mode", "WAL").map_err(sql)?;
        Self::init(conn)
    }

    /// Base en mémoire (tests).
    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory().map_err(sql)?)
    }

    fn init(mut conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "synchronous", "NORMAL").map_err(sql)?;
        conn.pragma_update(None, "foreign_keys", "ON").map_err(sql)?;
        conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(sql)?;
        let version: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(sql)?;
        if version > SCHEMA_VERSION {
            return Err(StoreError::TooNew { found: version, supported: SCHEMA_VERSION });
        }
        for (i, m) in MIGRATIONS.iter().enumerate().skip(version as usize) {
            let tx = conn.transaction().map_err(sql)?;
            tx.execute_batch(m).map_err(sql)?;
            tx.pragma_update(None, "user_version", (i + 1) as u32).map_err(sql)?;
            tx.commit().map_err(sql)?;
        }
        Ok(SqliteStore { conn })
    }

    /// Version du schéma de la base ouverte.
    pub fn schema_version(&self) -> Result<u32> {
        self.conn.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(sql)
    }

    /// Contrôle d'intégrité SQLite (`PRAGMA integrity_check`).
    pub fn integrity_check(&self) -> Result<bool> {
        let r: String = self.conn.pragma_query_value(None, "integrity_check", |r| r.get(0)).map_err(sql)?;
        Ok(r == "ok")
    }

    fn tx(&mut self) -> Result<Transaction<'_>> {
        self.conn.transaction().map_err(sql)
    }

    fn update_op(tx: &Transaction<'_>, note: NoteId, id: OpId, f: impl FnOnce(&mut Op)) -> Result<bool> {
        let row: Option<Vec<u8>> = tx
            .query_row(
                "SELECT bytes FROM op WHERE note_id = ?1 AND site = ?2 AND counter = ?3",
                params![uid(note), id.site.0, id.counter],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        let Some(bytes) = row else { return Ok(false) };
        let mut op = decode_op(&bytes)?;
        f(&mut op);
        tx.execute(
            "UPDATE op SET bytes = ?4, time = ?5 WHERE note_id = ?1 AND site = ?2 AND counter = ?3",
            params![uid(note), id.site.0, id.counter, encode_op(&op), op.time()],
        )
        .map_err(sql)?;
        Ok(true)
    }
}

impl Store for SqliteStore {
    fn library_state(&self) -> Result<LibraryState> {
        let b: Option<Vec<u8>> = self.conn.query_row("SELECT state FROM library WHERE id = 1", [], |r| r.get(0)).optional().map_err(sql)?;
        match b {
            Some(b) => postcard::from_bytes(&b).map_err(|e| StoreError::Corrupt(e.to_string())),
            None => Ok(LibraryState::default()),
        }
    }

    fn set_library_state(&mut self, s: &LibraryState) -> Result<()> {
        let b = postcard::to_allocvec(s).map_err(|e| StoreError::Corrupt(e.to_string()))?;
        self.conn.execute("INSERT OR REPLACE INTO library (id, state) VALUES (1, ?1)", params![b]).map_err(sql)?;
        Ok(())
    }

    fn put_workspace(&mut self, w: &Workspace) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO workspace (id, kind, name, updated_at) VALUES (?1, ?2, ?3, ?4)",
                params![uid(w.id), ws_kind(w.kind), w.name, w.updated_at],
            )
            .map_err(sql)?;
        Ok(())
    }

    fn workspaces(&self) -> Result<Vec<Workspace>> {
        let mut st = self.conn.prepare_cached("SELECT id, kind, name, updated_at FROM workspace ORDER BY id").map_err(sql)?;
        let rows = st
            .query_map([], |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?)))
            .map_err(sql)?;
        rows.map(|r| {
            let (id, k, name, updated_at) = r.map_err(sql)?;
            Ok(Workspace { id: uid_from(id)?, kind: ws_kind_from(k), name, updated_at })
        })
        .collect()
    }

    fn delete_workspace(&mut self, id: Uuid) -> Result<()> {
        self.conn.execute("DELETE FROM workspace WHERE id = ?1", params![uid(id)]).map_err(sql)?;
        Ok(())
    }

    fn put_organizer(&mut self, o: &Organizer) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO organizer (id, kind, title, parent_id, workspace_id, color, emoji, locked, sibling_order, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![uid(o.id), org_kind(o.kind), o.title, o.parent.map(uid), uid(o.workspace), o.color, o.emoji, o.locked, o.sibling_order, o.updated_at],
            )
            .map_err(sql)?;
        Ok(())
    }

    fn organizer(&self, id: Uuid) -> Result<Option<Organizer>> {
        Ok(self.organizers_where("WHERE id = ?1", params![uid(id)])?.into_iter().next())
    }

    fn organizers(&self, workspace: Option<Uuid>) -> Result<Vec<Organizer>> {
        let mut v = match workspace {
            Some(w) => self.organizers_where("WHERE workspace_id = ?1", params![uid(w)])?,
            None => self.organizers_where("", [])?,
        };
        sort_organizers(&mut v);
        Ok(v)
    }

    fn delete_organizer(&mut self, id: Uuid, now: i64) -> Result<()> {
        let tx = self.tx()?;
        let parent: Option<Option<Vec<u8>>> =
            tx.query_row("SELECT parent_id FROM organizer WHERE id = ?1", params![uid(id)], |r| r.get(0)).optional().map_err(sql)?;
        let Some(parent) = parent else { return Ok(()) };
        tx.execute("UPDATE organizer SET parent_id = ?2, updated_at = ?3 WHERE parent_id = ?1", params![uid(id), parent, now]).map_err(sql)?;
        tx.execute("UPDATE note SET organizer_id = ?2, updated_at = ?3 WHERE organizer_id = ?1", params![uid(id), parent, now]).map_err(sql)?;
        tx.execute("DELETE FROM organizer WHERE id = ?1", params![uid(id)]).map_err(sql)?;
        tx.commit().map_err(sql)
    }

    fn put_note(&mut self, n: &NoteSummary) -> Result<()> {
        self.conn
            .execute(
                &format!("INSERT OR REPLACE INTO note ({NOTE_COLS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)"),
                params![
                    uid(n.id),
                    n.title,
                    n.organizer.map(uid),
                    uid(n.workspace),
                    n.created_at,
                    n.updated_at,
                    n.last_opened,
                    n.deleted_at,
                    n.favorite,
                    n.has_recordings,
                    n.page_count,
                    n.preview,
                    n.legacy_note_id.map(uid)
                ],
            )
            .map_err(sql)?;
        Ok(())
    }

    fn note(&self, id: NoteId) -> Result<Option<NoteSummary>> {
        let r = self
            .conn
            .query_row(&format!("SELECT {NOTE_COLS} FROM note WHERE id = ?1"), params![uid(id)], note_row)
            .optional()
            .map_err(sql)?;
        r.map(|(id, raw)| raw.into_summary(id)).transpose()
    }

    fn list_notes(&self, f: &NoteFilter, sort: NoteSort) -> Result<Vec<NoteSummary>> {
        // Les filtres indexés sont faits en SQL ; texte, tri et limite en Rust (casse Unicode,
        // même sémantique que le backend mémoire).
        let mut cond = Vec::new();
        let mut args: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        if let Some(w) = f.workspace {
            args.push(Box::new(uid(w)));
            cond.push(format!("workspace_id = ?{}", args.len()));
        }
        match f.organizer {
            Some(Some(o)) => {
                args.push(Box::new(uid(o)));
                cond.push(format!("organizer_id = ?{}", args.len()));
            }
            Some(None) => cond.push("organizer_id IS NULL".into()),
            None => {}
        }
        if f.favorites_only {
            cond.push("favorite = 1".into());
        }
        if f.with_recordings {
            cond.push("has_recordings = 1".into());
        }
        match f.trash {
            TrashFilter::Live => cond.push("deleted_at IS NULL".into()),
            TrashFilter::Trashed => cond.push("deleted_at IS NOT NULL".into()),
            TrashFilter::All => {}
        }
        let where_ = if cond.is_empty() { String::new() } else { format!("WHERE {}", cond.join(" AND ")) };
        let mut st = self.conn.prepare(&format!("SELECT {NOTE_COLS} FROM note {where_}")).map_err(sql)?;
        let rows = st.query_map(rusqlite::params_from_iter(args.iter()), note_row).map_err(sql)?;
        let mut v = Vec::new();
        for r in rows {
            let (id, raw) = r.map_err(sql)?;
            v.push(raw.into_summary(id)?);
        }
        Ok(filter_sort(v, f, sort))
    }

    fn purge_note(&mut self, id: NoteId) -> Result<()> {
        let tx = self.tx()?;
        let k = uid(id);
        for q in [
            "DELETE FROM note WHERE id = ?1",
            "DELETE FROM op WHERE note_id = ?1",
            "DELETE FROM snapshot WHERE note_id = ?1",
            "DELETE FROM thumbnail WHERE note_id = ?1",
            "DELETE FROM audio_stream WHERE note_id = ?1",
        ] {
            tx.execute(q, params![k]).map_err(sql)?;
        }
        tx.commit().map_err(sql)
    }

    fn append_ops(&mut self, note: NoteId, ops: &[Op], upload: UploadState) -> Result<usize> {
        let tx = self.tx()?;
        let mut n = 0;
        {
            let mut st = tx
                .prepare_cached(
                    "INSERT OR IGNORE INTO op (note_id, site, counter, seq, time, server_seq, upload, bytes)
                     VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, ?7)",
                )
                .map_err(sql)?;
            for op in ops.iter().filter(|o| !o.is_transient()) {
                n += st
                    .execute(params![uid(note), op.id.site.0, op.id.counter, op.seq, op.time(), upload.code(), encode_op(op)])
                    .map_err(sql)?;
            }
        }
        tx.commit().map_err(sql)?;
        // Références d'assets relevées à l'écriture (ops locales et distantes).
        let metas = crate::store::asset_metas(ops);
        if !metas.is_empty() {
            self.add_asset_refs(note, &metas)?;
        }
        Ok(n)
    }

    fn ops_after(&self, note: NoteId, after: u64) -> Result<Vec<StoredOp>> {
        let mut st = self
            .conn
            .prepare_cached("SELECT local_seq, bytes, server_seq, upload FROM op WHERE note_id = ?1 AND local_seq > ?2 ORDER BY local_seq")
            .map_err(sql)?;
        let rows = st
            .query_map(params![uid(note), after as i64], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?, r.get::<_, Option<i64>>(2)?, r.get::<_, i64>(3)?))
            })
            .map_err(sql)?;
        rows.map(|r| {
            let (ls, b, ss, up) = r.map_err(sql)?;
            Ok(StoredOp { op: decode_op(&b)?, server_seq: ss.map(|s| s as u64), upload: UploadState::from_code(up), local_seq: ls as u64 })
        })
        .collect()
    }

    fn tail_size(&self, note: NoteId, after: u64) -> Result<(u64, u64)> {
        self.conn
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(LENGTH(bytes)), 0) FROM op WHERE note_id = ?1 AND local_seq > ?2",
                params![uid(note), after as i64],
                |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, i64>(1)? as u64)),
            )
            .map_err(sql)
    }

    fn notes_with_pending_ops(&self) -> Result<Vec<NoteId>> {
        let mut st = self.conn.prepare_cached("SELECT DISTINCT note_id FROM op WHERE upload = 0 ORDER BY note_id").map_err(sql)?;
        let rows = st.query_map([], |r| r.get::<_, Vec<u8>>(0)).map_err(sql)?;
        rows.map(|r| uid_from(r.map_err(sql)?)).collect()
    }

    fn pending_ops(&self, note: NoteId) -> Result<Vec<Op>> {
        let mut st = self.conn.prepare_cached("SELECT bytes FROM op WHERE note_id = ?1 AND upload = 0 ORDER BY local_seq").map_err(sql)?;
        let rows = st.query_map(params![uid(note)], |r| r.get::<_, Vec<u8>>(0)).map_err(sql)?;
        rows.map(|r| decode_op(&r.map_err(sql)?)).collect()
    }

    fn mark_uploaded(&mut self, note: NoteId, receipts: &[OpReceipt]) -> Result<()> {
        let tx = self.tx()?;
        for r in receipts {
            Self::update_op(&tx, note, r.id, |op| {
                if r.server_time.is_some() {
                    op.server_time = r.server_time;
                }
            })?;
            tx.execute(
                "UPDATE op SET upload = 1, server_seq = COALESCE(?4, server_seq) WHERE note_id = ?1 AND site = ?2 AND counter = ?3",
                params![uid(note), r.id.site.0, r.id.counter, r.server_seq.map(|s| s as i64)],
            )
            .map_err(sql)?;
        }
        tx.commit().map_err(sql)
    }

    fn rewrite_pending_ops(&mut self, note: NoteId, changes: &[(OpId, Op)]) -> Result<usize> {
        let tx = self.tx()?;
        let mut n = 0;
        {
            let mut st = tx
                .prepare_cached(
                    "UPDATE op SET site = ?4, counter = ?5, seq = ?6, time = ?7, bytes = ?8
                     WHERE note_id = ?1 AND site = ?2 AND counter = ?3 AND upload = 0",
                )
                .map_err(sql)?;
            for (old, new) in changes {
                n += st
                    .execute(params![uid(note), old.site.0, old.counter, new.id.site.0, new.id.counter, new.seq, new.time(), encode_op(new)])
                    .map_err(sql)?;
            }
        }
        tx.commit().map_err(sql)?;
        Ok(n)
    }

    fn neutralize_op(&mut self, note: NoteId, id: OpId) -> Result<()> {
        let tx = self.tx()?;
        if !Self::update_op(&tx, note, id, |op| op.payload = Payload::Neutralized)? {
            return Err(StoreError::NotFound("op"));
        }
        tx.execute("UPDATE op SET upload = 1 WHERE note_id = ?1 AND site = ?2 AND counter = ?3", params![uid(note), id.site.0, id.counter])
            .map_err(sql)?;
        tx.commit().map_err(sql)
    }

    fn prune_ops(&mut self, note: NoteId, through: u64, before: i64) -> Result<u64> {
        let n = self
            .conn
            .execute(
                "DELETE FROM op WHERE note_id = ?1 AND local_seq <= ?2 AND upload = 1 AND time < ?3",
                params![uid(note), through as i64, before],
            )
            .map_err(sql)?;
        Ok(n as u64)
    }

    fn put_snapshot(&mut self, note: NoteId, s: &SnapshotRecord, keep: usize) -> Result<()> {
        let tx = self.tx()?;
        tx.execute(
            "INSERT OR REPLACE INTO snapshot (note_id, covered, created_at, bytes) VALUES (?1, ?2, ?3, ?4)",
            params![uid(note), s.covered as i64, s.created_at, s.bytes],
        )
        .map_err(sql)?;
        tx.execute(
            "DELETE FROM snapshot WHERE note_id = ?1 AND covered NOT IN
               (SELECT covered FROM snapshot WHERE note_id = ?1 ORDER BY covered DESC LIMIT ?2)",
            params![uid(note), keep.max(1) as i64],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)
    }

    fn latest_snapshot(&self, note: NoteId) -> Result<Option<SnapshotRecord>> {
        self.conn
            .query_row(
                "SELECT covered, created_at, bytes FROM snapshot WHERE note_id = ?1 ORDER BY covered DESC LIMIT 1",
                params![uid(note)],
                |r| Ok(SnapshotRecord { covered: r.get::<_, i64>(0)? as u64, created_at: r.get(1)?, bytes: r.get(2)? }),
            )
            .optional()
            .map_err(sql)
    }

    fn put_asset(&mut self, bytes: &[u8], mime: &str) -> Result<AssetHash> {
        let h = sha512(bytes);
        self.conn
            .execute(
                "INSERT OR IGNORE INTO asset (hash, mime, size, upload, bytes) VALUES (?1, ?2, ?3, 0, ?4)",
                params![h.to_bytes().to_vec(), mime, bytes.len() as i64, bytes],
            )
            .map_err(sql)?;
        Ok(h)
    }

    fn asset(&self, hash: &AssetHash) -> Result<Option<Vec<u8>>> {
        self.conn
            .query_row("SELECT bytes FROM asset WHERE hash = ?1", params![hash.to_bytes().to_vec()], |r| r.get(0))
            .optional()
            .map_err(sql)
    }

    fn asset_range(&self, hash: &AssetHash, offset: u64, len: u64) -> Result<Option<Vec<u8>>> {
        self.conn
            .query_row("SELECT substr(bytes, ?2, ?3) FROM asset WHERE hash = ?1", params![hash.to_bytes().to_vec(), offset as i64 + 1, len as i64], |r| r.get(0))
            .optional()
            .map_err(sql)
    }

    fn asset_info(&self, hash: &AssetHash) -> Result<Option<AssetInfo>> {
        self.conn
            .query_row("SELECT mime, size, upload FROM asset WHERE hash = ?1", params![hash.to_bytes().to_vec()], |r| {
                Ok(AssetInfo { hash: *hash, mime: r.get(0)?, size: r.get::<_, i64>(1)? as u64, upload: UploadState::from_code(r.get(2)?) })
            })
            .optional()
            .map_err(sql)
    }

    fn set_asset_upload(&mut self, hash: &AssetHash, state: UploadState) -> Result<()> {
        self.conn.execute("UPDATE asset SET upload = ?2 WHERE hash = ?1", params![hash.to_bytes().to_vec(), state.code()]).map_err(sql)?;
        Ok(())
    }

    fn pending_assets(&self) -> Result<Vec<AssetInfo>> {
        let mut st = self.conn.prepare_cached("SELECT hash, mime, size FROM asset WHERE upload = 0 ORDER BY hash").map_err(sql)?;
        let rows = st.query_map([], |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))).map_err(sql)?;
        rows.map(|r| {
            let (h, mime, size) = r.map_err(sql)?;
            Ok(AssetInfo { hash: hash_from(h)?, mime, size: size as u64, upload: UploadState::Pending })
        })
        .collect()
    }

    fn put_thumbnail(&mut self, t: &Thumbnail) -> Result<bool> {
        let tx = self.tx()?;
        let cur: Option<i64> =
            tx.query_row("SELECT timestamp FROM thumbnail WHERE note_id = ?1", params![uid(t.note)], |r| r.get(0)).optional().map_err(sql)?;
        if cur.is_some_and(|c| c > t.timestamp as i64) {
            return Ok(false);
        }
        tx.execute(
            "INSERT OR REPLACE INTO thumbnail (note_id, site, timestamp, png, upload) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![uid(t.note), t.site.0, t.timestamp, t.png, t.upload.code()],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
        Ok(true)
    }

    fn thumbnail(&self, note: NoteId) -> Result<Option<Thumbnail>> {
        self.conn
            .query_row("SELECT site, timestamp, png, upload FROM thumbnail WHERE note_id = ?1", params![uid(note)], |r| {
                Ok(Thumbnail {
                    note,
                    site: SiteId(r.get(0)?),
                    timestamp: r.get(1)?,
                    png: r.get(2)?,
                    upload: UploadState::from_code(r.get(3)?),
                })
            })
            .optional()
            .map_err(sql)
    }

    fn set_thumbnail_upload(&mut self, note: NoteId, state: UploadState) -> Result<()> {
        self.conn.execute("UPDATE thumbnail SET upload = ?2 WHERE note_id = ?1", params![uid(note), state.code()]).map_err(sql)?;
        Ok(())
    }

    fn pending_thumbnails(&self) -> Result<Vec<NoteId>> {
        let mut st = self.conn.prepare_cached("SELECT note_id FROM thumbnail WHERE upload = 0 ORDER BY note_id").map_err(sql)?;
        let rows = st.query_map([], |r| r.get::<_, Vec<u8>>(0)).map_err(sql)?;
        rows.map(|r| uid_from(r.map_err(sql)?)).collect()
    }

    fn create_audio_stream(&mut self, s: &AudioStream) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO audio_stream (id, note_id, start_time, last_update, mime, total_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![uid(s.id), uid(s.note), s.start_time, s.last_update, s.mime, s.total_ms as i64],
            )
            .map_err(sql)?;
        Ok(())
    }

    fn append_audio_segment(&mut self, stream: Uuid, segment: Uuid, timestamp: i64, data: &[u8], duration_ms: u64) -> Result<()> {
        let tx = self.tx()?;
        let n = tx
            .execute(
                "UPDATE audio_stream SET last_update = ?2, total_ms = total_ms + ?3 WHERE id = ?1",
                params![uid(stream), timestamp, duration_ms as i64],
            )
            .map_err(sql)?;
        if n == 0 {
            return Err(StoreError::NotFound("flux audio"));
        }
        tx.execute(
            "INSERT OR IGNORE INTO audio_segment (id, stream_id, timestamp, data) VALUES (?1, ?2, ?3, ?4)",
            params![uid(segment), uid(stream), timestamp, data],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)
    }

    fn audio_streams(&self, note: Option<NoteId>) -> Result<Vec<AudioStream>> {
        let (q, args): (&str, Vec<[u8; 16]>) = match note {
            Some(n) => ("SELECT id, note_id, start_time, last_update, mime, total_ms FROM audio_stream WHERE note_id = ?1 ORDER BY id", vec![uid(n)]),
            None => ("SELECT id, note_id, start_time, last_update, mime, total_ms FROM audio_stream ORDER BY id", vec![]),
        };
        let mut st = self.conn.prepare(q).map_err(sql)?;
        let rows = st
            .query_map(rusqlite::params_from_iter(args.iter()), |r| {
                Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get::<_, i64>(5)?))
            })
            .map_err(sql)?;
        rows.map(|r| {
            let (id, note, start_time, last_update, mime, total) = r.map_err(sql)?;
            Ok(AudioStream { id: uid_from(id)?, note: uid_from(note)?, start_time, last_update, mime, total_ms: total as u64 })
        })
        .collect()
    }

    fn audio_data(&self, stream: Uuid) -> Result<Vec<u8>> {
        let mut st = self.conn.prepare_cached("SELECT data FROM audio_segment WHERE stream_id = ?1 ORDER BY timestamp, id").map_err(sql)?;
        let rows = st.query_map(params![uid(stream)], |r| r.get::<_, Vec<u8>>(0)).map_err(sql)?;
        let mut out = Vec::new();
        for r in rows {
            out.extend(r.map_err(sql)?);
        }
        Ok(out)
    }

    fn remove_audio_stream(&mut self, stream: Uuid) -> Result<()> {
        self.conn.execute("DELETE FROM audio_stream WHERE id = ?1", params![uid(stream)]).map_err(sql)?;
        Ok(())
    }

    fn enqueue_mutation(&mut self, m: &Mutation) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR IGNORE INTO mutation (key, timestamp, kind, payload) VALUES (?1, ?2, ?3, ?4)",
                params![uid(m.key), m.timestamp, m.kind, m.payload],
            )
            .map_err(sql)?;
        Ok(())
    }

    fn pending_mutations(&self) -> Result<Vec<Mutation>> {
        let mut st = self.conn.prepare_cached("SELECT key, timestamp, kind, payload FROM mutation ORDER BY timestamp, key").map_err(sql)?;
        let rows = st.query_map([], |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(sql)?;
        rows.map(|r| {
            let (k, timestamp, kind, payload) = r.map_err(sql)?;
            Ok(Mutation { key: uid_from(k)?, timestamp, kind, payload })
        })
        .collect()
    }

    fn remove_mutations(&mut self, keys: &[Uuid]) -> Result<()> {
        let tx = self.tx()?;
        for k in keys {
            tx.execute("DELETE FROM mutation WHERE key = ?1", params![uid(*k)]).map_err(sql)?;
        }
        tx.commit().map_err(sql)
    }

    fn set_setting(&mut self, key: &str, value: &[u8]) -> Result<()> {
        self.conn.execute("INSERT OR REPLACE INTO setting (key, value) VALUES (?1, ?2)", params![key, value]).map_err(sql)?;
        Ok(())
    }

    fn setting(&self, key: &str) -> Result<Option<Vec<u8>>> {
        self.conn.query_row("SELECT value FROM setting WHERE key = ?1", params![key], |r| r.get(0)).optional().map_err(sql)
    }

    fn settings_with_prefix(&self, prefix: &str) -> Result<Vec<(String, Vec<u8>)>> {
        let mut st = self.conn.prepare_cached("SELECT key, value FROM setting WHERE substr(key, 1, length(?1)) = ?1 ORDER BY key").map_err(sql)?;
        let rows = st.query_map(params![prefix], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))).map_err(sql)?;
        rows.map(|r| r.map_err(sql)).collect()
    }

    fn delete_setting(&mut self, key: &str) -> Result<()> {
        self.conn.execute("DELETE FROM setting WHERE key = ?1", params![key]).map_err(sql)?;
        Ok(())
    }

    fn add_recent_search(&mut self, query: &str, at: i64) -> Result<()> {
        let q = query.trim();
        if q.is_empty() {
            return Ok(());
        }
        let tx = self.tx()?;
        tx.execute("INSERT OR REPLACE INTO recent_search (key, query, at) VALUES (?1, ?2, ?3)", params![q.to_lowercase(), q, at]).map_err(sql)?;
        tx.execute(
            "DELETE FROM recent_search WHERE key NOT IN (SELECT key FROM recent_search ORDER BY at DESC, key LIMIT ?1)",
            params![MAX_SEARCHES as i64],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)
    }

    fn recent_searches(&self, limit: usize) -> Result<Vec<String>> {
        let mut st = self.conn.prepare_cached("SELECT query FROM recent_search ORDER BY at DESC, key LIMIT ?1").map_err(sql)?;
        let rows = st.query_map(params![limit as i64], |r| r.get::<_, String>(0)).map_err(sql)?;
        rows.map(|r| r.map_err(sql)).collect()
    }

    fn clear_recent_searches(&mut self) -> Result<()> {
        self.conn.execute("DELETE FROM recent_search", []).map_err(sql)?;
        Ok(())
    }
}

impl SqliteStore {
    fn organizers_where(&self, where_: &str, args: impl rusqlite::Params) -> Result<Vec<Organizer>> {
        let mut st = self
            .conn
            .prepare(&format!(
                "SELECT id, kind, title, parent_id, workspace_id, color, emoji, locked, sibling_order, updated_at FROM organizer {where_}"
            ))
            .map_err(sql)?;
        let rows = st
            .query_map(args, |r| {
                Ok((
                    r.get::<_, Vec<u8>>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<Vec<u8>>>(3)?,
                    r.get::<_, Vec<u8>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, bool>(7)?,
                    r.get::<_, f64>(8)?,
                    r.get::<_, i64>(9)?,
                ))
            })
            .map_err(sql)?;
        rows.map(|r| {
            let (id, k, title, parent, ws, color, emoji, locked, sibling_order, updated_at) = r.map_err(sql)?;
            Ok(Organizer {
                id: uid_from(id)?,
                kind: org_kind_from(k),
                title,
                parent: opt_uid(parent)?,
                workspace: uid_from(ws)?,
                color,
                emoji,
                locked,
                sibling_order,
                updated_at,
            })
        })
        .collect()
    }
}

