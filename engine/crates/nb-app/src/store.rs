//! Accès au stockage, par des traits étroits (`LibraryStore`, `NoteStore`) que les contrôleurs
//! utilisent.
//!
//! Deux transports, une seule implémentation des traits (par [`StoreAccess`]) :
//!
//! * **natif** : `nb_store::server::StoreClient`, un seul fil écrivain par profil, partagé par
//!   toutes les fenêtres, qui diffuse les changements (`docs/adr/ADR-004-stockage.md`) ;
//! * **mono-fil** (Web, et tests natifs) : [`local::LocalServer`] / [`local::LocalClient`], un
//!   `MemStore` partagé dans le fil de l'onglet ; les lignes modifiées sont reprises par la coquille
//!   (`take_changes`) pour être écrites ailleurs (IndexedDB, plus tard un worker).
//!
//! [`Server`] et [`Client`] désignent le transport par défaut de la cible.
//!
//! ## Pourquoi des traits synchrones
//!
//! Les contrôleurs lisent la bibliothèque et le journal **en mémoire** (SQLite local en natif,
//! `MemStore` chargé depuis IndexedDB sur le Web) : une lecture coûte des microsecondes, une
//! interface `async` compliquerait chaque écran sans rien gagner. La persistance lente est déjà
//! séparée : en natif par le fil écrivain, sur le Web par la file de changements
//! (`LocalServer::take_changes`, lots de [`nb_store::memory::Change`]) que la coquille peut
//! transmettre telle quelle à un worker (`postMessage`) qui écrit IndexedDB. C'est cette file, et
//! non une interface asynchrone, qui permet de déplacer la persistance hors du fil principal.

use nb_model::ids::{SiteId, Uuid};
use nb_model::note::Note;
use nb_model::op::Op;
use nb_store::store::Store;
use nb_store::{NoteFilter, NoteId, NoteSort, NoteSummary, Organizer, Thumbnail};

pub mod local;

/// Serveur de stockage par défaut de la cible.
#[cfg(not(target_arch = "wasm32"))]
pub type Server = nb_store::server::StoreServer;
/// Client de stockage par défaut de la cible.
#[cfg(not(target_arch = "wasm32"))]
pub type Client = nb_store::server::StoreClient;
/// Serveur de stockage par défaut de la cible.
#[cfg(target_arch = "wasm32")]
pub type Server = local::LocalServer;
/// Client de stockage par défaut de la cible.
#[cfg(target_arch = "wasm32")]
pub type Client = local::LocalClient;

pub use nb_store::Result as StoreResult;

/// Changement venu d'une autre fenêtre (ou du réseau).
#[derive(Clone, Debug, PartialEq)]
pub enum StoreEvent {
    LibraryChanged,
    OpsAppended { note: NoteId, ops: Vec<Op> },
    ThumbnailUpdated(NoteId),
}

/// Bibliothèque : espaces, organiseurs, résumés de notes, vignettes, réglages.
pub trait LibraryStore {
    /// Espace privé (créé au premier appel).
    fn private_workspace(&self) -> StoreResult<Uuid>;
    fn organizers(&self) -> StoreResult<Vec<Organizer>>;
    fn put_organizer(&self, o: &Organizer) -> StoreResult<()>;
    fn delete_organizer(&self, id: Uuid, now: i64) -> StoreResult<()>;
    fn notes(&self, filter: &NoteFilter, sort: NoteSort) -> StoreResult<Vec<NoteSummary>>;
    fn note(&self, id: NoteId) -> StoreResult<Option<NoteSummary>>;
    fn put_note(&self, n: &NoteSummary) -> StoreResult<()>;
    fn purge_note(&self, id: NoteId) -> StoreResult<()>;
    fn thumbnail(&self, id: NoteId) -> StoreResult<Option<Vec<u8>>>;
    fn put_thumbnail(&self, id: NoteId, png: Vec<u8>, site: SiteId, timestamp: u32) -> StoreResult<()>;
    fn setting(&self, key: &str) -> StoreResult<Option<Vec<u8>>>;
    fn set_setting(&self, key: &str, value: &[u8]) -> StoreResult<()>;
    /// Asset (PDF, image) adressé par son SHA-512.
    fn put_asset(&self, bytes: &[u8], mime: &str) -> StoreResult<nb_model::ids::AssetHash>;
    fn asset(&self, hash: &nb_model::ids::AssetHash) -> StoreResult<Option<Vec<u8>>>;
    /// Copie le contenu (instantané + journal) d'une note vers une autre (dupliquer).
    fn copy_content(&self, from: NoteId, to: NoteId) -> StoreResult<()>;
    /// Diffuse « la bibliothèque a changé » aux autres fenêtres.
    fn announce_library_changed(&self);
    /// Événements reçus des autres fenêtres depuis le dernier appel.
    fn poll_events(&self) -> Vec<StoreEvent>;
    /// Révisions de cartes d'étude (journal propre à l'utilisateur, hors ops de la note).
    fn append_review(&self, note: NoteId, r: nb_model::study::Review) -> StoreResult<()>;
    fn reviews(&self, note: NoteId) -> StoreResult<Vec<nb_model::study::Review>>;
    /// Oublie la progression (toutes les cartes, ou celles données). Renvoie le nombre effacé.
    fn reset_reviews(&self, note: NoteId, cards: Option<Vec<nb_model::ids::EntityId>>) -> StoreResult<usize>;
    /// Réglages dont la clé commence par `prefix`.
    fn settings_with_prefix(&self, prefix: &str) -> StoreResult<Vec<(String, Vec<u8>)>>;
    fn delete_setting(&self, key: &str) -> StoreResult<()>;
    /// Ops locales en attente d'envoi (synchronisation).
    fn pending_ops_count(&self, note: NoteId) -> StoreResult<usize>;
    /// Espaces des notes partagées par d'autres comptes (« Partagées avec moi »).
    fn shared_workspaces(&self) -> StoreResult<Vec<Uuid>>;
}

/// Contenu d'une note : journal d'ops et instantanés.
pub trait NoteStore {
    fn open_note(&self, id: NoteId, site: SiteId) -> StoreResult<Note>;
    /// Journal d'écriture anticipée : écrit puis diffuse aux autres fenêtres.
    fn append_ops(&self, id: NoteId, ops: Vec<Op>) -> StoreResult<usize>;
    /// Compaction si la queue du journal dépasse la politique par défaut.
    fn compact(&self, id: NoteId, note: &Note, now: i64) -> StoreResult<bool>;
    /// Site local pour une nouvelle session d'édition (distinct par fenêtre).
    fn allocate_site(&self) -> SiteId;
}

/// Transport bas niveau : exécuter une requête sur un `Store`, diffuser, recevoir. Les traits
/// `LibraryStore` et `NoteStore` sont implémentés une fois pour tout transport.
pub trait StoreAccess {
    /// Exécute `f` sur le stockage (sur le fil écrivain en natif).
    fn call_store<R: Send + 'static>(&self, f: impl FnOnce(&mut dyn Store) -> R + Send + 'static) -> R;
    /// Diffuse un événement aux autres fenêtres / onglets.
    fn publish_event(&self, e: StoreEvent);
    /// Événement suivant reçu (non bloquant).
    fn next_event(&self) -> Option<StoreEvent>;
    /// Ajoute des ops au journal puis les diffuse.
    fn append_and_publish(&self, note: NoteId, ops: Vec<Op>) -> StoreResult<usize> {
        let o = ops.clone();
        let n = self.call_store(move |s| s.append_ops(note, &o, nb_store::UploadState::Pending))?;
        if n > 0 {
            self.publish_event(StoreEvent::OpsAppended { note, ops });
        }
        Ok(n)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl StoreAccess for nb_store::server::StoreClient {
    fn call_store<R: Send + 'static>(&self, f: impl FnOnce(&mut dyn Store) -> R + Send + 'static) -> R {
        nb_store::server::StoreClient::call(self, f)
    }
    fn publish_event(&self, e: StoreEvent) {
        use nb_store::server::Event;
        self.publish(match e {
            StoreEvent::LibraryChanged => Event::LibraryChanged,
            StoreEvent::OpsAppended { note, ops } => Event::OpsAppended { note, ops },
            StoreEvent::ThumbnailUpdated(n) => Event::ThumbnailUpdated(n),
        })
    }
    fn next_event(&self) -> Option<StoreEvent> {
        use nb_store::server::Event;
        loop {
            return Some(match self.events().try_recv().ok()? {
                Event::LibraryChanged => StoreEvent::LibraryChanged,
                Event::OpsAppended { note, ops } => StoreEvent::OpsAppended { note, ops },
                Event::ThumbnailUpdated(n) => StoreEvent::ThumbnailUpdated(n),
                Event::AssetAvailable(_) => continue,
            });
        }
    }
    fn append_and_publish(&self, note: NoteId, ops: Vec<Op>) -> StoreResult<usize> {
        nb_store::server::StoreClient::append_ops(self, note, ops)
    }
}

impl<T: StoreAccess> LibraryStore for T {
    fn private_workspace(&self) -> StoreResult<Uuid> {
        self.call_store(|s| {
            let mut st = s.library_state()?;
            if let Some(w) = st.private_workspace {
                return Ok(w);
            }
            let id = crate::types::new_uuid();
            s.put_workspace(&nb_store::Workspace { id, kind: nb_store::WorkspaceKind::Private, name: "Ma bibliothèque".into(), updated_at: crate::now_ms() })?;
            st.private_workspace = Some(id);
            if st.device_id.is_none() {
                st.device_id = Some(crate::types::new_uuid());
            }
            s.set_library_state(&st)?;
            Ok(id)
        })
    }
    fn organizers(&self) -> StoreResult<Vec<Organizer>> {
        self.call_store(|s| s.organizers(None))
    }
    fn put_organizer(&self, o: &Organizer) -> StoreResult<()> {
        let o = o.clone();
        self.call_store(move |s| s.put_organizer(&o))
    }
    fn delete_organizer(&self, id: Uuid, now: i64) -> StoreResult<()> {
        self.call_store(move |s| s.delete_organizer(id, now))
    }
    fn notes(&self, filter: &NoteFilter, sort: NoteSort) -> StoreResult<Vec<NoteSummary>> {
        let f = filter.clone();
        self.call_store(move |s| s.list_notes(&f, sort))
    }
    fn note(&self, id: NoteId) -> StoreResult<Option<NoteSummary>> {
        self.call_store(move |s| s.note(id))
    }
    fn put_note(&self, n: &NoteSummary) -> StoreResult<()> {
        let n = n.clone();
        self.call_store(move |s| s.put_note(&n))
    }
    fn purge_note(&self, id: NoteId) -> StoreResult<()> {
        self.call_store(move |s| s.purge_note(id))
    }
    fn thumbnail(&self, id: NoteId) -> StoreResult<Option<Vec<u8>>> {
        self.call_store(move |s| s.thumbnail(id).map(|t| t.map(|t| t.png)))
    }
    fn put_thumbnail(&self, id: NoteId, png: Vec<u8>, site: SiteId, timestamp: u32) -> StoreResult<()> {
        let r = self.call_store(move |s| s.put_thumbnail(&Thumbnail { note: id, site, timestamp, png, upload: nb_store::UploadState::Pending }).map(|_| ()));
        if r.is_ok() {
            self.publish_event(StoreEvent::ThumbnailUpdated(id));
        }
        r
    }
    fn setting(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        let k = key.to_string();
        self.call_store(move |s| s.setting(&k))
    }
    fn set_setting(&self, key: &str, value: &[u8]) -> StoreResult<()> {
        let (k, v) = (key.to_string(), value.to_vec());
        self.call_store(move |s| s.set_setting(&k, &v))
    }
    fn put_asset(&self, bytes: &[u8], mime: &str) -> StoreResult<nb_model::ids::AssetHash> {
        let (b, m) = (bytes.to_vec(), mime.to_string());
        self.call_store(move |s| s.put_asset(&b, &m))
    }
    fn asset(&self, hash: &nb_model::ids::AssetHash) -> StoreResult<Option<Vec<u8>>> {
        let h = *hash;
        self.call_store(move |s| s.asset(&h))
    }
    fn copy_content(&self, from: NoteId, to: NoteId) -> StoreResult<()> {
        self.call_store(move |s| {
            // Instantané (s'il existe) recopié comme base de la nouvelle note, puis la queue.
            let covered = match s.latest_snapshot(from)? {
                Some(snap) => {
                    let c = snap.covered;
                    s.put_snapshot(to, &nb_store::SnapshotRecord { covered: 0, created_at: snap.created_at, bytes: snap.bytes }, 2)?;
                    c
                }
                None => 0,
            };
            let ops: Vec<Op> = s.ops_after(from, covered)?.into_iter().map(|o| o.op).collect();
            if !ops.is_empty() {
                s.append_ops(to, &ops, nb_store::UploadState::Pending)?;
            }
            Ok(())
        })
    }
    fn announce_library_changed(&self) {
        self.publish_event(StoreEvent::LibraryChanged);
    }
    fn poll_events(&self) -> Vec<StoreEvent> {
        std::iter::from_fn(|| self.next_event()).collect()
    }
    fn append_review(&self, note: NoteId, r: nb_model::study::Review) -> StoreResult<()> {
        self.call_store(move |s| s.append_review(note, &r))
    }
    fn reviews(&self, note: NoteId) -> StoreResult<Vec<nb_model::study::Review>> {
        self.call_store(move |s| s.reviews(note))
    }
    fn reset_reviews(&self, note: NoteId, cards: Option<Vec<nb_model::ids::EntityId>>) -> StoreResult<usize> {
        self.call_store(move |s| s.reset_reviews(note, cards.as_deref()))
    }
    fn settings_with_prefix(&self, prefix: &str) -> StoreResult<Vec<(String, Vec<u8>)>> {
        let p = prefix.to_string();
        self.call_store(move |s| s.settings_with_prefix(&p))
    }
    fn delete_setting(&self, key: &str) -> StoreResult<()> {
        let k = key.to_string();
        self.call_store(move |s| s.delete_setting(&k))
    }
    fn pending_ops_count(&self, note: NoteId) -> StoreResult<usize> {
        self.call_store(move |s| s.pending_ops(note).map(|v| v.len()))
    }
    fn shared_workspaces(&self) -> StoreResult<Vec<Uuid>> {
        self.call_store(|s| Ok(s.workspaces()?.into_iter().filter(|w| w.kind == nb_store::WorkspaceKind::SharedWithMe).map(|w| w.id).collect()))
    }
}

impl<T: StoreAccess> NoteStore for T {
    fn open_note(&self, id: NoteId, site: SiteId) -> StoreResult<Note> {
        self.call_store(move |s| s.open_note(id, site))
    }
    fn append_ops(&self, id: NoteId, ops: Vec<Op>) -> StoreResult<usize> {
        self.append_and_publish(id, ops)
    }
    fn compact(&self, id: NoteId, note: &Note, now: i64) -> StoreResult<bool> {
        let bytes_note = note.snapshot_bytes();
        let site = note.site();
        self.call_store(move |s| {
            let n = Note::from_snapshot(site, &bytes_note, []).map_err(|e| nb_store::StoreError::Corrupt(e.to_string()))?;
            s.compact_note(id, &n, now, nb_store::CompactionPolicy::default())
        })
    }
    fn allocate_site(&self) -> SiteId {
        // Sites locaux 1…64999, un par session d'édition (le serveur attribuera les siens).
        self.call_store(|s| {
            let cur = s.setting("dowzeNote.next_site").ok().flatten().and_then(|b| b.try_into().ok()).map(u16::from_le_bytes).unwrap_or(1);
            let next = if cur >= 64_999 { 1 } else { cur + 1 };
            let _ = s.set_setting("dowzeNote.next_site", &next.to_le_bytes());
            SiteId(cur)
        })
    }
}

/// Démarre un stockage en mémoire (tests, mode invité) et renvoie son serveur.
#[cfg(not(target_arch = "wasm32"))]
pub fn memory_server() -> Server {
    nb_store::server::StoreServer::spawn(nb_store::MemStore::new())
}

/// Démarre un stockage en mémoire (mode invité ; la coquille Web le remplit depuis IndexedDB par
/// [`local::LocalServer::replace_store`]).
#[cfg(target_arch = "wasm32")]
pub fn memory_server() -> Server {
    local::LocalServer::spawn(nb_store::MemStore::new())
}

/// Ouvre (ou crée) la base SQLite du profil.
#[cfg(not(target_arch = "wasm32"))]
pub fn sqlite_server(path: &std::path::Path) -> StoreResult<Server> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let s = nb_store::SqliteStore::open(path)?;
    Ok(nb_store::server::StoreServer::spawn(s))
}
