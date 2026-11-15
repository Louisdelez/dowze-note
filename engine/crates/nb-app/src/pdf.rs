//! PDF (crate `nb-pdf`, fonction `pdf`) : import d'un PDF en note ou dans la note ouverte, fonds
//! de page PDF pour `nb-render` (`PageBackgroundProvider`), export PDF (krilla), conversion
//! Office → PDF (fonction `office`, si LibreOffice est installé).
//!
//! Moteur : `nb_pdf::default_backend()` — pdfium si sa bibliothèque se charge (variable
//! `PDFIUM_DYNAMIC_LIB_PATH`, dossier de l'exécutable, `../Frameworks` dans un `.app`…), sinon
//! hayro (100 % Rust).
//!
//! Fonds de page : **par tuiles, hors de l'image**. `nb-render` demande une zone de page
//! (`request_tile`) ; la réponse est composée des tuiles de 512 px de `nb_pdf::tiles` (cache LRU
//! partagé). Une tuile absente est demandée et la réponse est `Pending` : en natif, les fils de
//! `TileRenderer` la rendent ; en wasm (pas de fils), elle attend dans une file que la coquille
//! vide hors de l'image par [`PdfService::pump_backgrounds`] (p. ex. `requestIdleCallback`, une
//! tuile à la fois). `page_image` (page entière, synchrone) reste le repli.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};

use nb_model::ids::{AssetHash, SiteId};
use nb_model::note::{Note, NoteHeader};
use nb_model::state::NoteState;
use nb_pdf::import::ImportOptions;
use nb_pdf::{AssetSource, MemoryAssets, PdfBackend};
use nb_store::NoteSummary;

use crate::store::{LibraryStore, NoteStore};
use crate::types::{id_of, new_uuid, Id};

/// Police du texte exporté en attendant `nb-text` (Inter, OFL).
#[cfg(not(feature = "text"))]
const EXPORT_FONT: &[u8] = include_bytes!("../../nb-text/fonts/InterVariable.ttf");

/// Service PDF partagé par une fenêtre : moteur + assets chargés.
#[derive(Clone)]
pub struct PdfService {
    pub backend: Arc<dyn PdfBackend>,
    pub assets: Arc<MemoryAssets>,
    pub cache: Arc<nb_pdf::backend::cache::DocumentCache>,
    tiles: Arc<TileWork>,
}

/// Tuiles de fond : rendu (fils en natif), file à pomper (wasm), échecs.
struct TileWork {
    renderer: nb_pdf::tiles::TileRenderer,
    /// Rendus différés (wasm, ou natif sans fils) : la plus récente d'abord.
    queue: Mutex<VecDeque<(nb_pdf::tiles::TileSource, i32, i32, i32)>>,
    /// Tuiles dont le rendu a échoué (ne pas redemander).
    failed: Mutex<HashSet<nb_pdf::tiles::TileKey>>,
}

#[cfg(target_arch = "wasm32")]
/// File différée bornée : au-delà, les demandes les plus anciennes (sorties de l'écran) tombent.
const MAX_QUEUED_TILES: usize = 48;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Default for PdfService {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfService {
    pub fn new() -> Self {
        let backend = nb_pdf::default_backend();
        let assets = Arc::new(MemoryAssets::new());
        let cache = Arc::new(nb_pdf::backend::cache::DocumentCache::new(backend.clone(), assets.clone() as Arc<dyn AssetSource>, 8));
        let tiles = Arc::new(TileWork { renderer: nb_pdf::tiles::TileRenderer::with_defaults(), queue: Mutex::default(), failed: Mutex::default() });
        PdfService { backend, assets, cache, tiles }
    }

    /// Rend jusqu'à `max` tuiles de fond en attente, sur le fil appelant. À appeler hors de
    /// l'image quand il n'y a pas de fils (wasm) ; renvoie le nombre de tuiles rendues. La
    /// coquille redessine ensuite (les tuiles arrivent par `request_tile`).
    pub fn pump_backgrounds(&self, max: usize) -> usize {
        let mut n = 0;
        while n < max {
            let Some((src, level, x, y)) = lock(&self.tiles.queue).pop_front() else { break };
            if let Err(e) = self.tiles.renderer.render_now(&src, level, x, y) {
                if !matches!(e, nb_pdf::PdfError::Cancelled) {
                    lock(&self.tiles.failed).insert(src.key(level, x, y));
                }
            }
            n += 1;
        }
        n
    }

    /// Tuiles de fond en attente de [`PdfService::pump_backgrounds`].
    pub fn queued_backgrounds(&self) -> usize {
        lock(&self.tiles.queue).len()
    }

    /// Nom du moteur actif (« pdfium » ou « hayro »).
    pub fn engine_name(&self) -> String {
        self.backend.name().to_string()
    }

    /// Charge depuis le stockage les PDF utilisés par les fonds de la note.
    pub fn load_note_assets(&self, state: &NoteState, store: &dyn LibraryStore) {
        for p in state.pages() {
            if let Some(src) = &p.props.background.value.pdf {
                let h = src.meta.hash;
                if self.assets.asset(&h).is_none() {
                    if let Ok(Some(b)) = store.asset(&h) {
                        self.assets.insert(b);
                    }
                }
            }
        }
    }

    /// Prépare un PDF (ouverture, plan) et l'enregistre comme asset.
    fn prepare(&self, store: &dyn LibraryStore, bytes: Vec<u8>, file_name: &str) -> Result<nb_pdf::import::PreparedPdf, String> {
        let pdf = nb_pdf::import::prepare(&*self.backend, bytes.into(), file_name, None, &ImportOptions::default()).map_err(|e| format!("{} ({e})", crate::i18n::t("import-pdf-unreadable")))?;
        store.put_asset(&pdf.bytes, "application/pdf").map_err(|e| e.to_string())?;
        self.assets.insert(pdf.bytes.clone());
        Ok(pdf)
    }

    /// Nouvelle note à partir d'un PDF (titre = nom du fichier) ; renvoie son identifiant.
    pub fn import_as_note<S: LibraryStore + NoteStore>(&self, lib: &mut crate::LibraryController<S>, bytes: Vec<u8>, file_name: &str) -> Result<Id, String> {
        let pdf = self.prepare(&lib.store, bytes, file_name)?;
        let id = new_uuid();
        let now = crate::now_ms();
        let mut note = Note::new(NoteHeader { note_id: id, created_at: now, ..Default::default() }, SiteId(0));
        note.set_time(now);
        nb_pdf::import::note_from_pdf(&mut note, file_name, &pdf, &ImportOptions::default()).map_err(|e| e.to_string())?;
        let ops: Vec<_> = note.log().iter().cloned().collect();
        lib.store.append_ops(id, ops).map_err(|e| e.to_string())?;
        let st = note.state();
        let mut s = NoteSummary::new(id, lib.workspace, st.metadata.title.value.clone(), now);
        s.page_count = st.page_count() as u32;
        s.last_opened = Some(now);
        lib.add_imported(s).map_err(|e| e.to_string())?;
        Ok(id_of(id))
    }

    /// Ajoute les pages d'un PDF à la fin de la note ouverte (une étape d'annulation).
    pub fn insert_into(&self, ed: &mut crate::EditorController, store: &dyn LibraryStore, bytes: Vec<u8>, file_name: &str) -> Result<usize, String> {
        let pdf = self.prepare(store, bytes, file_name)?;
        let after = ed.note.state().page_count().checked_sub(1);
        let pages = nb_pdf::import::insert_pdf(&mut ed.note, after, &pdf, &ImportOptions::default()).map_err(|e| e.to_string())?;
        ed.refresh_pages();
        Ok(pages.len())
    }

    /// Export PDF de la note (papier, pages PDF vectorielles, encre, formes, texte).
    pub fn export(&self, state: &NoteState) -> Result<Vec<u8>, String> {
        // Web sans polices embarquées : attendre le paquet `latin` (`crate::fonts`).
        #[cfg(feature = "text")]
        if !nb_text::fonts::fonts_ready() {
            return Err(format!("{} (fonts)", crate::i18n::t("export-pdf-failed")));
        }
        #[cfg(feature = "text")]
        let layout = crate::text::PdfTextLayout::default();
        #[cfg(not(feature = "text"))]
        let layout = nb_pdf::export::text::BasicTextLayout::new(nb_pdf::export::text::FontData { data: EXPORT_FONT.to_vec().into(), index: 0 }).ok_or_else(|| crate::i18n::t("export-font-unreadable"))?;
        let ctx = nb_pdf::export::ExportContext { assets: &*self.assets, backend: &*self.backend, text: &layout, ink: nb_ink::InkConstants::default() };
        let (bytes, _report) = nb_pdf::export::export_pdf(state, &ctx, &nb_pdf::export::ExportOptions::default()).map_err(|e| format!("{} ({e})", crate::i18n::t("export-pdf-failed")))?;
        Ok(bytes)
    }

    /// Fonds de page pour `nb-render` (une entrée par page affichée).
    #[cfg(feature = "canvas")]
    pub fn backgrounds(&self, state: &NoteState, pages: &[crate::editor::PageInfo]) -> Option<Box<dyn nb_render::PageBackgroundProvider>> {
        let mut entries = Vec::with_capacity(pages.len());
        let mut any = false;
        for p in pages {
            let bg = state.pages().find(|v| v.id == p.id).map(|v| v.props.background.value.clone());
            let e = bg.and_then(|bg| {
                let src = bg.pdf.as_ref()?;
                let rank = state.pdf_page_index(p.id)?;
                Some((src.meta.hash, rank, bg.clone()))
            });
            any |= e.is_some();
            entries.push(e);
        }
        any.then(|| Box::new(PdfBackgrounds { cache: self.cache.clone(), entries, tiles: self.tiles.clone(), sources: Mutex::default() }) as Box<dyn nb_render::PageBackgroundProvider>)
    }
}

/// Fournisseur de fonds PDF pour `nb-render` : zones composées de tuiles `nb_pdf::tiles`
/// (non bloquant), page entière en repli.
#[cfg(feature = "canvas")]
struct PdfBackgrounds {
    cache: Arc<nb_pdf::backend::cache::DocumentCache>,
    entries: Vec<Option<(AssetHash, u32, nb_model::values::PageBackground)>>,
    tiles: Arc<TileWork>,
    /// Source de tuiles par page (ouverte à la première demande).
    sources: Mutex<HashMap<usize, Option<nb_pdf::tiles::TileSource>>>,
}

/// Alpha prémultiplié → droit (ce qu'attend `nb-render`).
#[cfg(feature = "canvas")]
fn unpremultiply(px: &mut [u8]) {
    for c in px.chunks_exact_mut(4) {
        let a = c[3] as u32;
        if a > 0 && a < 255 {
            for v in &mut c[..3] {
                *v = ((*v as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
}

#[cfg(feature = "canvas")]
impl PdfBackgrounds {
    fn source(&self, page: usize) -> Option<nb_pdf::tiles::TileSource> {
        lock(&self.sources)
            .entry(page)
            .or_insert_with(|| {
                let (hash, rank, bg) = self.entries.get(page)?.as_ref()?;
                let doc = self.cache.get(hash).ok()?;
                nb_pdf::tiles::TileSource::for_page(doc, *rank, bg, nb_pdf::night::Inversion::None).ok()
            })
            .clone()
    }

    /// Demande une tuile absente : aux fils de rendu (natif) ou à la file à pomper (wasm).
    fn schedule(&self, src: &nb_pdf::tiles::TileSource, level: i32, x: i32, y: i32) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let work = self.tiles.clone();
            self.tiles.renderer.request(src, level, x, y, 1, move |key, r| {
                if let Err(e) = r {
                    if !matches!(e, nb_pdf::PdfError::Cancelled) {
                        lock(&work.failed).insert(key);
                    }
                }
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let key = src.key(level, x, y);
            let mut q = lock(&self.tiles.queue);
            if q.iter().any(|(s, l, tx, ty)| s.key(*l, *tx, *ty) == key) {
                return;
            }
            q.push_front((src.clone(), level, x, y));
            q.truncate(MAX_QUEUED_TILES);
        }
    }
}

#[cfg(feature = "canvas")]
impl nb_render::PageBackgroundProvider for PdfBackgrounds {
    fn page_image(&self, page: usize, px_per_pt: f32) -> Option<nb_render::RgbaImage> {
        let src = self.source(page)?;
        let bmp = src.render_page(px_per_pt.min(4.0), &nb_pdf::CancelToken::default()).ok()?;
        let mut px = bmp.data;
        unpremultiply(&mut px);
        Some(nb_render::RgbaImage { width: bmp.width, height: bmp.height, pixels: px })
    }

    fn request_tile(&self, page: usize, rect: nb_ink::Rect, px_per_pt: f32) -> nb_render::BackgroundTile {
        use nb_pdf::tiles::{level_for_zoom, level_scale, TILE_SIZE};
        use nb_render::BackgroundTile;
        let Some(src) = self.source(page) else { return BackgroundTile::None };
        let level = level_for_zoom(px_per_pt);
        let s = level_scale(level);
        if (s - px_per_pt).abs() > 1e-3 * px_per_pt.max(1.0) {
            // Échelle hors de la grille des niveaux : page entière.
            return BackgroundTile::Unsupported;
        }
        // Zone demandée en pixels du niveau.
        let (x0, y0) = ((rect.min.x * s).round() as i64, (rect.min.y * s).round() as i64);
        let w = (rect.width() * s).ceil().max(1.0) as i64;
        let h = (rect.height() * s).ceil().max(1.0) as i64;
        let t = TILE_SIZE as i64;
        let (tx0, ty0) = (x0.div_euclid(t), y0.div_euclid(t));
        let (tx1, ty1) = ((x0 + w - 1).div_euclid(t), (y0 + h - 1).div_euclid(t));
        let mut parts = Vec::new();
        let mut missing = false;
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                let key = src.key(level, tx as i32, ty as i32);
                if lock(&self.tiles.failed).contains(&key) {
                    return BackgroundTile::None;
                }
                match self.tiles.renderer.cached(&key) {
                    Some(b) => parts.push((tx, ty, b)),
                    None => {
                        missing = true;
                        self.schedule(&src, level, tx as i32, ty as i32);
                    }
                }
            }
        }
        if missing {
            return BackgroundTile::Pending;
        }
        // Composition des tuiles (prémultipliées) dans la zone demandée.
        let mut out = vec![0u8; (w * h * 4) as usize];
        for (tx, ty, b) in parts {
            let (bx, by) = (tx * t, ty * t);
            let ix0 = x0.max(bx);
            let ix1 = (x0 + w).min(bx + b.width as i64);
            if ix1 <= ix0 {
                continue;
            }
            for y in y0.max(by)..(y0 + h).min(by + b.height as i64) {
                let src_row = ((y - by) * b.width as i64 + (ix0 - bx)) as usize * 4;
                let dst_row = ((y - y0) * w + (ix0 - x0)) as usize * 4;
                let n = (ix1 - ix0) as usize * 4;
                out[dst_row..dst_row + n].copy_from_slice(&b.data[src_row..src_row + n]);
            }
        }
        unpremultiply(&mut out);
        BackgroundTile::Ready(nb_render::RgbaImage { width: w as u32, height: h as u32, pixels: out })
    }
}

/// Office → PDF (LibreOffice) puis import en note.
#[cfg(feature = "office")]
pub fn import_office<S: LibraryStore + NoteStore>(svc: &PdfService, lib: &mut crate::LibraryController<S>, bytes: &[u8], file_name: &str) -> Result<Id, String> {
    let pdf = nb_pdf::office::convert_bytes(bytes, file_name, std::time::Duration::from_secs(120)).map_err(|e| format!("{} ({e})", crate::i18n::t("import-office-failed")))?;
    let stem = std::path::Path::new(file_name).file_stem().and_then(|s| s.to_str()).unwrap_or("document");
    svc.import_as_note(lib, pdf, &format!("{stem}.pdf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Petit PDF d'une page fabriqué à la main (aucun fichier tiers).
    fn tiny_pdf() -> Vec<u8> {
        let objs = [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Contents 4 0 R >>",
        ];
        let stream = "0 0 1 rg 50 50 200 300 re f";
        let mut out = String::from("%PDF-1.4\n");
        let mut offs = Vec::new();
        for (i, o) in objs.iter().enumerate() {
            offs.push(out.len());
            out.push_str(&format!("{} 0 obj\n{o}\nendobj\n", i + 1));
        }
        offs.push(out.len());
        out.push_str(&format!("4 0 obj\n<< /Length {} >>\nstream\n{stream}\nendstream\nendobj\n", stream.len()));
        let xref = out.len();
        out.push_str("xref\n0 5\n0000000000 65535 f \n");
        for o in offs {
            out.push_str(&format!("{o:010} 00000 n \n"));
        }
        out.push_str(&format!("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"));
        out.into_bytes()
    }

    #[test]
    fn import_pdf_as_note_then_export() {
        let srv = crate::store::memory_server();
        let mut lib = crate::LibraryController::new(srv.client()).unwrap();
        let svc = PdfService::new();
        let id = svc.import_as_note(&mut lib, tiny_pdf(), "cours.pdf").unwrap();
        let card = lib.view().notes.into_iter().find(|n| n.id == id).unwrap();
        assert_eq!(card.title, "cours");
        assert_eq!(card.page_count, 1);
        let note = NoteStore::open_note(&lib.store, crate::types::uuid_of(&id).unwrap(), SiteId(7)).unwrap();
        let ed = crate::EditorController::new(note, crate::toolbox::Toolbox::new(&nb_ink::InkConstants::default()), crate::types::PaperKind::Lined, crate::types::PageSize::Letter);
        assert_eq!(ed.pages.len(), 1);
        assert!((ed.pages[0].rect.width() - 300.0).abs() < 0.5, "la page prend la taille du PDF");
        let svc2 = PdfService::new();
        svc2.load_note_assets(ed.note.state(), &lib.store);
        let out = svc2.export(ed.note.state()).unwrap();
        assert!(out.starts_with(b"%PDF"));
    }

    /// Fond par tuiles : `Pending` d'abord (rendu hors de l'image), puis la zone composée.
    #[cfg(feature = "canvas")]
    #[test]
    fn background_tiles_are_non_blocking() {
        use nb_render::BackgroundTile;
        let srv = crate::store::memory_server();
        let mut lib = crate::LibraryController::new(srv.client()).unwrap();
        let svc = PdfService::new();
        let id = svc.import_as_note(&mut lib, tiny_pdf(), "cours.pdf").unwrap();
        let note = NoteStore::open_note(&lib.store, crate::types::uuid_of(&id).unwrap(), SiteId(7)).unwrap();
        let ed = crate::EditorController::new(note, crate::toolbox::Toolbox::new(&nb_ink::InkConstants::default()), crate::types::PaperKind::Lined, crate::types::PageSize::Letter);
        let bg = svc.backgrounds(ed.note.state(), &ed.pages).expect("fond PDF");
        // Zone à cheval sur deux tuiles de 512 px au niveau 2 (2 px/pt) : x 200…300 pt.
        let rect = nb_ink::Rect::new(200.0, 100.0, 300.0, 160.0);
        let mut answer = bg.request_tile(0, rect, 2.0);
        for _ in 0..200 {
            if !matches!(answer, BackgroundTile::Pending) {
                break;
            }
            svc.pump_backgrounds(8);
            std::thread::sleep(std::time::Duration::from_millis(10));
            answer = bg.request_tile(0, rect, 2.0);
        }
        let BackgroundTile::Ready(img) = answer else { panic!("tuile non prête : {answer:?}") };
        assert_eq!((img.width, img.height), (200, 120));
        // Le PDF peint un rectangle bleu de x 50…250 pt, y (depuis le haut) 50…350 pt.
        let px = |x: u32, y: u32| &img.pixels[((y * img.width + x) * 4) as usize..][..4];
        assert_eq!(px(10, 10), [0, 0, 255, 255], "bleu dans le rectangle");
        assert_eq!(px(190, 10), [255, 255, 255, 255], "blanc hors du rectangle");
        // Échelle hors grille : repli page entière.
        assert!(matches!(bg.request_tile(0, rect, 1.7), BackgroundTile::Unsupported));
    }
}
