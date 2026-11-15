//! Export des pages d'une note en images (PNG, JPEG), une image par page.
//!
//! Rendu sans GPU : la note est exportée en PDF (même contenu que l'export PDF : papier, fonds
//! PDF, encre, formes, texte, images), puis chaque page est rendue par le moteur PDF
//! (`nb_pdf::export::images::PdfRasterizer`). Fonctionne donc aussi en wasm.

use nb_model::state::NoteState;
use nb_pdf::export::images::{encode, PageRasterizer, PdfRasterizer};

pub use nb_pdf::export::images::ImageFormat;

/// Police du texte exporté sans `nb-text` (Inter, OFL).
#[cfg(not(feature = "text"))]
const EXPORT_FONT: &[u8] = include_bytes!("../../nb-text/fonts/InterVariable.ttf");

/// Échelle maximale (pixels par point) : 8 = 576 ppp.
pub const MAX_SCALE: f32 = 8.0;

/// Exporte les pages `pages` (rangs, toutes si `None`) à `scale` pixels par point (1 = 72 ppp,
/// borné à [`MAX_SCALE`]). Renvoie `(nom de fichier, octets)` par page, dans l'ordre demandé.
pub fn export_page_images(svc: &crate::pdf::PdfService, state: &NoteState, format: ImageFormat, scale: f32, pages: Option<Vec<usize>>) -> Result<Vec<(String, Vec<u8>)>, String> {
    #[cfg(feature = "text")]
    let layout = crate::text::PdfTextLayout::default();
    #[cfg(not(feature = "text"))]
    let layout = nb_pdf::export::text::BasicTextLayout::new(nb_pdf::export::text::FontData { data: EXPORT_FONT.to_vec().into(), index: 0 }).ok_or_else(|| crate::i18n::t("export-font-unreadable"))?;
    let ctx = nb_pdf::export::ExportContext { assets: &*svc.assets, backend: &*svc.backend, text: &layout, ink: nb_ink::InkConstants::default() };
    let mut raster = PdfRasterizer::new(&ctx, nb_pdf::export::ExportOptions::default());
    let ids: Vec<_> = state.pages().map(|p| p.id).collect();
    let wanted = pages.unwrap_or_else(|| (0..ids.len()).collect());
    let scale = scale.clamp(0.1, MAX_SCALE);
    let title = file_stem(&state.metadata.title.value);
    let ext = match format {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg(_) => "jpg",
    };
    let mut out = Vec::with_capacity(wanted.len());
    for i in wanted {
        let Some(id) = ids.get(i) else { return Err(format!("page {} inexistante", i + 1)) };
        let bmp = raster.rasterize(state, *id, scale).map_err(|e| format!("Rendu de la page {} impossible : {e}", i + 1))?;
        let bytes = encode(&bmp, format).map_err(|e| e.to_string())?;
        let name = if ids.len() == 1 { format!("{title}.{ext}") } else { format!("{title} - page {}.{ext}", i + 1) };
        out.push((name, bytes));
    }
    Ok(out)
}

/// Nom de fichier sûr tiré du titre (« Sans titre » si vide).
fn file_stem(title: &str) -> String {
    let s: String = title.chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '-' } else { c }).collect();
    let s = s.trim().trim_matches('.').to_string();
    if s.is_empty() {
        crate::i18n::t("library-untitled")
    } else {
        s.chars().take(120).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{PointerEvent, PointerPhase, PointerSample};

    #[test]
    fn exports_one_png_per_page_with_ink() {
        let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(4));
        ed.resize(900.0, 700.0);
        ed.set_title("Cours : chimie/organique");
        ed.pointer(&PointerEvent::single(PointerPhase::Down, PointerSample::mouse(100.0, 200.0, 0.0)), 0.0);
        for i in 1..20 {
            let t = i as f64 * 8.0;
            ed.pointer(&PointerEvent::single(PointerPhase::Move, PointerSample::mouse(100.0 + i as f32 * 12.0, 200.0, t)), t);
        }
        ed.pointer(&PointerEvent::single(PointerPhase::Up, PointerSample::mouse(340.0, 200.0, 170.0)), 170.0);
        let svc = crate::pdf::PdfService::new();
        let out = export_page_images(&svc, ed.note.state(), ImageFormat::Png, 1.0, None).unwrap();
        assert_eq!(out.len(), 1);
        let (name, png) = &out[0];
        assert_eq!(name, "Cours - chimie-organique.png");
        let img = image::load_from_memory(png).unwrap().to_rgba8();
        let (w, h, rgba) = (img.width(), img.height(), img.into_raw());
        let page = ed.pages[0].rect;
        assert_eq!((w, h), (page.width().ceil() as u32, page.height().ceil() as u32));
        let dark = rgba.chunks_exact(4).filter(|p| p[0] < 100 && p[1] < 100 && p[2] < 100).count();
        assert!(dark > 50, "le trait apparaît ({dark} pixels sombres)");
        // JPEG, page demandée, échelle 2.
        let jpg = export_page_images(&svc, ed.note.state(), ImageFormat::Jpeg(85), 2.0, Some(vec![0])).unwrap();
        assert!(jpg[0].1.starts_with(&[0xFF, 0xD8]));
        assert!(jpg[0].0.ends_with(".jpg"));
        assert!(export_page_images(&svc, ed.note.state(), ImageFormat::Png, 1.0, Some(vec![3])).is_err());
    }
}
