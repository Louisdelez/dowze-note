//! Module wasm du Web Worker de reconnaissance de Dowze Note Web (`pkg-recognize`), chargé à la
//! première conversion, au premier OCR ou à l'indexation de l'écriture :
//!
//! * **PP-OCRv5** (PaddleOCR, Apache-2.0) exécuté par rten : détecteur mobile v5 + un
//!   reconnaisseur par groupe de langues (`latin`, `english`, `eslav`…) ;
//!   * OCR d'une image de page (PDF importé sans couche texte, image) → lignes et mots avec leurs
//!     boîtes (`nb_recognize::ocr::OcrLine`, JSON) ;
//!   * lecture de **lignes d'écriture** déjà rendues par la page (même rendu que
//!     `PaddleHandwriting` : segmentation et raster côté page, réseau ici) ;
//! * **Pix2Text MFR** (MIT, ≈ 120 Mo) sur option : formule rendue → LaTeX.
//!
//! Les modèles sont lus par le worker (Cache API) et passés ici en octets.

use std::cell::RefCell;

use nb_recognize::backends::onnx::paddle::{PaddleDet, PaddleOcr, PaddleRec, RotationMode};
use nb_recognize::backends::onnx::{BytesSource, MfrRecognizer};
use nb_recognize::lang::Language;
use nb_recognize::math::MathRecognizer;
use nb_recognize::ocr::{OcrEngine, RgbImage};
use nb_recognize::raster::GrayImage;
use wasm_bindgen::prelude::*;

#[derive(Default)]
struct State {
    det: Option<PaddleDet>,
    recs: Vec<PaddleRec>,
    math: Option<MfrRecognizer>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn err(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn source(files: &[(&str, &[u8])]) -> BytesSource {
    BytesSource(files.iter().map(|(n, b)| (n.to_string(), b.to_vec())).collect())
}

/// Détecteur de lignes (`det.onnx`).
#[wasm_bindgen]
pub fn add_det(det: &[u8]) -> Result<(), JsValue> {
    let d = PaddleDet::load(&source(&[("det.onnx", det)])).map_err(err)?;
    STATE.with(|s| s.borrow_mut().det = Some(d));
    Ok(())
}

/// Reconnaisseur d'un groupe de langues (`rec.onnx` + `dict.txt`).
#[wasm_bindgen]
pub fn add_rec(group: &str, rec: &[u8], dict: &[u8]) -> Result<(), JsValue> {
    let r = PaddleRec::load(&source(&[("rec.onnx", rec), ("dict.txt", dict)]), group).map_err(err)?;
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.recs.retain(|x| x.group != group);
        s.recs.push(r);
    });
    Ok(())
}

/// Modèle de maths : fichiers du dossier Pix2Text MFR (noms → octets), passés en paires.
#[wasm_bindgen]
pub fn add_math(names: Vec<String>, blobs: Vec<js_sys::Uint8Array>) -> Result<(), JsValue> {
    let src = BytesSource(names.into_iter().zip(blobs.iter().map(|b| b.to_vec())).collect());
    let m = MfrRecognizer::load(&src).map_err(err)?;
    STATE.with(|s| s.borrow_mut().math = Some(m));
    Ok(())
}

/// Modèles chargés (`det`, `rec:<groupe>`, `math`).
#[wasm_bindgen]
pub fn loaded() -> Vec<String> {
    STATE.with(|s| {
        let s = s.borrow();
        let mut v: Vec<String> = s.recs.iter().map(|r| format!("rec:{}", r.group)).collect();
        if s.det.is_some() {
            v.push("det".into());
        }
        if s.math.is_some() {
            v.push("math".into());
        }
        v
    })
}

/// Lignes d'écriture rendues (gris) : `packed` = suite de `[largeur u32 LE][hauteur u32 LE][pixels]`.
/// Renvoie `[[texte, confiance], …]` (JSON), dans l'ordre.
#[wasm_bindgen]
pub fn read_lines(group: &str, packed: &[u8]) -> Result<String, JsValue> {
    STATE.with(|s| {
        let s = s.borrow();
        let rec = s.recs.iter().find(|r| r.group == group).or(s.recs.first()).ok_or_else(|| err("aucun reconnaisseur chargé"))?;
        let mut out = Vec::new();
        let mut at = 0usize;
        while at + 8 <= packed.len() {
            let w = u32::from_le_bytes(packed[at..at + 4].try_into().unwrap_or_default());
            let h = u32::from_le_bytes(packed[at + 4..at + 8].try_into().unwrap_or_default());
            at += 8;
            let n = (w as usize) * (h as usize);
            if at + n > packed.len() {
                return Err(err("image tronquée"));
            }
            let img = GrayImage { width: w, height: h, data: packed[at..at + n].to_vec() };
            at += n;
            let l = rec.read_line(&img).map_err(err)?;
            out.push(serde_json::json!([l.text, l.confidence]));
        }
        Ok(serde_json::Value::Array(out).to_string())
    })
}

/// OCR d'une page (RVB 8 bits) ; `langs` : étiquettes BCP 47 à privilégier. Renvoie
/// `Vec<OcrLine>` en JSON (boîtes en px de l'image).
#[wasm_bindgen]
pub fn ocr(width: u32, height: u32, rgb: &[u8], langs: Vec<String>) -> Result<String, JsValue> {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let det = s.det.take().ok_or_else(|| err("détecteur non chargé"))?;
        let recs = std::mem::take(&mut s.recs);
        if recs.is_empty() {
            s.det = Some(det);
            return Err(err("aucun reconnaisseur chargé"));
        }
        let mut engine = PaddleOcr { det, recs, orientation: None, rotation: RotationMode::Trials, last_rotation: 0 };
        let langs: Vec<Language> = langs.iter().filter_map(|t| Language::from_tag(t)).collect();
        let r = engine.recognize(&RgbImage { width, height, data: rgb }, &langs);
        s.det = Some(engine.det);
        s.recs = engine.recs;
        let lines = r.map_err(err)?;
        serde_json::to_string(&lines).map_err(err)
    })
}

/// Formule rendue (gris) → `{latex, confidence}` (JSON).
#[wasm_bindgen]
pub fn read_math(width: u32, height: u32, gray: &[u8]) -> Result<String, JsValue> {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let m = s.math.as_mut().ok_or_else(|| err("modèle de maths non chargé"))?;
        let r = m.recognize(&GrayImage { width, height, data: gray.to_vec() }).map_err(err)?;
        serde_json::to_string(&r).map_err(err)
    })
}
