//! # dowze-note-core
//!
//! Cœur indépendant de toute interface graphique : modèle de bibliothèque
//! (dossiers, notes, pages, éléments), rendu de l'encre (contours à largeur
//! variable), outils (gomme, lasso, reconnaissance de formes), historique
//! annuler/rétablir, recherche, papiers, et exports (SVG, PDF, archive `.dowzenote`).
//!
//! Tout ce crate compile pour les cibles natives, Android, iOS et `wasm32`.

pub mod color;
pub mod eraser;
pub mod export;
pub mod geometry;
pub mod history;
pub mod ink;
pub mod lasso;
pub mod model;
pub mod paper;
pub mod search;
pub mod shapes;
pub mod study;

pub use color::Color;
pub use geometry::{Point, Rect};
pub use model::*;
pub use paper::{Paper, PaperColor, PaperSize, PaperStyle};

/// Horodatage en millisecondes depuis l'époque Unix, fourni par l'appelant
/// (le cœur ne lit jamais l'horloge lui-même pour rester déterministe et
/// compatible wasm).
pub type Millis = i64;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("JSON invalide : {0}")]
    Json(#[from] serde_json::Error),
    #[error("archive invalide : {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("E/S : {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, Error>;
