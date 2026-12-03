//! Fonds PDF rendus **hors du fil principal** : un Web Worker dédié (`web/pdf-worker.mjs`, module
//! wasm `pkg-pdf` = nb-pdf/hayro seul) rend les tuiles de 512 px ; ce module est le fournisseur
//! `PageBackgroundProvider` de nb-render côté page.
//!
//! * Les octets d'un PDF partent **une fois** par document (ArrayBuffer transféré).
//! * `request_tile` (nb-render, à chaque image) : tuiles du niveau demandé déjà reçues → zone
//!   composée `Ready` ; sinon demande au worker (priorité : aperçu 0,25 px/pt d'abord) et
//!   `Pending`. Les pixels reviennent en buffers transférés.
//! * En fin d'image, les demandes qui ne sont plus voulues (pages quittées en défilant vite) sont
//!   annulées dans le worker (`retain`).
//! * Le cache de 48 Mo est dans le worker ; ici, seulement les tuiles reçues en attente de
//!   composition (16 Mo au plus, LRU).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use nb_model::ids::AssetHash;
use nb_model::values::PageBackground;
use nb_pdf::tiles::{level_for_zoom, level_scale, TILE_SIZE};
use nb_render::{BackgroundTile, PageBackgroundProvider, RgbaImage};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

const MAIN_BUDGET: usize = 16 << 20;

#[derive(Default)]
struct Shared {
    worker: Option<web_sys::Worker>,
    docs: HashMap<AssetHash, u32>,
    next_doc: u32,
    tiles: HashMap<String, Rc<Vec<u8>>>,
    lru: VecDeque<String>,
    used: usize,
    inflight: HashSet<String>,
    failed: HashSet<String>,
    wanted: HashSet<String>,
    prev_wanted: HashSet<String>,
    /// Durées de rendu dans le worker (ms) et octets du cache du worker.
    pub worker_ms: Vec<f32>,
    pub worker_cache: f64,
    received: u64,
    cancelled: u64,
}

thread_local! {
    static SHARED: RefCell<Shared> = RefCell::new(Shared::default());
}

fn post(w: &web_sys::Worker, msg: &js_sys::Object, transfer: Option<&js_sys::Array>) {
    let r = match transfer {
        Some(t) => w.post_message_with_transfer(msg, t),
        None => w.post_message(msg),
    };
    if let Err(e) = r {
        log::warn!("worker PDF : message refusé {e:?}");
    }
}

fn obj(pairs: &[(&str, JsValue)]) -> js_sys::Object {
    let o = js_sys::Object::new();
    for (k, v) in pairs {
        let _ = js_sys::Reflect::set(&o, &JsValue::from_str(k), v);
    }
    o
}

fn worker() -> Option<web_sys::Worker> {
    SHARED.with(|s| {
        let mut s = s.borrow_mut();
        if s.worker.is_none() {
            let url = format!("{}pdf-worker.mjs", crate::util::document().base_uri().ok().flatten().unwrap_or_default().rsplit_once('/').map(|(a, _)| format!("{a}/")).unwrap_or_default());
            let opts = web_sys::WorkerOptions::new();
            opts.set_type(web_sys::WorkerType::Module);
            match web_sys::Worker::new_with_options(&url, &opts) {
                Ok(w) => {
                    let cb = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(on_message);
                    w.set_onmessage(Some(cb.as_ref().unchecked_ref()));
                    cb.forget();
                    s.worker = Some(w);
                }
                Err(e) => log::error!("worker PDF indisponible : {e:?}"),
            }
        }
        s.worker.clone()
    })
}

fn get(v: &JsValue, k: &str) -> JsValue {
    js_sys::Reflect::get(v, &JsValue::from_str(k)).unwrap_or(JsValue::UNDEFINED)
}

fn on_message(e: web_sys::MessageEvent) {
    let d = e.data();
    match get(&d, "t").as_string().as_deref() {
        Some("tile") => {
            let key = get(&d, "key").as_string().unwrap_or_default();
            let buf = js_sys::Uint8Array::new(&get(&d, "buf")).to_vec();
            let ms = get(&d, "ms").as_f64().unwrap_or(0.0) as f32;
            let cache = get(&d, "cache").as_f64().unwrap_or(0.0);
            SHARED.with(|s| {
                let mut s = s.borrow_mut();
                s.inflight.remove(&key);
                s.received += 1;
                s.worker_ms.push(ms);
                s.worker_cache = cache;
                s.used += buf.len();
                s.tiles.insert(key.clone(), Rc::new(buf));
                s.lru.push_back(key);
                // Éviction LRU, sauf les tuiles encore voulues (sinon redemandes en boucle).
                let mut guard = s.lru.len();
                while s.used > MAIN_BUDGET && guard > 0 {
                    guard -= 1;
                    let Some(old) = s.lru.pop_front() else { break };
                    if s.wanted.contains(&old) || s.prev_wanted.contains(&old) {
                        s.lru.push_back(old);
                        continue;
                    }
                    if let Some(b) = s.tiles.remove(&old) {
                        s.used -= b.len();
                    }
                }
            });
            crate::canvas::request_redraw();
        }
        Some("fail") => {
            let key = get(&d, "key").as_string().unwrap_or_default();
            log::warn!("worker PDF : {}", get(&d, "err").as_string().unwrap_or_default());
            SHARED.with(|s| {
                let mut s = s.borrow_mut();
                s.inflight.remove(&key);
                s.failed.insert(key);
            });
            crate::canvas::request_redraw();
        }
        Some("info") | Some("preview") | Some("page") => {
            let req = get(&d, "req").as_f64().unwrap_or(-1.0) as u32;
            let r = match get(&d, "err").as_string() {
                Some(err) => Err(err),
                None => Ok(d.clone()),
            };
            if let Some(tx) = REQUESTS.with(|q| q.borrow_mut().remove(&req)) {
                let _ = tx.send(r);
            }
        }
        _ => {}
    }
}

thread_local! {
    static REQUESTS: RefCell<HashMap<u32, futures_channel::oneshot::Sender<Result<JsValue, String>>>> = RefCell::new(HashMap::new());
    static NEXT_REQ: std::cell::Cell<u32> = const { std::cell::Cell::new(1) };
}

async fn request(kind: &str, bytes: &[u8], extra: &[(&str, JsValue)]) -> Result<JsValue, String> {
    let w = worker().ok_or(crate::util::t("web-pdfworker-worker-pdf-indisponible"))?;
    let req = NEXT_REQ.with(|n| {
        let v = n.get();
        n.set(v + 1);
        v
    });
    let (tx, rx) = futures_channel::oneshot::channel();
    REQUESTS.with(|q| q.borrow_mut().insert(req, tx));
    let buf = js_sys::Uint8Array::from(bytes).buffer();
    let msg = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&msg, &"t".into(), &kind.into());
    let _ = js_sys::Reflect::set(&msg, &"req".into(), &JsValue::from_f64(req as f64));
    let _ = js_sys::Reflect::set(&msg, &"bytes".into(), &buf);
    for (k, v) in extra {
        let _ = js_sys::Reflect::set(&msg, &JsValue::from_str(k), v);
    }
    w.post_message_with_transfer(&msg, &js_sys::Array::of1(&buf)).map_err(|e| format!("{e:?}"))?;
    rx.await.map_err(|_| {crate::util::t("web-pdfworker-worker-pdf-interrompu")}.to_string())?
}

/// Géométrie des pages d'un PDF, lue dans le worker : (MediaBox, CropBox, `/Rotate`) par page.
pub async fn page_infos(bytes: &[u8]) -> Result<Vec<[f32; 9]>, String> {
    let d = request("info", bytes, &[]).await?;
    let v = js_sys::Float32Array::new(&get(&d, "pages")).to_vec();
    Ok(v.chunks_exact(9).map(|c| c.try_into().unwrap_or([0.0; 9])).collect())
}

/// Aperçu RGBA (droit) de la première page, `width` px de large.
pub async fn first_page_preview(bytes: &[u8], width: u32) -> Result<(u32, u32, Vec<u8>), String> {
    let d = request("preview", bytes, &[("width", JsValue::from_f64(width as f64))]).await?;
    let v = js_sys::Uint8Array::new(&get(&d, "buf")).to_vec();
    if v.len() < 8 {
        return Err({crate::util::t("web-pdfworker-apercu-vide")}.into());
    }
    let w = u32::from_le_bytes([v[0], v[1], v[2], v[3]]);
    let h = u32::from_le_bytes([v[4], v[5], v[6], v[7]]);
    Ok((w, h, v[8..].to_vec()))
}

/// Ouvre le document `hash` dans le worker (une fois) ; identifiant du document.
fn ensure_doc(hash: &AssetHash, store: &nb_app::store::Client) -> Option<u32> {
    if let Some(id) = SHARED.with(|s| s.borrow().docs.get(hash).copied()) {
        return Some(id);
    }
    let w = worker()?;
    let bytes = nb_app::store::LibraryStore::asset(store, hash).ok().flatten()?;
    let id = SHARED.with(|s| {
        let mut s = s.borrow_mut();
        s.next_doc += 1;
        let id = s.next_doc;
        s.docs.insert(*hash, id);
        id
    });
    let arr = js_sys::Uint8Array::from(bytes.as_slice());
    let buf = arr.buffer();
    let transfer = js_sys::Array::of1(&buf);
    post(&w, &obj(&[("t", "open".into()), ("doc", id.into()), ("bytes", buf.into())]), Some(&transfer));
    Some(id)
}

/// Image d'une page PDF de note pour l'OCR (RVB, côté le plus long ≤ `max_side` px) :
/// (largeur, hauteur, caractères de la couche texte, échelle px/pt, pixels).
pub struct PageImage {
    pub width: u32,
    pub height: u32,
    pub text_chars: u32,
    pub scale: f32,
    pub rgb: Vec<u8>,
}

pub async fn page_image(hash: &AssetHash, page: u32, bg: &PageBackground, max_side: u32) -> Result<PageImage, String> {
    let store = crate::persist::get().map(|p| p.server.client()).ok_or(crate::util::t("web-pdfworker-stockage-indisponible"))?;
    let doc = ensure_doc(hash, &store).ok_or(crate::util::t("web-pdfworker-document-pdf-absent"))?;
    let w = worker().ok_or(crate::util::t("web-pdfworker-worker-pdf-indisponible"))?;
    let bg = postcard::to_allocvec(bg).map_err(|e| e.to_string())?;
    let req = NEXT_REQ.with(|n| {
        let v = n.get();
        n.set(v + 1);
        v
    });
    let (tx, rx) = futures_channel::oneshot::channel();
    REQUESTS.with(|q| q.borrow_mut().insert(req, tx));
    let msg = obj(&[
        ("t", "page".into()),
        ("req", JsValue::from_f64(req as f64)),
        ("doc", doc.into()),
        ("page", page.into()),
        ("bg", js_sys::Uint8Array::from(bg.as_slice()).into()),
        ("max", max_side.into()),
    ]);
    post(&w, &msg, None);
    let d = rx.await.map_err(|_| {crate::util::t("web-pdfworker-worker-pdf-interrompu")}.to_string())??;
    let v = js_sys::Uint8Array::new(&get(&d, "buf")).to_vec();
    if v.len() < 16 {
        return Err({crate::util::t("web-pdfworker-page-vide")}.into());
    }
    let u = |i: usize| u32::from_le_bytes([v[i], v[i + 1], v[i + 2], v[i + 3]]);
    Ok(PageImage { width: u(0), height: u(4), text_chars: u(8), scale: f32::from_bits(u(12)), rgb: v[16..].to_vec() })
}

/// Fin d'image : annule dans le worker les demandes qui ne sont plus voulues.
pub fn end_frame() {
    let (w, keep) = SHARED.with(|s| {
        let mut s = s.borrow_mut();
        let keep: HashSet<String> = s.wanted.union(&s.prev_wanted).cloned().collect();
        let stale: Vec<String> = s.inflight.iter().filter(|k| !keep.contains(*k)).cloned().collect();
        s.prev_wanted = std::mem::take(&mut s.wanted);
        if stale.is_empty() {
            return (None, keep);
        }
        s.cancelled += stale.len() as u64;
        for k in &stale {
            s.inflight.remove(k);
        }
        (s.worker.clone(), keep)
    });
    if let Some(w) = w {
        let arr = js_sys::Array::new();
        for k in keep {
            arr.push(&JsValue::from_str(&k));
        }
        post(&w, &obj(&[("t", "retain".into()), ("keys", arr.into())]), None);
    }
}

/// Mesures (JSON).
pub fn stats_json() -> serde_json::Value {
    SHARED.with(|s| {
        let s = s.borrow();
        let mut v = s.worker_ms.clone();
        v.sort_by(f32::total_cmp);
        let pct = |p: f32| if v.is_empty() { 0.0 } else { v[((p / 100.0) * (v.len() - 1) as f32).round() as usize] };
        serde_json::json!({
            "tiles_received": s.received, "tiles_cancelled": s.cancelled, "inflight": s.inflight.len(),
            "worker_tile_ms_p50": pct(50.0), "worker_tile_ms_p95": pct(95.0),
            "worker_cache_mo": s.worker_cache / 1048576.0, "main_tiles_mo": s.used as f64 / 1048576.0,
        })
    })
}

/// Fournisseur de fonds pour un jeu de pages : (asset, page PDF, fond encodé) par page.
pub struct WorkerTiles {
    entries: Vec<Option<(AssetHash, u32, Vec<u8>, u64)>>,
    store: nb_app::store::Client,
}

impl WorkerTiles {
    pub fn new(state: &nb_model::state::NoteState, pages: &[nb_app::editor::PageInfo], store: nb_app::store::Client) -> Option<Self> {
        let mut any = false;
        let entries = pages
            .iter()
            .map(|p| {
                let bg: PageBackground = state.pages().find(|v| v.id == p.id)?.props.background.value.clone();
                let src = bg.pdf.as_ref()?;
                let rank = state.pdf_page_index(p.id)?;
                let bytes = postcard::to_allocvec(&bg).ok()?;
                let mut h = std::collections::hash_map::DefaultHasher::new();
                std::hash::Hash::hash(&bytes, &mut h);
                any = true;
                Some((src.meta.hash, rank, bytes, std::hash::Hasher::finish(&h)))
            })
            .collect();
        any.then_some(WorkerTiles { entries, store })
    }

    fn doc_id(&self, hash: &AssetHash) -> Option<u32> {
        ensure_doc(hash, &self.store)
    }
}

impl PageBackgroundProvider for WorkerTiles {
    fn request_tile(&self, page: usize, rect: nb_ink::Rect, px_per_pt: f32) -> BackgroundTile {
        let Some(Some((hash, rank, bg, bg_key))) = self.entries.get(page) else { return BackgroundTile::None };
        let level = level_for_zoom(px_per_pt);
        let s = level_scale(level);
        if (s - px_per_pt).abs() > 1e-3 * px_per_pt.max(1.0) {
            return BackgroundTile::Unsupported;
        }
        let Some(doc) = self.doc_id(hash) else { return BackgroundTile::None };
        let (x0, y0) = ((rect.min.x * s).round() as i64, (rect.min.y * s).round() as i64);
        let w = (rect.width() * s).ceil().max(1.0) as i64;
        let h = (rect.height() * s).ceil().max(1.0) as i64;
        let t = TILE_SIZE as i64;
        let (tx0, ty0) = (x0.div_euclid(t), y0.div_euclid(t));
        let (tx1, ty1) = ((x0 + w - 1).div_euclid(t), (y0 + h - 1).div_euclid(t));
        let prio = if s <= 0.3 { 0 } else { 1 };
        let mut parts = Vec::new();
        let mut to_send = Vec::new();
        let mut missing = false;
        let mut failed = false;
        SHARED.with(|sh| {
            let mut sh = sh.borrow_mut();
            for ty in ty0..=ty1 {
                for tx in tx0..=tx1 {
                    let key = format!("{doc}:{rank}:{bg_key:x}:{level}:{tx}:{ty}");
                    sh.wanted.insert(key.clone());
                    if sh.failed.contains(&key) {
                        failed = true;
                        continue;
                    }
                    match sh.tiles.get(&key) {
                        Some(b) => parts.push((tx, ty, b.clone())),
                        None => {
                            missing = true;
                            if sh.inflight.insert(key.clone()) {
                                to_send.push((key, tx, ty));
                            }
                        }
                    }
                }
            }
        });
        if failed {
            return BackgroundTile::None;
        }
        if !to_send.is_empty() {
            if let Some(wk) = worker() {
                let bg_arr = js_sys::Uint8Array::from(bg.as_slice());
                for (key, tx, ty) in to_send {
                    let m = obj(&[
                        ("t", "tile".into()),
                        ("key", key.into()),
                        ("doc", doc.into()),
                        ("page", (*rank).into()),
                        ("bg", bg_arr.clone().into()),
                        ("level", level.into()),
                        ("x", (tx as i32).into()),
                        ("y", (ty as i32).into()),
                        ("prio", prio.into()),
                    ]);
                    post(&wk, &m, None);
                }
            }
        }
        if missing {
            return BackgroundTile::Pending;
        }
        // Composition des tuiles (RGBA droit) dans la zone demandée.
        let mut out = vec![0u8; (w * h * 4) as usize];
        for (tx, ty, b) in parts {
            let (bx, by) = (tx * t, ty * t);
            let ix0 = x0.max(bx);
            let ix1 = (x0 + w).min(bx + t);
            if ix1 <= ix0 {
                continue;
            }
            for y in y0.max(by)..(y0 + h).min(by + t) {
                let src_row = ((y - by) * t + (ix0 - bx)) as usize * 4;
                let dst_row = ((y - y0) * w + (ix0 - x0)) as usize * 4;
                let n = (ix1 - ix0) as usize * 4;
                out[dst_row..dst_row + n].copy_from_slice(&b[src_row..src_row + n]);
            }
        }
        BackgroundTile::Ready(RgbaImage { width: w as u32, height: h as u32, pixels: out })
    }
}
