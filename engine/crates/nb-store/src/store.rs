//! Interface de stockage commune aux backends (SQLite natif, mémoire + IndexedDB sur le web).
//!
//! Les méthodes « primitives » sont implémentées par chaque backend ; les opérations composées
//! (ouvrir une note, compacter, corbeille, récents…) sont fournies une seule fois ici.

use nb_model::ids::{AssetHash, SiteId, Uuid};
use nb_model::note::{Note, NoteHeader};
use nb_model::op::Op;

use crate::types::*;

/// Stockage local de Dowze Note.
///
/// Toutes les écritures composées d'un appel sont **atomiques** (une transaction) : un arrêt
/// brutal laisse l'état d'avant ou d'après, jamais un état intermédiaire.
pub trait Store {
    // ------------------------------------------------------------------- bibliothèque

    /// État global (espaces par défaut, curseur, identifiant d'appareil).
    fn library_state(&self) -> Result<LibraryState>;
    /// Écrit l'état global.
    fn set_library_state(&mut self, s: &LibraryState) -> Result<()>;
    /// Crée ou remplace un espace de travail.
    fn put_workspace(&mut self, w: &Workspace) -> Result<()>;
    /// Espaces de travail.
    fn workspaces(&self) -> Result<Vec<Workspace>>;
    /// Supprime un espace de travail (ses organiseurs et ses notes restent à purger).
    fn delete_workspace(&mut self, id: Uuid) -> Result<()>;
    /// Crée ou remplace un organiseur.
    fn put_organizer(&mut self, o: &Organizer) -> Result<()>;
    /// Organiseur.
    fn organizer(&self, id: Uuid) -> Result<Option<Organizer>>;
    /// Organiseurs (d'un espace ou de tous), triés par parent puis ordre des frères.
    fn organizers(&self, workspace: Option<Uuid>) -> Result<Vec<Organizer>>;
    /// Supprime un organiseur : ses enfants et ses notes remontent chez son parent.
    fn delete_organizer(&mut self, id: Uuid, now: i64) -> Result<()>;
    /// Crée ou remplace un résumé de note.
    fn put_note(&mut self, n: &NoteSummary) -> Result<()>;
    /// Résumé de note.
    fn note(&self, id: NoteId) -> Result<Option<NoteSummary>>;
    /// Liste filtrée et triée.
    fn list_notes(&self, filter: &NoteFilter, sort: NoteSort) -> Result<Vec<NoteSummary>>;
    /// Supprime définitivement une note et tout ce qui s'y rattache (journal, instantanés,
    /// vignette, flux audio). Les assets, partagés, restent.
    fn purge_note(&mut self, id: NoteId) -> Result<()>;

    // ------------------------------------------------------------------- journal d'ops

    /// Ajoute des ops (atomique ; ops transitoires et doublons ignorés). Renvoie le nombre
    /// d'ops réellement ajoutées.
    fn append_ops(&mut self, note: NoteId, ops: &[Op], upload: UploadState) -> Result<usize>;
    /// Ops de rang local strictement supérieur à `after`, dans l'ordre d'écriture.
    fn ops_after(&self, note: NoteId, after: u64) -> Result<Vec<StoredOp>>;
    /// Nombre et taille (octets encodés) des ops de rang local supérieur à `after`.
    fn tail_size(&self, note: NoteId, after: u64) -> Result<(u64, u64)>;
    /// Ops locales pas encore confirmées par le serveur, dans l'ordre.
    fn pending_ops(&self, note: NoteId) -> Result<Vec<Op>>;
    /// Notes ayant des ops locales en attente d'envoi (synchronisation en arrière-plan des notes
    /// qui ne sont pas ouvertes).
    fn notes_with_pending_ops(&self) -> Result<Vec<NoteId>>;
    /// Reporte des acquittements (horodatage et rang serveur ; état `Uploaded`).
    fn mark_uploaded(&mut self, note: NoteId, receipts: &[OpReceipt]) -> Result<()>;
    /// Réécrit sur place (même rang local) des ops **jamais envoyées** : `(ancien identifiant,
    /// nouvelle op)`. Sert à reporter les ops d'un site provisoire sur le réplica attribué par le
    /// serveur (`nb_model::resite`). Une op absente ou déjà envoyée est ignorée ; renvoie le
    /// nombre d'ops réécrites. Atomique.
    fn rewrite_pending_ops(&mut self, note: NoteId, changes: &[(nb_model::ids::OpId, Op)]) -> Result<usize>;
    /// Neutralise une op refusée définitivement (charge `Neutralized`, état `Uploaded`).
    fn neutralize_op(&mut self, note: NoteId, id: nb_model::ids::OpId) -> Result<()>;
    /// Supprime les ops confirmées de rang local ≤ `through` et d'horodatage < `before`.
    fn prune_ops(&mut self, note: NoteId, through: u64, before: i64) -> Result<u64>;
    /// Écrit un instantané et ne garde que les `keep` plus récents.
    fn put_snapshot(&mut self, note: NoteId, s: &SnapshotRecord, keep: usize) -> Result<()>;
    /// Instantané le plus récent.
    fn latest_snapshot(&self, note: NoteId) -> Result<Option<SnapshotRecord>>;

    // ------------------------------------------------------------------- assets

    /// Stocke un asset (dédoublonné par SHA-512) et renvoie son empreinte.
    fn put_asset(&mut self, bytes: &[u8], mime: &str) -> Result<AssetHash>;
    /// Contenu d'un asset.
    fn asset(&self, hash: &AssetHash) -> Result<Option<Vec<u8>>>;
    /// Métadonnées d'un asset.
    fn asset_info(&self, hash: &AssetHash) -> Result<Option<AssetInfo>>;
    /// Change l'état d'envoi d'un asset.
    fn set_asset_upload(&mut self, hash: &AssetHash, state: UploadState) -> Result<()>;
    /// Assets à envoyer.
    fn pending_assets(&self) -> Result<Vec<AssetInfo>>;

    // ------------------------------------------------------------------- vignettes

    /// Écrit une vignette, sauf si celle en place est plus récente. Renvoie `true` si écrite.
    fn put_thumbnail(&mut self, t: &Thumbnail) -> Result<bool>;
    /// Vignette d'une note.
    fn thumbnail(&self, note: NoteId) -> Result<Option<Thumbnail>>;
    /// Change l'état d'envoi d'une vignette.
    fn set_thumbnail_upload(&mut self, note: NoteId, state: UploadState) -> Result<()>;
    /// Notes dont la vignette est à envoyer.
    fn pending_thumbnails(&self) -> Result<Vec<NoteId>>;

    // ------------------------------------------------------------------- audio

    /// Ouvre un flux audio.
    fn create_audio_stream(&mut self, s: &AudioStream) -> Result<()>;
    /// Ajoute un paquet de tranches (atomique avec la mise à jour du flux).
    fn append_audio_segment(&mut self, stream: Uuid, segment: Uuid, timestamp: i64, data: &[u8], duration_ms: u64) -> Result<()>;
    /// Flux (d'une note ou de toutes).
    fn audio_streams(&self, note: Option<NoteId>) -> Result<Vec<AudioStream>>;
    /// Données d'un flux (segments concaténés dans l'ordre).
    fn audio_data(&self, stream: Uuid) -> Result<Vec<u8>>;
    /// Supprime un flux et ses segments.
    fn remove_audio_stream(&mut self, stream: Uuid) -> Result<()>;

    // ------------------------------------------------------------------- mutations, réglages

    /// Met une mutation de bibliothèque en file (clé d'idempotence unique).
    fn enqueue_mutation(&mut self, m: &Mutation) -> Result<()>;
    /// Mutations en attente, par date.
    fn pending_mutations(&self) -> Result<Vec<Mutation>>;
    /// Retire des mutations (acquittées ou abandonnées).
    fn remove_mutations(&mut self, keys: &[Uuid]) -> Result<()>;
    /// Écrit un réglage.
    fn set_setting(&mut self, key: &str, value: &[u8]) -> Result<()>;
    /// Lit un réglage.
    fn setting(&self, key: &str) -> Result<Option<Vec<u8>>>;
    /// Réglages dont la clé commence par `prefix`, triés par clé.
    fn settings_with_prefix(&self, prefix: &str) -> Result<Vec<(String, Vec<u8>)>>;
    /// Supprime un réglage.
    fn delete_setting(&mut self, key: &str) -> Result<()>;
    /// Ajoute une recherche récente (dédoublonnée sans casse, 20 au plus).
    fn add_recent_search(&mut self, query: &str, at: i64) -> Result<()>;
    /// Recherches récentes, la plus récente d'abord.
    fn recent_searches(&self, limit: usize) -> Result<Vec<String>>;
    /// Efface les recherches récentes.
    fn clear_recent_searches(&mut self) -> Result<()>;

    // =================================================================== opérations composées

    /// Marque ou démarque une note comme favorite.
    fn set_favorite(&mut self, id: NoteId, favorite: bool) -> Result<()> {
        let mut n = self.note(id)?.ok_or(StoreError::NotFound("note"))?;
        n.favorite = favorite;
        self.put_note(&n)
    }

    /// Note ouverte à l'instant `at` (récents).
    fn touch_opened(&mut self, id: NoteId, at: i64) -> Result<()> {
        let mut n = self.note(id)?.ok_or(StoreError::NotFound("note"))?;
        n.last_opened = Some(at);
        self.put_note(&n)
    }

    /// Met une note à la corbeille.
    fn trash_note(&mut self, id: NoteId, at: i64) -> Result<()> {
        let mut n = self.note(id)?.ok_or(StoreError::NotFound("note"))?;
        n.deleted_at = Some(at);
        n.updated_at = at;
        self.put_note(&n)
    }

    /// Sort une note de la corbeille.
    fn restore_note(&mut self, id: NoteId, now: i64) -> Result<()> {
        let mut n = self.note(id)?.ok_or(StoreError::NotFound("note"))?;
        n.deleted_at = None;
        n.updated_at = now;
        self.put_note(&n)
    }

    /// Purge les notes mises à la corbeille avant `before`. Renvoie le nombre purgé.
    fn empty_trash(&mut self, before: i64) -> Result<usize> {
        let old: Vec<NoteId> = self
            .list_notes(&NoteFilter { trash: TrashFilter::Trashed, ..Default::default() }, NoteSort::default())?
            .into_iter()
            .filter(|n| n.deleted_at.is_some_and(|d| d < before))
            .map(|n| n.id)
            .collect();
        for id in &old {
            self.purge_note(*id)?;
        }
        Ok(old.len())
    }

    /// Notes récemment ouvertes (hors corbeille).
    fn recents(&self, limit: usize) -> Result<Vec<NoteSummary>> {
        let mut v = self.list_notes(&NoteFilter::default(), NoteSort { key: SortKey::LastOpened, ascending: false })?;
        v.retain(|n| n.last_opened.is_some());
        v.truncate(limit);
        Ok(v)
    }

    /// Ouvre une note pour le site `site` : dernier instantané + ops non couvertes.
    fn open_note(&self, id: NoteId, site: SiteId) -> Result<Note> {
        let summary = self.note(id)?;
        let (mut note, covered) = match self.latest_snapshot(id)? {
            Some(s) => {
                let n = Note::from_snapshot(site, &s.bytes, []).map_err(|e| StoreError::Corrupt(e.to_string()))?;
                (n, s.covered)
            }
            None => {
                let header = NoteHeader {
                    note_id: id,
                    created_at: summary.as_ref().map_or(0, |s| s.created_at),
                    legacy_note_id: summary.as_ref().and_then(|s| s.legacy_note_id),
                    ..Default::default()
                };
                (Note::new(header, site), 0)
            }
        };
        let tail = self.ops_after(id, covered)?;
        note.receive_all(tail.into_iter().map(|s| s.op));
        // Les ops locales encore non confirmées repartent dans la file d'envoi.
        for op in self.pending_ops(id)? {
            if op.id.site == site {
                note.outbox().push(op);
            }
        }
        Ok(note)
    }

    /// Compaction locale : si la queue du journal dépasse la politique, écrit un instantané de
    /// `note` couvrant le plus long préfixe d'ops stockées qu'elle contient. Renvoie `true` si un
    /// instantané a été écrit.
    fn compact_note(&mut self, id: NoteId, note: &Note, now: i64, policy: CompactionPolicy) -> Result<bool> {
        let covered_before = self.latest_snapshot(id)?.map_or(0, |s| s.covered);
        let (count, bytes) = self.tail_size(id, covered_before)?;
        if count < policy.max_tail_ops && bytes < policy.max_tail_bytes {
            return Ok(false);
        }
        let vv = note.version();
        let mut covered = covered_before;
        for s in self.ops_after(id, covered_before)? {
            if !vv.includes(s.op.id.site, s.op.seq) {
                break;
            }
            covered = s.local_seq;
        }
        if covered == covered_before {
            return Ok(false);
        }
        self.put_snapshot(id, &SnapshotRecord { covered, created_at: now, bytes: note.snapshot_bytes() }, policy.keep_snapshots)?;
        Ok(true)
    }

    /// Tranche d'un asset (`offset`, au plus `len` octets) : envoi par parties sans copier le
    /// reste. Le défaut lit l'asset entier ; SQLite lit la tranche seule.
    fn asset_range(&self, hash: &AssetHash, offset: u64, len: u64) -> Result<Option<Vec<u8>>> {
        Ok(self.asset(hash)?.map(|b| {
            let start = (offset as usize).min(b.len());
            let end = start.saturating_add(len as usize).min(b.len());
            b[start..end].to_vec()
        }))
    }

    // ------------------------------------------------------------------- références d'assets

    /// Assets référencés par une note (relevés dans ses ops à l'écriture du journal, locales ou
    /// distantes), avec les métadonnées connues (type, taille, nom).
    fn asset_refs(&self, note: NoteId) -> Result<Vec<nb_model::values::AssetMeta>> {
        self.settings_with_prefix(&format!("{ASSET_REF}{note}/"))?
            .into_iter()
            .map(|(_, b)| postcard::from_bytes(&b).map_err(|e| StoreError::Corrupt(e.to_string())))
            .collect()
    }

    /// Notes qui référencent un asset.
    fn notes_for_asset(&self, hash: &AssetHash) -> Result<Vec<NoteId>> {
        let prefix = format!("{ASSET_NOTE}{hash}/");
        Ok(self
            .settings_with_prefix(&prefix)?
            .into_iter()
            .filter_map(|(k, _)| uuid_of_str(&k[prefix.len()..]))
            .collect())
    }

    /// Enregistre des références (idempotent ; complète les métadonnées connues).
    fn add_asset_refs(&mut self, note: NoteId, metas: &[nb_model::values::AssetMeta]) -> Result<()> {
        for m in metas {
            let key = format!("{ASSET_REF}{note}/{}", m.hash);
            let merged = match self.setting(&key)?.and_then(|b| postcard::from_bytes::<nb_model::values::AssetMeta>(&b).ok()) {
                Some(old) if old.mime_type.is_empty() || old.file_size == 0 => nb_model::values::AssetMeta {
                    hash: m.hash,
                    file_name: if m.file_name.is_empty() { old.file_name } else { m.file_name.clone() },
                    mime_type: if m.mime_type.is_empty() { old.mime_type } else { m.mime_type.clone() },
                    file_size: if m.file_size == 0 { old.file_size } else { m.file_size },
                },
                Some(_) => continue,
                None => m.clone(),
            };
            self.set_setting(&key, &postcard::to_allocvec(&merged).map_err(|e| StoreError::Corrupt(e.to_string()))?)?;
            self.set_setting(&format!("{ASSET_NOTE}{}/{note}", m.hash), &[])?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------- étude

    /// Enregistre une révision de carte (journal propre à l'utilisateur, réglages
    /// `study/<note>/…`).
    fn append_review(&mut self, note: NoteId, r: &nb_model::study::Review) -> Result<()> {
        let key = format!("study/{note}/{:016x}-{:016x}-{:04x}", r.at_ms as u64, r.card.counter, r.card.site.0);
        let bytes = postcard::to_allocvec(r).map_err(|e| StoreError::Corrupt(e.to_string()))?;
        self.set_setting(&key, &bytes)
    }

    /// Révisions d'une note (à rejouer avec [`nb_model::study::Scheduler::replay`]).
    fn reviews(&self, note: NoteId) -> Result<Vec<nb_model::study::Review>> {
        self.settings_with_prefix(&format!("study/{note}/"))?
            .into_iter()
            .map(|(_, b)| postcard::from_bytes(&b).map_err(|e| StoreError::Corrupt(e.to_string())))
            .collect()
    }

    /// Efface la progression (« Reset Progress ») : toutes les cartes, ou celles données.
    fn reset_reviews(&mut self, note: NoteId, cards: Option<&[nb_model::ids::EntityId]>) -> Result<usize> {
        let mut n = 0;
        for (key, b) in self.settings_with_prefix(&format!("study/{note}/"))? {
            let r: nb_model::study::Review = postcard::from_bytes(&b).map_err(|e| StoreError::Corrupt(e.to_string()))?;
            if cards.is_none_or(|c| c.contains(&r.card)) {
                self.delete_setting(&key)?;
                n += 1;
            }
        }
        Ok(n)
    }

    /// Flux audio « prêts » (`persistance.md` §8.2) : sans écriture depuis `idle_ms`.
    fn ready_audio_streams(&self, now: i64, idle_ms: i64) -> Result<Vec<AudioStream>> {
        let mut v = self.audio_streams(None)?;
        v.retain(|s| now - s.last_update > idle_ms);
        Ok(v)
    }
}

/// Préfixes des réglages qui portent les références d'assets.
pub(crate) const ASSET_REF: &str = "asset/ref/";
pub(crate) const ASSET_NOTE: &str = "asset/note/";

fn uuid_of_str(s: &str) -> Option<Uuid> {
    let h: String = s.chars().filter(|c| *c != '-').collect();
    (h.len() == 32).then(|| u128::from_str_radix(&h, 16).ok().map(Uuid)).flatten()
}

/// Références d'assets d'un lot d'ops.
pub(crate) fn asset_metas(ops: &[Op]) -> Vec<nb_model::values::AssetMeta> {
    let mut v: Vec<nb_model::values::AssetMeta> = ops.iter().filter(|o| !o.is_transient()).flat_map(|o| o.payload.assets()).collect();
    v.sort_by_key(|m| m.hash);
    v.dedup_by_key(|m| m.hash);
    v
}

/// Encode une op pour le stockage (postcard, sans enveloppe).
pub(crate) fn encode_op(op: &Op) -> Vec<u8> {
    nb_model::codec::encode_op(op)
}

/// Décode une op stockée.
pub(crate) fn decode_op(b: &[u8]) -> Result<Op> {
    nb_model::codec::decode_op(b).map_err(|e| StoreError::Corrupt(e.to_string()))
}

/// SHA-512 d'un contenu.
pub fn sha512(bytes: &[u8]) -> AssetHash {
    use sha2::{Digest, Sha512};
    let d = Sha512::digest(bytes);
    let mut a = [0u8; 64];
    a.copy_from_slice(&d);
    AssetHash::from_bytes(&a)
}

/// Tri et filtrage communs (utilisés par le backend mémoire, et comme référence de la
/// sémantique SQL dans les tests).
pub(crate) fn filter_sort(mut v: Vec<NoteSummary>, f: &NoteFilter, sort: NoteSort) -> Vec<NoteSummary> {
    let text = f.text.as_ref().map(|t| t.to_lowercase());
    v.retain(|n| {
        f.workspace.is_none_or(|w| n.workspace == w)
            && f.organizer.is_none_or(|o| n.organizer == o)
            && (!f.favorites_only || n.favorite)
            && (!f.with_recordings || n.has_recordings)
            && match f.trash {
                TrashFilter::Live => n.deleted_at.is_none(),
                TrashFilter::Trashed => n.deleted_at.is_some(),
                TrashFilter::All => true,
            }
            && text.as_ref().is_none_or(|t| n.title.to_lowercase().contains(t) || n.preview.to_lowercase().contains(t))
    });
    v.sort_by(|a, b| {
        let o = match sort.key {
            SortKey::Title => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
            SortKey::Created => a.created_at.cmp(&b.created_at),
            SortKey::Updated => a.updated_at.cmp(&b.updated_at),
            SortKey::LastOpened => a.last_opened.unwrap_or(i64::MIN).cmp(&b.last_opened.unwrap_or(i64::MIN)),
        };
        let o = if sort.ascending { o } else { o.reverse() };
        o.then(a.id.cmp(&b.id))
    });
    if let Some(l) = f.limit {
        v.truncate(l);
    }
    v
}

/// Ordre d'affichage des organiseurs : parent, ordre des frères, titre, identifiant.
pub(crate) fn sort_organizers(v: &mut [Organizer]) {
    v.sort_by(|a, b| {
        a.parent
            .cmp(&b.parent)
            .then(a.sibling_order.total_cmp(&b.sibling_order))
            .then(a.title.cmp(&b.title))
            .then(a.id.cmp(&b.id))
    });
}
