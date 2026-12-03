//! # nb-model — modèle de données de Dowze Note
//!
//! Une note est un **journal d'opérations CRDT** :
//!
//! * chaque [`Op`](op::Op) a un identifiant de Lamport [`OpId`](ids::OpId) `(compteur, site)`,
//!   un rang dense par site (vecteurs de version exacts), des horodatages client / serveur et
//!   un temps audio facultatif (relecture synchronisée) ;
//! * l'état ([`NoteState`](state::NoteState)) est matérialisé en appliquant les ops : registres
//!   LWW par champ pour les entités du canevas, séquences RGA pour le texte, l'ordre des pages
//!   et les axes de tableau, pierres tombales ressuscitables pour les suppressions ;
//! * l'ordre de livraison est libre (hors ordre, doublons) : [`Engine`](engine::Engine) met en
//!   attente les ops dont les dépendances manquent, et toutes les écritures commutent ;
//! * [`Note`](note::Note) ajoute l'horloge locale, l'annulation par ops inverses gardées,
//!   la présence, la file d'envoi, les instantanés et l'historique.
//!
//! Le crate n'utilise ni threads, ni système de fichiers, ni horloge système, ni aléa : il se
//! compile pour `wasm32-unknown-unknown`.
//!
//! ```
//! use nb_model::prelude::*;
//!
//! let mut a = Note::new(NoteHeader::default(), SiteId(1));
//! let mut b = Note::new(NoteHeader::default(), SiteId(2));
//! let page = a.append_page();
//! let block = a.create_text_block(page, Point::new(36.0, 36.0));
//! a.insert_text(block, 0, "Bonjour");
//! b.receive_all(a.take_outgoing(100));
//! b.insert_text(block, 7, " !");
//! a.receive_all(b.take_outgoing(100));
//! assert_eq!(a.state(), b.state());
//! assert_eq!(a.state().text(block).unwrap().plain_text(), "Bonjour !");
//! ```

#![warn(missing_docs)]

pub mod codec;
pub mod edit;
pub mod engine;
pub mod entities;
pub mod ids;
pub mod log;
mod lww;
pub mod note;
pub mod op;
pub mod path;
pub mod presence;
pub mod resite;
pub mod rga;
pub mod state;
pub mod study;
pub mod sync;
pub mod text;
pub mod undo;
pub mod values;

pub use lww::Reg;

/// Imports courants.
pub mod prelude {
    pub use crate::engine::{Delivery, Engine};
    pub use crate::entities::*;
    pub use crate::ids::{AssetHash, AxisId, CharId, EntityId, ItemId, OpId, PageId, SiteId, Uuid};
    pub use crate::note::{Note, NoteHeader, Snapshot};
    pub use crate::op::{DeleteTarget, MoveTarget, Op, Payload, PayloadKind, PlacementChange, PresenceInfo, Transient};
    pub use crate::state::NoteState;
    pub use crate::study::{CardFace, CardPatch, CardProps, DeckPatch, DeckProps, Rating, StudyOp};
    pub use crate::sync::{AckStatus, NakError, OpAck, OpQueue, VersionVector};
    pub use crate::text::{Boundary, CharStyle, CharStylePatch, ListKind, ParagraphStyle, ParagraphStylePatch};
    pub use crate::values::*;
    pub use crate::Reg;
}
