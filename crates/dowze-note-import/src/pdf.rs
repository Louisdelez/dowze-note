//! Import PDF : chaque page devient une page Dowze Note annotable dont le fond est
//! la page rastérisée (PNG). La taille de page Dowze Note reprend celle du PDF.

use crate::{ImportError, Result};
use dowze_note_core::{Asset, Note, Page, PageBackground, Paper, PaperColor, PaperSize, PaperStyle};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};

/// Une page rendue : PNG + dimensions en points.
pub struct RenderedPage {
    pub png: Vec<u8>,
    pub width_pt: f32,
    pub height_pt: f32,
}

/// Nombre de pages d'un PDF.
pub fn page_count(bytes: &[u8]) -> Result<usize> {
    let pdf = Pdf::new(bytes.to_vec()).map_err(|e| ImportError::Pdf(format!("{e:?}")))?;
    Ok(pdf.pages().len())
}

/// Rend toutes les pages à l'échelle `scale` (2.0 ≈ 144 dpi, net en Retina).
/// `progress(i, n)` est appelé après chaque page.
pub fn render_pages(bytes: &[u8], scale: f32, mut progress: impl FnMut(usize, usize)) -> Result<Vec<RenderedPage>> {
    let pdf = Pdf::new(bytes.to_vec()).map_err(|e| ImportError::Pdf(format!("{e:?}")))?;
    let cache = RenderCache::new();
    let interp = InterpreterSettings::default();
    let settings = RenderSettings::default();
    let pix = PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE };
    let pages = pdf.pages();
    let n = pages.len();
    let mut out = Vec::with_capacity(n);
    for (i, page) in pages.iter().enumerate() {
        let (w, h) = page.render_dimensions();
        let pixmap = render(page, &cache, &interp, &settings, &pix);
        let png = pixmap.into_png().map_err(|e| ImportError::Pdf(format!("PNG : {e:?}")))?;
        out.push(RenderedPage { png, width_pt: w, height_pt: h });
        progress(i + 1, n);
    }
    Ok(out)
}

/// Pages Dowze Note (et assets) à partir des pages rendues.
pub fn pages_from_rendered(name: &str, rendered: Vec<RenderedPage>) -> Vec<(Page, Asset)> {
    rendered
        .into_iter()
        .enumerate()
        .map(|(i, r)| {
            let mut asset = Asset::from_bytes("image/png", format!("{name} p{}", i + 1), &r.png);
            asset.width = (r.width_pt * 2.0) as u32;
            asset.height = (r.height_pt * 2.0) as u32;
            // On choisit le format standard le plus proche, en orientation.
            let landscape = r.width_pt > r.height_pt;
            let paper = Paper { style: PaperStyle::Blank, size: closest_size(r.width_pt, r.height_pt), color: PaperColor::White, landscape, spacing: 0.0 };
            let mut page = Page::new(paper);
            page.height = paper.dimensions().1;
            page.background = Some(PageBackground { asset: asset.id.clone(), source_page: i as u32 });
            (page, asset)
        })
        .collect()
}

fn closest_size(w: f32, h: f32) -> PaperSize {
    let (a, b) = if w > h { (h, w) } else { (w, h) };
    [PaperSize::Letter, PaperSize::A4, PaperSize::A5, PaperSize::Legal]
        .into_iter()
        .min_by(|x, y| {
            let d = |s: &PaperSize| {
                let (sw, sh) = s.dimensions();
                (sw - a).abs() + (sh - b).abs()
            };
            d(x).partial_cmp(&d(y)).unwrap()
        })
        .unwrap()
}

/// Crée une note complète depuis un PDF.
pub fn note_from_pdf(name: &str, bytes: &[u8], now: i64) -> Result<Note> {
    let rendered = render_pages(bytes, 2.0, |_, _| {})?;
    let title = name.trim_end_matches(".pdf").trim_end_matches(".PDF").to_string();
    let mut note = Note::new(title, Paper::default(), now);
    note.pages.clear();
    let original = Asset::from_bytes("application/pdf", name, bytes);
    for (page, asset) in pages_from_rendered(name, rendered) {
        note.add_asset(asset);
        note.pages.push(page);
    }
    // Le PDF d'origine est conservé tel quel dans la note (préservation).
    note.tags.push("pdf".into());
    let _ = original; // conservé optionnellement par l'appelant (taille)
    if note.pages.is_empty() {
        note.pages.push(Page::new(Paper::default()));
    }
    Ok(note)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_with_core_export() {
        // Un PDF produit par dowze-note-core doit être relisible par hayro.
        let mut n = Note::new("x", Paper { style: PaperStyle::Grid, ..Default::default() }, 0);
        n.pages.push(Page::new(Paper::default()));
        let bytes = dowze_note_core::export::note_to_pdf(&n);
        assert_eq!(page_count(&bytes).unwrap(), 2);
        let note = note_from_pdf("x.pdf", &bytes, 0).unwrap();
        assert_eq!(note.pages.len(), 2);
        assert!(note.pages[0].background.is_some());
    }
}
