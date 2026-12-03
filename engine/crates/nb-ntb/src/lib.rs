//! # nb-ntb — lecture et écriture du format `.ntb`
//!
//! Codec du format d'échange de Notability Web/Desktop, écrit d'après
//! `docs/specs/format-ntb.md` et `docs/specs/format-ntb.fbs` (aucun code d'origine) :
//!
//! * [`fb`] : FlatBuffers minimal (lecture bornée, écriture déterministe, unions de structs) ;
//! * [`codec`] : correspondance champ par champ entre les 36 types d'op `.ntb` et les ops
//!   `nb-model` ;
//! * [`convert`] : réécriture des extensions Dowze Note (déplacement de texte, suppression de
//!   marques, ops neutralisées) et résolution des valeurs implicites à l'import ;
//! * [`ext`] : extensions Dowze Note sans équivalent `.ntb` (graphes de fonctions) conservées dans
//!   l'entrée `dowze-note/ext-ops` de l'archive (relue par Dowze Note, ignorée par les autres) ;
//! * [`archive`] : conteneur ZIP (`version`, `manifest.json`, `noteBundle`, `assets/<sha512>`,
//!   `thumbnail.png`) ;
//! * [`export`] : couche texte en Markdown, RTF et texte brut ; images de pages par un moteur de
//!   rendu hors écran ([`export::PageRenderer`], fourni par `nb-render`) ;
//! * [`images`] : import d'images en pages (PNG, JPEG, GIF, WebP, BMP) ;
//! * [`library`] : archive de bibliothèque (`.ntb` + `library.json`) et restauration ;
//! * [`study`] : import de cartes (saisie, TXT, CSV, Anki `.apkg`), limite de 3 000 cartes,
//!   export CSV ;
//! * `legacy` (fonction `legacy-note`) : import des anciennes notes iOS `.note` en ops.
//!
//! ```
//! use nb_model::prelude::*;
//! use nb_ntb::{archive, codec::BundleHeader};
//!
//! let mut note = Note::new(NoteHeader::default(), SiteId(0));
//! let page = note.append_page();
//! let b = note.create_text_block(page, Point::new(36.0, 36.0));
//! note.insert_text(b, 0, "Bonjour");
//! let file = archive::NtbFile::new(BundleHeader::default(), note.log().iter().cloned().collect());
//! let bytes = archive::write(&file).unwrap();
//! let back = archive::read(&bytes).unwrap();
//! let mut copy = Note::new(NoteHeader::default(), SiteId(1));
//! copy.receive_all(back.ops);
//! assert_eq!(copy.state(), note.state());
//! ```

#![warn(missing_docs)]

pub mod archive;
pub mod codec;
pub mod convert;
pub mod export;
pub mod ext;
pub mod fb;
pub mod images;
pub mod library;
pub mod sqlite_read;
pub mod study;
#[cfg(feature = "legacy-note")]
pub mod legacy;

pub use archive::{read, write, NtbError, NtbFile};
