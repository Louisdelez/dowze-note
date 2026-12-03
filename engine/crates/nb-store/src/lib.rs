//! # nb-store — stockage local de Dowze Note
//!
//! Persistance de la bibliothèque et des notes selon `docs/specs/persistance.md` :
//! résumés de notes, organiseurs (dossiers, sujets, séparateurs), espaces de travail, journal
//! d'ops par note (rang, rang serveur, état d'envoi), instantanés, assets par SHA-512, vignettes,
//! flux et segments audio, file de mutations avec clés d'idempotence, réglages et recherches
//! récentes.
//!
//! * [`Store`] : interface commune ; les opérations composées (ouvrir une note = instantané +
//!   queue, compaction, corbeille, favoris, récents) y sont écrites une fois.
//! * [`SqliteStore`] (natif) : SQLite embarqué, WAL, migrations, transactions atomiques.
//! * [`MemStore`] (toutes cibles) : même sémantique en mémoire, avec journal des lignes
//!   modifiées ; sur le web, `IdbStore` (module `idb`, `wasm32`) le persiste dans IndexedDB.
//! * [`server`] (natif) : un seul écrivain partagé par toutes les fenêtres.
//!
//! ```
//! use nb_store::{MemStore, Store, NoteSummary, UploadState};
//! use nb_model::prelude::*;
//!
//! let mut store = MemStore::new();
//! let id = Uuid(1);
//! store.put_note(&NoteSummary::new(id, Uuid(9), "Cours", 0)).unwrap();
//! let mut note = Note::new(NoteHeader { note_id: id, ..Default::default() }, SiteId(1));
//! note.append_page();
//! store.append_ops(id, &note.take_outgoing(100), UploadState::Pending).unwrap();
//! let reopened = store.open_note(id, SiteId(1)).unwrap();
//! assert_eq!(reopened.state(), note.state());
//! ```

#![warn(missing_docs)]

#[cfg(target_arch = "wasm32")]
pub mod idb;
pub mod memory;
#[cfg(not(target_arch = "wasm32"))]
pub mod server;
#[cfg(not(target_arch = "wasm32"))]
pub mod sqlite;
pub mod store;
pub mod types;

#[cfg(target_arch = "wasm32")]
pub use idb::IdbStore;
pub use memory::MemStore;
#[cfg(not(target_arch = "wasm32"))]
pub use sqlite::SqliteStore;
pub use store::{sha512, Store};
pub use types::*;
