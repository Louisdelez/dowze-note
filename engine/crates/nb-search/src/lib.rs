//! # nb-search — recherche plein texte de Dowze Note
//!
//! Titres, texte tapé, commentaires, texte des PDF (boîtes de caractères fournies par
//! `nb-pdf`), résultats de reconnaissance d'écriture et transcriptions :
//!
//! * [`fold`] : pliage (casse, accents, ligatures — français !) et découpage, partagés par
//!   l'indexation, les requêtes et le surlignage ;
//! * [`extract`] : extraction et **indexation incrémentale** à partir du flux d'ops ;
//! * [`query`] : requêtes (préfixe pendant la frappe, tolérance aux fautes), recherche dans la
//!   note avec précédent / suivant, extraits surlignés ;
//! * [`index`] : interface d'index et moteur de bibliothèque (résultats groupés par note,
//!   persistance par `nb-store`) ;
//! * [`mem`] : index compact en Rust pur (toutes cibles, utilisé sur le web) ;
//! * `tantivy_index` (natif, fonction `tantivy`) : index tantivy.

#![warn(missing_docs)]

pub mod doc;
pub mod extract;
pub mod fold;
pub mod index;
pub mod mem;
pub mod query;
#[cfg(all(feature = "tantivy", not(target_arch = "wasm32")))]
pub mod tantivy_index;

pub use doc::*;
pub use index::{NoteHit, SearchEngine, SearchIndex};
pub use mem::MemIndex;
pub use query::{FindCursor, FindHit, Query, Snippet};
#[cfg(all(feature = "tantivy", not(target_arch = "wasm32")))]
pub use tantivy_index::TantivyIndex;
