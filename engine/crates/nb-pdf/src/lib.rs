//! # nb-pdf — PDF dans Dowze Note
//!
//! Ce crate regroupe tout ce qui touche au PDF (`docs/PLAN_PRODUCTION.md` §3.1, phase 1) :
//!
//! * **rendu** derrière un trait commun, [`PdfBackend`] : pdfium (bibliothèque dynamique, natif,
//!   fonction `pdfium`) ou hayro (100 % Rust, wasm et secours) ; tuiles de 512 px à tout zoom,
//!   rendues sur des fils d'arrière-plan avec annulation et cache borné en mémoire
//!   ([`tiles`]) ; inversion « mode nuit » au rendu ([`night`]) ;
//! * **structure** : boîtes de page, rotation, texte avec boîtes de caractères (recherche,
//!   surligneur intelligent, sélection : [`text`]), plan, liens, champs de formulaire
//!   ([`structure`]) ; remplissage des formulaires ([`forms`]) ; PDF protégés par mot de passe
//!   ([`PasswordPrompt`]) ;
//! * **import dans une note** ([`import`]) : correspondance des pages selon `LayoutBehavior`,
//!   marge ajoutée, insertion à une position, rotation, suppression, réordonnancement, copie
//!   du fond, images en pages ; les ops sont celles de `nb-model` ;
//! * **export** ([`export`]) : note → PDF avec krilla (pages d'origine vectorielles, encre,
//!   surligneur en « multiplier », formes, images, texte en vrai texte avec polices sous-ensemble,
//!   papier, options, PDF/A) et note → images ;
//! * **Office → PDF** ([`office`], fonction `office`) par LibreOffice sans interface.
//!
//! Repères : un point (pt) vaut 1/72 po. L'« espace de page rendue » d'une page PDF a son
//! origine en haut à gauche de la CropBox (intersectée avec la MediaBox), l'axe y vers le bas,
//! et tient compte de `/Rotate` : c'est l'espace que produisent pdfium et hayro. L'« espace de
//! la page de note » est celui de `nb-model` (y vers le bas, rotation de la page comprise).

#![warn(missing_docs)]

pub mod assets;
pub mod backend;
mod error;
pub mod export;
pub mod forms;
pub mod geom;
pub mod import;
pub mod night;
#[cfg(all(feature = "office", not(any(target_arch = "wasm32", target_os = "ios", target_os = "android"))))]
pub mod office;
pub mod structure;
pub mod text;
pub mod tiles;
mod util;

pub use assets::{asset_meta, hash_bytes, AssetSource, MemoryAssets};
pub use backend::{
    default_backend, open_with_prompt, Bitmap, CancelToken, PageInfo, PasswordPrompt, PdfBackend,
    PdfDocument, RenderRequest,
};
pub use error::PdfError;
pub use geom::{Affine, RectF};
