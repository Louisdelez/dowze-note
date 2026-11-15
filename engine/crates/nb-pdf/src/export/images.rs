//! Export en images (PNG, JPEG), une par page.
//!
//! Le rendu passe par un **crochet** ([`PageRasterizer`]) : l'application branche le rendu hors
//! écran de `nb-render` (`Offscreen::render` → `read_rgba`), identique à l'écran. Par défaut
//! ([`PdfRasterizer`]), la note est exportée en PDF puis chaque page est rendue par le moteur PDF :
//! même contenu que l'export PDF, sans GPU (et donc aussi sur wasm).

use nb_model::ids::PageId;
use nb_model::state::NoteState;

use super::{export_pdf, ExportContext, ExportOptions};
use crate::backend::{Bitmap, CancelToken, RenderRequest};
use crate::geom::Affine;
use crate::PdfError;

/// Rendu d'une page de note en image.
pub trait PageRasterizer {
    /// Image de la page (prémultipliée) à `scale` pixels par point.
    fn rasterize(&mut self, state: &NoteState, page: PageId, scale: f32) -> Result<Bitmap, PdfError>;
}

/// Rendu par export PDF puis moteur PDF (secours sans GPU).
pub struct PdfRasterizer<'a> {
    ctx: &'a ExportContext<'a>,
    opts: ExportOptions,
    cache: Option<(Vec<PageId>, std::sync::Arc<dyn crate::backend::PdfDocument>)>,
}

impl<'a> PdfRasterizer<'a> {
    /// Rendu avec ces options d'export (papier, annotations seules…).
    pub fn new(ctx: &'a ExportContext<'a>, opts: ExportOptions) -> Self {
        PdfRasterizer { ctx, opts: ExportOptions { pages: None, ..opts }, cache: None }
    }
}

impl PageRasterizer for PdfRasterizer<'_> {
    fn rasterize(&mut self, state: &NoteState, page: PageId, scale: f32) -> Result<Bitmap, PdfError> {
        if self.cache.is_none() {
            let (bytes, _) = export_pdf(state, self.ctx, &self.opts)?;
            let doc = self.ctx.backend.open(bytes.into(), None)?;
            self.cache = Some((state.pages().map(|p| p.id).collect(), doc));
        }
        let (ids, doc) = self.cache.as_ref().expect("rempli");
        let i = ids.iter().position(|p| *p == page).ok_or_else(|| PdfError::Export("page inconnue".into()))?;
        let (w, h) = doc.page_info(i)?.rendered_size();
        let req = RenderRequest {
            page: i,
            transform: Affine::scale(scale as f64, scale as f64),
            width: (w * scale).ceil().max(1.0) as u32,
            height: (h * scale).ceil().max(1.0) as u32,
            page_background: Some([255, 255, 255]),
            annotations: true,
        };
        doc.render(&req, &CancelToken::new())
    }
}

/// Format d'image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    /// PNG (sans perte).
    Png,
    /// JPEG de qualité 1–100.
    Jpeg(u8),
}

/// Encode une image (fond blanc sous la transparence pour le JPEG).
pub fn encode(bmp: &Bitmap, format: ImageFormat) -> Result<Vec<u8>, PdfError> {
    match format {
        ImageFormat::Png => bmp.to_png(),
        ImageFormat::Jpeg(q) => {
            let mut flat = bmp.clone();
            flat.flatten_on([255, 255, 255]);
            let rgb: Vec<u8> = flat.data.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
            let (w, h) = (u16::try_from(bmp.width), u16::try_from(bmp.height));
            let (Ok(w), Ok(h)) = (w, h) else { return Err(PdfError::Export("image trop grande pour JPEG".into())) };
            let mut out = Vec::new();
            jpeg_encoder::Encoder::new(&mut out, q.clamp(1, 100))
                .encode(&rgb, w, h, jpeg_encoder::ColorType::Rgb)
                .map_err(|e| PdfError::Export(e.to_string()))?;
            Ok(out)
        }
    }
}

/// Exporte les pages choisies (rangs visibles) en images. `dpi` : 72 = 1 px par point.
pub fn export_images(
    state: &NoteState,
    rasterizer: &mut dyn PageRasterizer,
    pages: Option<core::ops::Range<usize>>,
    dpi: f32,
    format: ImageFormat,
) -> Result<Vec<Vec<u8>>, PdfError> {
    let ids: Vec<PageId> = state.pages().map(|p| p.id).collect();
    let range = pages.unwrap_or(0..ids.len());
    let scale = dpi / 72.0;
    ids.get(range.start.min(ids.len())..range.end.min(ids.len()))
        .unwrap_or(&[])
        .iter()
        .map(|p| encode(&rasterizer.rasterize(state, *p, scale)?, format))
        .collect()
}
