//! Moteur hayro (100 % Rust) : rendu `vello_cpu`, texte par un `Device` qui relève les glyphes.
//! Compile pour `wasm32-unknown-unknown` ; sert aussi de secours en natif.

use std::sync::{Arc, Mutex};

use hayro::hayro_interpret::font::{Glyph, GlyphRun};
use hayro::hayro_interpret::{
    interpret_page, BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, RenderContent, SoftMask,
};
use hayro::hayro_syntax::{DecryptionError, LoadPdfError, Pdf, PdfData};
use hayro::kurbo::{Affine as KAffine, BezPath, Rect as KRect, Shape};
use hayro::vello_cpu::color::palette::css::TRANSPARENT;
use hayro::vello_cpu::{Pixmap, RasterizerSettings, RenderContext, Resources, TargetInit};
use hayro::{render_into, RenderCache, RenderSettings};

use super::{content_id, Bitmap, CancelToken, PageInfo, PdfBackend, PdfDocument, RenderRequest};
use crate::geom::{Affine, RectF};
use crate::structure::{self, FormField, Link, OutlineItem, Structure};
use crate::text::{TextChar, TextPage};
use crate::PdfError;

/// Moteur hayro.
#[derive(Clone, Copy, Debug, Default)]
pub struct HayroBackend;

impl HayroBackend {
    /// Nouveau moteur.
    pub fn new() -> Self {
        HayroBackend
    }
}

struct Bytes(Arc<[u8]>);

impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

pub(crate) fn load(data: &Arc<[u8]>, password: Option<&str>) -> Result<Pdf, PdfError> {
    let pd: PdfData = Arc::new(Bytes(data.clone())).into();
    Pdf::new_with_password(pd, password.unwrap_or("")).map_err(|e| match e {
        LoadPdfError::Decryption(DecryptionError::PasswordProtected) => PdfError::PasswordRequired,
        LoadPdfError::Decryption(d) => PdfError::Invalid(format!("chiffrement : {d:?}")),
        LoadPdfError::Invalid => PdfError::Invalid("structure illisible".into()),
    })
}

impl PdfBackend for HayroBackend {
    fn name(&self) -> &'static str {
        "hayro"
    }

    fn open(&self, data: Arc<[u8]>, password: Option<&str>) -> Result<Arc<dyn PdfDocument>, PdfError> {
        let pdf = load(&data, password)?;
        if pdf.pages().is_empty() {
            return Err(PdfError::Invalid("aucune page".into()));
        }
        let structure = Structure::new(&pdf);
        Ok(Arc::new(HayroDocument { id: content_id(&data), data, pdf, structure, text_cache: Mutex::new(Vec::new()) }))
    }
}

/// Nombre de pages de texte gardées en cache par document.
const TEXT_CACHE: usize = 32;

/// Document ouvert par hayro.
pub struct HayroDocument {
    id: u64,
    data: Arc<[u8]>,
    pdf: Pdf,
    structure: Structure,
    text_cache: Mutex<Vec<Arc<TextPage>>>,
}

// `Pdf` est fait de `Arc`/`Mutex`/`OnceLock` (fonction `std` de hayro-syntax).
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Pdf>();
};

fn to_kurbo(a: &Affine) -> KAffine {
    KAffine::new(a.0)
}

fn settings(annotations: bool) -> InterpreterSettings {
    InterpreterSettings { render_content: if annotations { RenderContent::all() } else { RenderContent::PAGE }, ..Default::default() }
}

impl HayroDocument {
    /// Document hayro sous-jacent.
    pub fn pdf(&self) -> &Pdf {
        &self.pdf
    }

    fn page(&self, i: usize) -> Result<&hayro::hayro_syntax::page::Page<'_>, PdfError> {
        self.pdf.pages().get(i).ok_or(PdfError::PageOutOfRange(i))
    }
}

impl PdfDocument for HayroDocument {
    fn backend_name(&self) -> &'static str {
        "hayro"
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
        if req.width == 0 || req.height == 0 || req.width > u16::MAX as u32 || req.height > u16::MAX as u32 {
            return Err(PdfError::Render(format!("taille d'image invalide {}×{}", req.width, req.height)));
        }
        let page = self.page(req.page)?;
        let info = self.page_info(req.page)?;
        let (w, h) = (req.width as u16, req.height as u16);
        let mut ctx = RenderContext::new(w, h);
        let transform = to_kurbo(&req.transform) * page.initial_transform(true).to_kurbo_affine();
        let cache = RenderCache::new();
        render_into(page, &cache, &settings(req.annotations), &RenderSettings::default(), &mut ctx, transform);
        if cancel.is_cancelled() {
            return Err(PdfError::Cancelled);
        }
        ctx.flush();
        let mut pixmap = Pixmap::new(w, h);
        ctx.render_with(
            &mut pixmap,
            &mut Resources::default(),
            RasterizerSettings { target_init: TargetInit::Clear(TRANSPARENT), ..Default::default() },
        );
        let mut bmp = Bitmap { width: req.width, height: req.height, data: pixmap.data_as_u8_slice().to_vec() };
        if let Some(bg) = req.page_background {
            let (rw, rh) = info.rendered_size();
            bmp.underlay_rect(&req.transform.map_rect(&RectF::from_xywh(0.0, 0.0, rw, rh)), bg);
        }
        Ok(bmp)
    }

    fn text(&self, page: usize) -> Result<TextPage, PdfError> {
        if let Some(t) = self.text_cache.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|t| t.page == page) {
            return Ok((**t).clone());
        }
        let p = self.page(page)?;
        let t = extract_text(page, p);
        let mut cache = self.text_cache.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() >= TEXT_CACHE {
            cache.remove(0);
        }
        cache.push(Arc::new(t.clone()));
        Ok(t)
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

/// Conversion `hayro_syntax::transform::Transform` → kurbo.
trait ToKurbo {
    fn to_kurbo_affine(&self) -> KAffine;
}

impl ToKurbo for hayro::hayro_syntax::transform::Transform {
    fn to_kurbo_affine(&self) -> KAffine {
        use hayro::hayro_interpret::util::TransformExt;
        self.to_kurbo()
    }
}

/// Relève les glyphes (boîte = avance × [descente, ascension]) dans l'espace de page rendue.
struct TextDevice {
    glyphs: Vec<TextChar>,
}

impl<'a> Device<'a> for TextDevice {
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(&mut self, _: f32, _: Option<SoftMask<'a>>, _: BlendMode) {}
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        for g in run.glyphs() {
            let full = props.transform * g.transform();
            let (adv, bbox) = match &**g {
                Glyph::Outline(o) => (o.advance_width(), o.outline().bounding_box()),
                Glyph::Type3(t) => (t.advance_width(), KRect::new(0.0, 0.0, 0.0, 0.0)),
            };
            // Avance dans l'espace des glyphes (1 000 unités par cadratin).
            let adv = adv.map(|a| a as f64).filter(|a| *a > 0.0).unwrap_or(bbox.width().max(250.0));
            let local = KRect::new(0.0, -200.0, adv, 800.0);
            let r = full.transform_rect_bbox(local);
            let size = (full.determinant().abs().sqrt() * 1000.0) as f32;
            let s = g.as_unicode().map(|u| match u {
                hayro::hayro_interpret::hayro_cmap::BfString::Char(c) => c.to_string(),
                hayro::hayro_interpret::hayro_cmap::BfString::String(s) => s,
            });
            let text = s.unwrap_or_else(|| '\u{FFFD}'.to_string());
            let n = text.chars().count().max(1) as f64;
            // Ligature (« fi ») : la boîte est partagée entre les caractères.
            for (k, ch) in text.chars().enumerate() {
                let x0 = r.x0 + (r.x1 - r.x0) * k as f64 / n;
                let x1 = r.x0 + (r.x1 - r.x0) * (k + 1) as f64 / n;
                self.glyphs.push(TextChar {
                    ch,
                    bbox: RectF::new(x0 as f32, r.y0 as f32, x1 as f32, r.y1 as f32),
                    font_size: size,
                    synthetic: false,
                });
            }
        }
    }
    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {}
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}

fn extract_text(index: usize, page: &hayro::hayro_syntax::page::Page<'_>) -> TextPage {
    let mut dev = TextDevice { glyphs: Vec::new() };
    let initial = page.initial_transform(true).to_kurbo_affine();
    let (w, h) = page.render_dimensions();
    let cache = InterpreterCache::new();
    let mut ctx = Context::new(initial, KRect::new(0.0, 0.0, w as f64, h as f64), &cache, page.xref(), settings(false));
    interpret_page(page, &mut ctx, &mut dev);
    TextPage::from_glyphs(index, dev.glyphs)
}
