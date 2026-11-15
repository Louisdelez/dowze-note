//! Moteur pdfium (bibliothèque dynamique, via `pdfium-render`).
//!
//! pdfium n'est pas réentrant : toutes les opérations passent par **un fil dédié** qui possède
//! la bibliothèque et les documents ouverts (modèle « acteur »). Les autres fils (interface,
//! tuiles) envoient des messages et attendent la réponse. La structure (boîtes, plan, liens,
//! champs) est lue par `hayro-syntax` ([`crate::structure`]) pour être identique sur toutes les
//! plateformes.
//!
//! **Où trouver la bibliothèque** (premier trouvé) :
//! 1. le chemin passé à [`PdfiumBackend::load`] ;
//! 2. la variable d'environnement `PDFIUM_DYNAMIC_LIB_PATH` (fichier ou dossier) ;
//! 3. à côté de l'exécutable, puis `../Frameworks` (paquet macOS), `../lib`, `lib/` ;
//! 4. le répertoire courant ;
//! 5. les bibliothèques du système (`libpdfium.dylib`, `pdfium.dll`, `libpdfium.so`).
//!
//! Voir `README.md` (« Obtenir pdfium ») pour la provenance des binaires par plateforme.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, OnceLock};

use pdfium_render::prelude::*;

use super::{content_id, Bitmap, CancelToken, PageInfo, PdfBackend, PdfDocument as Doc, RenderRequest};
use crate::geom::RectF;
use crate::structure::{self, FormField, Link, OutlineItem, Structure};
use crate::text::{TextChar, TextPage};
use crate::PdfError;

type Reply<T> = Sender<Result<T, PdfError>>;

enum Cmd {
    Open { data: Arc<[u8]>, password: Option<String>, reply: Reply<u64> },
    Close(u64),
    Render { doc: u64, req: RenderRequest, cancel: CancelToken, reply: Reply<Bitmap> },
    Text { doc: u64, page: usize, user_to_rendered: crate::geom::Affine, reply: Reply<TextPage> },
}

/// Moteur pdfium.
pub struct PdfiumBackend {
    tx: Mutex<Sender<Cmd>>,
}

static SHARED: OnceLock<Result<Arc<PdfiumBackend>, PdfError>> = OnceLock::new();

/// Chemins candidats de la bibliothèque, dans l'ordre d'essai.
pub fn library_candidates(explicit: Option<&Path>) -> Vec<PathBuf> {
    #[cfg(not(feature = "pdfium-static"))]
    let name = Pdfium::pdfium_platform_library_name();
    #[cfg(feature = "pdfium-static")]
    let name = std::ffi::OsString::from("libpdfium.a");
    let mut out = Vec::new();
    if let Some(p) = explicit {
        out.push(p.to_path_buf());
    }
    if let Some(p) = std::env::var_os("PDFIUM_DYNAMIC_LIB_PATH") {
        let p = PathBuf::from(p);
        if p.is_dir() {
            out.push(p.join(&name));
        } else {
            out.push(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join(&name));
            out.push(dir.join("../Frameworks").join(&name));
            out.push(dir.join("../lib").join(&name));
            out.push(dir.join("lib").join(&name));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        out.push(cwd.join(&name));
    }
    out
}

#[cfg(not(feature = "pdfium-static"))]
fn bind(explicit: Option<&Path>) -> Result<Box<dyn PdfiumLibraryBindings>, String> {
    let mut errors = Vec::new();
    for c in library_candidates(explicit) {
        if !c.exists() {
            continue;
        }
        match Pdfium::bind_to_library(&c) {
            Ok(b) => return Ok(b),
            Err(e) => errors.push(format!("{}: {e:?}", c.display())),
        }
    }
    Pdfium::bind_to_system_library().map_err(|e| {
        errors.push(format!("système : {e:?}"));
        errors.join(" ; ")
    })
}

/// pdfium lié statiquement dans l'exécutable (fonction `pdfium-static`).
#[cfg(feature = "pdfium-static")]
fn bind(_explicit: Option<&Path>) -> Result<Box<dyn PdfiumLibraryBindings>, String> {
    Pdfium::bind_to_statically_linked_library().map_err(|e| format!("{e:?}"))
}

impl PdfiumBackend {
    /// Instance partagée (la bibliothèque ne se charge qu'une fois par processus).
    pub fn shared() -> Result<Arc<dyn PdfBackend>, PdfError> {
        SHARED
            .get_or_init(|| PdfiumBackend::load(None).map(Arc::new))
            .clone()
            .map(|b| b as Arc<dyn PdfBackend>)
    }

    /// Charge la bibliothèque et démarre le fil pdfium. Préférer [`PdfiumBackend::shared`] :
    /// pdfium-render n'accepte qu'une liaison par processus.
    pub fn load(path: Option<&Path>) -> Result<Self, PdfError> {
        let path = path.map(Path::to_path_buf);
        let (tx, rx) = channel::<Cmd>();
        let (ready_tx, ready_rx) = channel::<Result<(), PdfError>>();
        std::thread::Builder::new()
            .name("nb-pdf-pdfium".into())
            .spawn(move || {
                let bindings = match bind(path.as_deref()) {
                    Ok(b) => b,
                    Err(e) => {
                        let _ = ready_tx.send(Err(PdfError::BackendUnavailable(e)));
                        return;
                    }
                };
                let pdfium: &'static Pdfium = Box::leak(Box::new(Pdfium::new(bindings)));
                let _ = ready_tx.send(Ok(()));
                actor(pdfium, rx);
            })
            .map_err(|e| PdfError::BackendUnavailable(e.to_string()))?;
        ready_rx.recv().map_err(|e| PdfError::BackendUnavailable(e.to_string()))??;
        Ok(PdfiumBackend { tx: Mutex::new(tx) })
    }

    fn send(&self, cmd: Cmd) -> Result<(), PdfError> {
        self.tx
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .send(cmd)
            .map_err(|_| PdfError::BackendUnavailable("fil pdfium arrêté".into()))
    }
}

struct Entry {
    // Ordre de destruction : le document avant les octets qu'il lit.
    doc: PdfDocument<'static>,
    _data: Arc<[u8]>,
}

fn map_err(e: PdfiumError) -> PdfError {
    match e {
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError) => PdfError::PasswordRequired,
        e => PdfError::Invalid(format!("{e:?}")),
    }
}

fn actor(pdfium: &'static Pdfium, rx: std::sync::mpsc::Receiver<Cmd>) {
    let mut docs: HashMap<u64, Entry> = HashMap::new();
    let mut next = 1u64;
    while let Ok(cmd) = rx.recv() {
        match cmd {
            Cmd::Open { data, password, reply } => {
                // SAFETY : les octets sont gardés dans l'entrée, détruite après le document.
                let bytes: &'static [u8] = unsafe { std::mem::transmute::<&[u8], &'static [u8]>(&data[..]) };
                let r = pdfium.load_pdf_from_byte_slice(bytes, password.as_deref()).map_err(map_err).map(|doc| {
                    let id = next;
                    next += 1;
                    docs.insert(id, Entry { doc, _data: data });
                    id
                });
                let _ = reply.send(r);
            }
            Cmd::Close(id) => {
                docs.remove(&id);
            }
            Cmd::Render { doc, req, cancel, reply } => {
                let r = if cancel.is_cancelled() {
                    Err(PdfError::Cancelled)
                } else {
                    docs.get(&doc).ok_or_else(|| PdfError::Render("document fermé".into())).and_then(|e| render(&e.doc, &req))
                };
                let _ = reply.send(r);
            }
            Cmd::Text { doc, page, user_to_rendered, reply } => {
                let r = docs.get(&doc).ok_or_else(|| PdfError::Render("document fermé".into())).and_then(|e| text(&e.doc, page, &user_to_rendered));
                let _ = reply.send(r);
            }
        }
    }
}

fn render(doc: &PdfDocument<'static>, req: &RenderRequest) -> Result<Bitmap, PdfError> {
    let page = doc.pages().get(req.page as PdfPageIndex).map_err(|_| PdfError::PageOutOfRange(req.page))?;
    let (q, s, _, _) = req
        .transform
        .as_quarter_turn()
        .ok_or_else(|| PdfError::Render("pdfium : seules les rotations par quart de tour sont gérées".into()))?;
    let (pw, ph) = (page.width().value, page.height().value);
    let mapped = req.transform.map_rect(&RectF::from_xywh(0.0, 0.0, pw, ph));
    let rotation = match q {
        0 => PdfPageRenderRotation::None,
        1 => PdfPageRenderRotation::Degrees90,
        2 => PdfPageRenderRotation::Degrees180,
        _ => PdfPageRenderRotation::Degrees270,
    };
    let mut config = PdfRenderConfig::new()
        .scale_page_by_factor(s as f32)
        .rotate(rotation, true)
        .set_origin(mapped.x0.round() as Pixels, mapped.y0.round() as Pixels)
        .render_annotations(req.annotations)
        .render_form_data(req.annotations)
        .set_format(PdfBitmapFormat::BGRA)
        // FPDF_REVERSE_BYTE_ORDER : pdfium écrit directement R, G, B, A (défaut de pdfium-render,
        // posé explicitement pour ne pas dépendre de ce défaut).
        .set_reverse_byte_order(true);
    config = match req.page_background {
        Some([r, g, b]) => config.clear_before_rendering(true).set_clear_color(PdfColor::new(r, g, b, 255)),
        None => config.clear_before_rendering(false),
    };
    let mut buf = vec![0u8; req.width as usize * req.height as usize * 4];
    {
        let mut bitmap = PdfBitmap::from_bytes(req.width as Pixels, req.height as Pixels, PdfBitmapFormat::BGRA, &mut buf).map_err(|e| PdfError::Render(format!("{e:?}")))?;
        page.render_into_bitmap_with_config(&mut bitmap, &config).map_err(|e| PdfError::Render(format!("{e:?}")))?;
    }
    // RGBA non prémultiplié (ordre inversé demandé ci-dessus) → RGBA prémultiplié.
    for p in buf.as_chunks_mut::<4>().0 {
        let (r, g, b, a) = (p[0] as u32, p[1] as u32, p[2] as u32, p[3] as u32);
        p[0] = ((r * a + 127) / 255) as u8;
        p[1] = ((g * a + 127) / 255) as u8;
        p[2] = ((b * a + 127) / 255) as u8;
    }
    Ok(Bitmap { width: req.width, height: req.height, data: buf })
}

fn text(doc: &PdfDocument<'static>, index: usize, user_to_rendered: &crate::geom::Affine) -> Result<TextPage, PdfError> {
    let page = doc.pages().get(index as PdfPageIndex).map_err(|_| PdfError::PageOutOfRange(index))?;
    let t = page.text().map_err(|e| PdfError::Render(format!("{e:?}")))?;
    let mut glyphs = Vec::new();
    for c in t.chars().iter() {
        if c.is_generated().unwrap_or(false) {
            continue; // espaces et fins de ligne ajoutés par pdfium : recalculés par TextPage
        }
        let Some(ch) = c.unicode_char() else { continue };
        let Ok(b) = c.loose_bounds() else { continue };
        let user = RectF::new(b.left().value, b.bottom().value, b.right().value, b.top().value);
        glyphs.push(TextChar { ch, bbox: user_to_rendered.map_rect(&user), font_size: c.scaled_font_size().value, synthetic: false });
    }
    Ok(TextPage::from_glyphs(index, glyphs))
}

impl PdfBackend for PdfiumBackend {
    fn name(&self) -> &'static str {
        "pdfium"
    }

    fn open(&self, data: Arc<[u8]>, password: Option<&str>) -> Result<Arc<dyn Doc>, PdfError> {
        let (reply, rx) = channel();
        self.send(Cmd::Open { data: data.clone(), password: password.map(str::to_owned), reply })?;
        let handle = rx.recv().map_err(|_| PdfError::BackendUnavailable("fil pdfium arrêté".into()))??;
        let tx = self.tx.lock().unwrap_or_else(|e| e.into_inner()).clone();
        // Structure (boîtes, plan, liens, champs) par hayro-syntax, avec le même mot de passe.
        let pdf = match super::hayro::load(&data, password) {
            Ok(p) => p,
            Err(e) => {
                let _ = tx.send(Cmd::Close(handle));
                return Err(e);
            }
        };
        let structure = Structure::new(&pdf);
        Ok(Arc::new(PdfiumDocument { id: content_id(&data), data, handle, tx: Mutex::new(tx), pdf, structure }))
    }
}

/// Document ouvert par pdfium.
pub struct PdfiumDocument {
    id: u64,
    data: Arc<[u8]>,
    handle: u64,
    tx: Mutex<Sender<Cmd>>,
    pdf: hayro::hayro_syntax::Pdf,
    structure: Structure,
}

impl PdfiumDocument {
    fn call<T>(&self, make: impl FnOnce(Reply<T>) -> Cmd) -> Result<T, PdfError> {
        let (reply, rx) = channel();
        self.tx
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .send(make(reply))
            .map_err(|_| PdfError::BackendUnavailable("fil pdfium arrêté".into()))?;
        rx.recv().map_err(|_| PdfError::BackendUnavailable("fil pdfium arrêté".into()))?
    }
}

impl Drop for PdfiumDocument {
    fn drop(&mut self) {
        let _ = self.tx.lock().unwrap_or_else(|e| e.into_inner()).send(Cmd::Close(self.handle));
    }
}

impl Doc for PdfiumDocument {
    fn backend_name(&self) -> &'static str {
        "pdfium"
    }
    fn id(&self) -> u64 {
        self.id
    }
    fn data(&self) -> Arc<[u8]> {
        self.data.clone()
    }
    fn page_count(&self) -> usize {
        self.structure.page_count()
    }
    fn page_info(&self, page: usize) -> Result<PageInfo, PdfError> {
        self.structure.info(page).ok_or(PdfError::PageOutOfRange(page))
    }
    fn render(&self, req: &RenderRequest, cancel: &CancelToken) -> Result<Bitmap, PdfError> {
        if cancel.is_cancelled() {
            return Err(PdfError::Cancelled);
        }
        let (doc, req, cancel) = (self.handle, req.clone(), cancel.clone());
        self.call(move |reply| Cmd::Render { doc, req, cancel, reply })
    }
    fn text(&self, page: usize) -> Result<TextPage, PdfError> {
        let user_to_rendered = self.page_info(page)?.user_to_rendered();
        let doc = self.handle;
        self.call(move |reply| Cmd::Text { doc, page, user_to_rendered, reply })
    }
    fn outline(&self) -> Result<Vec<OutlineItem>, PdfError> {
        Ok(structure::outline_with(&self.pdf, &self.structure.index))
    }
    fn links(&self, page: usize) -> Result<Vec<Link>, PdfError> {
        if page >= self.page_count() {
            return Err(PdfError::PageOutOfRange(page));
        }
        Ok(structure::links_with(&self.pdf, &self.structure.index, page))
    }
    fn form_fields(&self) -> Result<Vec<FormField>, PdfError> {
        Ok(structure::form_fields_with(&self.pdf, &self.structure.index))
    }
}
