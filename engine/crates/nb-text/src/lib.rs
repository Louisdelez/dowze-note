//! # nb-text — texte riche de Dowze Note : mise en page et édition
//!
//! Le texte vit dans `nb-model` (RGA de caractères + marques de style ancrées aux caractères,
//! styles de paragraphe lus au saut de ligne qui précède). Ce crate le **met en page** et
//! l'**édite** sans dupliquer le modèle :
//!
//! * [`snapshot`] : instantané d'un champ (paragraphes stylés, rangs ↔ octets) ;
//! * [`layout`] : mise en page parley + fontique (styles, listes, citations, code coloré,
//!   bidi, émojis, CJK, lignes du papier, habillage, pagination) → [`display::DisplayList`] ;
//! * [`geometry`] : toucher, curseur, sélection, déplacements visuels ;
//! * [`editor`] : curseur et sélection, saisie, IME, annulation groupée, raccourcis Markdown,
//!   menu « / », mise en forme, presse-papiers, recherche ;
//! * [`table`], [`math`], [`textonly`], [`textbox`] : tableaux, formules LaTeX, vue « texte
//!   seul », zones de texte ;
//! * [`raster`] : rendu CPU de référence (PNG) pour les tests.
//!
//! Le crate se compile pour `wasm32-unknown-unknown` (polices système absentes : la coquille
//! Web enregistre ses polices de repli avec [`fonts::FontSystem::register_font`]).

#![warn(missing_docs)]

pub mod clipboard;
pub mod display;
pub mod editor;
pub mod find;
pub mod fonts;
pub mod geometry;
pub mod highlight;
pub mod html;
pub mod label;
pub mod layout;
pub mod markdown;
pub mod math;
pub mod raster;
pub mod slash;
pub mod snapshot;
pub mod spell;
pub mod style;
pub mod table;
pub mod textbox;
pub mod textonly;

pub use display::{DisplayItem, DisplayList, GlyphRunItem, TextPainter};
pub use editor::TextEditor;
pub use fonts::{FontOptions, FontSystem};
pub use geometry::{Affinity, CaretPos};
pub use layout::{FieldLayout, Flow, Overlay, TextEngine};
pub use snapshot::FieldSnapshot;
