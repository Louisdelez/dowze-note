//! # nb-recognize — reconnaissance d'écriture, OCR et maths de Dowze Note
//!
//! Plan de production §3.6 et phase 4 ; inventaire §11 ; écrans 14 (Convertir) et 37 (graphe).
//!
//! ```text
//! traits (nb-model / nb-ink) ─▶ ink::page_strokes ─▶ segment (lignes, mots)
//!     ─▶ HandwritingRecognizer (Vision · Windows Ink · TrOCR/rten · emplacement MyScript)
//!     ─▶ engine::align_line (mots ↔ identifiants de traits)
//!     ─▶ PageRecognition ─▶ nb_search::HandwritingResult (recherche + surlignage de l'encre)
//!                        └▶ texte (« Convertir → Texte »)
//! traits ─▶ math::render_formula ─▶ MathRecognizer (Pix2Text MFR / rten) ─▶ LaTeX ─▶ nb-text
//! PDF / image ─▶ ocr::OcrEngine (ocrs · Vision) ─▶ nb_search::PdfPageText (pages sans texte)
//! index::HandwritingIndex : file et empreintes de l'indexation en arrière-plan
//! ```
//!
//! Le cœur (segmentation, rendu, alignement, index, langues) est en Rust pur et compile pour
//! `wasm32-unknown-unknown`. Les moteurs sont derrière des fonctions : `onnx`, `ocrs` (Rust
//! pur, wasm), `vision` (Apple), `windows-ink` (Windows). Les formes sont reconnues par
//! `nb_ink::shapes` (pas ici).

pub mod commercial;
pub mod engine;
pub mod index;
pub mod ink;
pub mod lang;
pub mod math;
pub mod ocr;
pub mod raster;
pub mod recognizer;
pub mod segment;

pub mod backends;

#[cfg(feature = "synth")]
pub mod synth;

pub use engine::{PageRecognition, RecognizedLine, RecognizedWord, Recognizer};
pub use index::HandwritingIndex;
pub use ink::{BBox, InkPoint, InkStroke, StrokeId};
pub use lang::{Language, LANGUAGES};
pub use recognizer::{BackendInfo, BackendKind, HandwritingRecognizer, LineHyp, LineInput, RecognizeError, WordHyp};

#[cfg(test)]
pub(crate) mod test_util {
    use nb_model::ids::{EntityId, SiteId};
    pub fn sid(n: u32) -> EntityId {
        EntityId::new(SiteId(1), n)
    }
}
