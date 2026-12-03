//! Rendu des tuiles PDF de Dowze Note Web dans un **Web Worker** (`web/pdf-worker.mjs`).
//!
//! Le fil principal envoie une fois les octets de chaque document (`open_doc`), puis demande des
//! tuiles de 512 px (`render_tile` : page PDF, fond de page de la note encodé en postcard, niveau,
//! colonne, ligne). Les tuiles rendues (RGBA droit) restent dans un cache de 48 Mo ici ; le
//! fil principal ne garde que ce qu'il compose. Seul nb-pdf (hayro) est lié : module léger.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use nb_model::values::PageBackground;
use nb_pdf::backend::PdfDocument;
use nb_pdf::tiles::{TileCache, TileSource, DEFAULT_CACHE_BYTES};
use nb_pdf::{Bitmap, CancelToken};
use wasm_bindgen::prelude::*;

struct State {
    backend: Arc<dyn nb_pdf::backend::PdfBackend>,
    docs: HashMap<u32, Arc<dyn PdfDocument>>,
    cache: TileCache,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let st = s.get_or_insert_with(|| State { backend: nb_pdf::default_backend(), docs: HashMap::new(), cache: TileCache::new(DEFAULT_CACHE_BYTES) });
        f(st)
    })
}

/// Ouvre un document (octets transférés une fois par document).
#[wasm_bindgen]
pub fn open_doc(id: u32, bytes: Vec<u8>) -> Result<u32, JsValue> {
    with(|s| {
        let doc = s.backend.open(bytes.into(), None).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let n = doc.page_count() as u32;
        s.docs.insert(id, doc);
        Ok(n)
    })
}

/// Ferme un document (et retire ses tuiles du cache).
#[wasm_bindgen]
pub fn close_doc(id: u32) {
    with(|s| {
        if let Some(d) = s.docs.remove(&id) {
            s.cache.evict_doc(d.id());
        }
    })
}

/// Rend (ou relit dans le cache) une tuile ; RGBA droit, 512 × 512.
#[wasm_bindgen]
pub fn render_tile(doc: u32, page: u32, bg: &[u8], level: i32, x: i32, y: i32) -> Result<Vec<u8>, JsValue> {
    let bg: PageBackground = postcard::from_bytes(bg).map_err(|e| JsValue::from_str(&format!("fond illisible : {e}")))?;
    with(|s| {
        let d = s.docs.get(&doc).cloned().ok_or_else(|| JsValue::from_str("document inconnu"))?;
        let src = TileSource::for_page(d, page, &bg, nb_pdf::night::Inversion::None).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let key = src.key(level, x, y);
        let bmp: Arc<Bitmap> = match s.cache.get(&key) {
            Some(b) => b,
            None => {
                let b = Arc::new(src.render_tile(level, x, y, &CancelToken::default()).map_err(|e| JsValue::from_str(&e.to_string()))?);
                s.cache.insert(key, b.clone());
                b
            }
        };
        Ok(bmp.to_straight_rgba())
    })
}

/// Page entière pour l'OCR : `[largeur u32][hauteur u32][caractères de la couche texte u32]
/// [échelle px/pt f32][RVB…]` (LE), côté le plus long ≤ `max_side` px (échelle ≤ 2).
#[wasm_bindgen]
pub fn page_image(doc: u32, page: u32, bg: &[u8], max_side: u32) -> Result<Vec<u8>, JsValue> {
    let bg: PageBackground = postcard::from_bytes(bg).map_err(|e| JsValue::from_str(&format!("fond illisible : {e}")))?;
    with(|s| {
        let d = s.docs.get(&doc).cloned().ok_or_else(|| JsValue::from_str("document inconnu"))?;
        let chars = d.text(page as usize).map(|t| t.chars.iter().filter(|c| !c.ch.is_whitespace()).count()).unwrap_or(0) as u32;
        let src = TileSource::for_page(d, page, &bg, nb_pdf::night::Inversion::None).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let side = bg.size.width.max(bg.size.height).max(1.0);
        let scale = (max_side as f32 / side).min(2.0);
        let bmp = src.render_page(scale, &CancelToken::default()).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let rgba = bmp.to_straight_rgba();
        let mut out = Vec::with_capacity(16 + rgba.len() / 4 * 3);
        out.extend_from_slice(&bmp.width.to_le_bytes());
        out.extend_from_slice(&bmp.height.to_le_bytes());
        out.extend_from_slice(&chars.to_le_bytes());
        out.extend_from_slice(&scale.to_le_bytes());
        for px in rgba.chunks_exact(4) {
            out.extend_from_slice(&px[..3]);
        }
        Ok(out)
    })
}

/// Budget du cache de tuiles (octets).
#[wasm_bindgen]
pub fn set_cache_budget(bytes: usize) {
    with(|s| s.cache.set_budget(bytes))
}

/// Octets utilisés par le cache.
#[wasm_bindgen]
pub fn cache_bytes() -> usize {
    with(|s| s.cache.used_bytes())
}

/// Géométrie des pages d'un PDF (import sans moteur de rendu dans le fil principal) : 9 nombres
/// par page — MediaBox (x0, y0, x1, y1), CropBox (x0, y0, x1, y1), `/Rotate`.
#[wasm_bindgen]
pub fn page_infos(bytes: Vec<u8>) -> Result<Vec<f32>, JsValue> {
    with(|s| {
        let doc = s.backend.open(bytes.into(), None).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let mut out = Vec::with_capacity(doc.page_count() * 9);
        for i in 0..doc.page_count() {
            let p = doc.page_info(i).map_err(|e| JsValue::from_str(&e.to_string()))?;
            out.extend_from_slice(&[p.media_box.x0, p.media_box.y0, p.media_box.x1, p.media_box.y1, p.crop_box.x0, p.crop_box.y0, p.crop_box.x1, p.crop_box.y1, p.rotate as f32]);
        }
        Ok(out)
    })
}

/// Aperçu de la première page (catalogue des modèles) : largeur, hauteur (u32 LE) puis RGBA
/// droit, `width_px` de large.
#[wasm_bindgen]
pub fn first_page_preview(bytes: Vec<u8>, width_px: u32) -> Result<Vec<u8>, JsValue> {
    use nb_pdf::import::{page_runs, prepare, run_background, ImportOptions};
    let e = |x: nb_pdf::PdfError| JsValue::from_str(&x.to_string());
    with(|s| {
        let opts = ImportOptions::default();
        let pdf = prepare(&*s.backend, bytes.into(), "aperçu.pdf", None, &opts).map_err(e)?;
        let run = page_runs(&*pdf.doc, &opts).map_err(e)?.into_iter().next().ok_or("PDF vide")?;
        let bg = run_background(&pdf.meta, 1, &run, &opts);
        let src = TileSource::for_page(pdf.doc.clone(), 0, &bg, nb_pdf::night::Inversion::None).map_err(e)?;
        let scale = width_px as f32 / bg.size.width.max(1.0);
        let bmp = src.render_page(scale, &CancelToken::default()).map_err(e)?;
        let mut out = Vec::with_capacity(8 + bmp.data.len());
        out.extend_from_slice(&bmp.width.to_le_bytes());
        out.extend_from_slice(&bmp.height.to_le_bytes());
        out.extend_from_slice(&bmp.to_straight_rgba());
        Ok(out)
    })
}
