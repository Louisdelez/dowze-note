//! OCR par **ocrs** (Robert Knight, MIT/Apache-2.0 ; modèles entraînés sur HierText,
//! CC BY-SA 4.0). Rust pur, compile pour wasm. Alphabet latin de base (pas d'accents, pas de
//! CJK) : convient à l'anglais et, à défaut, aux autres langues latines sans diacritiques.

use ocrs::{ImageSource, OcrEngine as Ocrs, OcrEngineParams, TextItem};
use rten::Model;

use super::{ModelSource, err};
use crate::ink::BBox;
use crate::lang::{Language, LANGUAGES};
use crate::ocr::{OcrEngine, OcrLine, OcrWord, RgbImage};
use crate::recognizer::{BackendInfo, BackendKind, RecognizeError};

pub struct OcrsEngine {
    engine: Ocrs,
    pub size_bytes: usize,
}

impl OcrsEngine {
    /// Charge `text-detection.onnx` et `text-recognition.onnx`.
    pub fn load(src: &dyn ModelSource) -> Result<Self, RecognizeError> {
        let det = src.read("text-detection.onnx").map_err(RecognizeError::Unavailable)?;
        let rec = src.read("text-recognition.onnx").map_err(RecognizeError::Unavailable)?;
        let size_bytes = det.len() + rec.len();
        let engine = Ocrs::new(OcrEngineParams { detection_model: Some(Model::load(det).map_err(err)?), recognition_model: Some(Model::load(rec).map_err(err)?), ..Default::default() }).map_err(err)?;
        Ok(OcrsEngine { engine, size_bytes })
    }
}

impl OcrEngine for OcrsEngine {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "ocrs".into(), name: "ocrs".into(), kind: BackendKind::OpenModel, online: false, licence: "MIT/Apache-2.0 (code) ; modèles entraînés sur HierText (CC BY-SA 4.0)".into(), wasm: true }
    }

    fn languages(&self) -> Vec<Language> {
        // Alphabet ASCII : lisible sans diacritiques pour les langues latines.
        LANGUAGES.iter().copied().filter(|l| matches!(l.tag, "en" | "id" | "ms" | "fil" | "nl")).collect()
    }

    fn recognize(&mut self, image: &RgbImage<'_>, _langs: &[Language]) -> Result<Vec<OcrLine>, RecognizeError> {
        let src = ImageSource::from_bytes(image.data, (image.width, image.height)).map_err(err)?;
        let input = self.engine.prepare_input(src).map_err(err)?;
        let words = self.engine.detect_words(&input).map_err(err)?;
        let lines = self.engine.find_text_lines(&input, &words);
        let texts = self.engine.recognize_text(&input, &lines).map_err(err)?;
        Ok(texts
            .into_iter()
            .flatten()
            .map(|line| {
                let r = line.bounding_rect();
                let words = line
                    .words()
                    .map(|w| {
                        let b = w.bounding_rect();
                        OcrWord { text: w.to_string(), bbox: BBox::new(b.left() as f32, b.top() as f32, b.right() as f32, b.bottom() as f32), confidence: None }
                    })
                    .collect();
                OcrLine { text: line.to_string().trim().to_owned(), words, bbox: BBox::new(r.left() as f32, r.top() as f32, r.right() as f32, r.bottom() as f32) }
            })
            .filter(|l| !l.text.is_empty())
            .collect())
    }
}
