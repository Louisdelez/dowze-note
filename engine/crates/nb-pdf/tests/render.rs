//! Rendu, structure et texte sur des PDF produits par nos soins.

mod common;

use std::sync::Arc;

use nb_model::values::{PageBackground, PdfFieldValue, PdfLayout, PdfPageSource, Size};
use nb_pdf::backend::hayro::HayroBackend;
use nb_pdf::backend::{open_with_prompt, PdfBackend, PdfDocument, RenderRequest};
use nb_pdf::geom::Affine;
use nb_pdf::structure::{FieldKind, LinkTarget};
use nb_pdf::tiles::{
    level_for_zoom, level_scale, visible_tiles, TileRenderer, TileSource, TILE_SIZE,
};
use nb_pdf::{CancelToken, PdfError, RectF};

/// Moteurs à tester : hayro toujours, pdfium si sa bibliothèque se charge.
fn backends() -> Vec<Arc<dyn PdfBackend>> {
    #[allow(unused_mut)]
    let mut v: Vec<Arc<dyn PdfBackend>> = vec![Arc::new(HayroBackend::new())];
    #[cfg(feature = "pdfium")]
    match nb_pdf::backend::pdfium::PdfiumBackend::shared() {
        Ok(b) => v.push(b),
        Err(e) => eprintln!("pdfium absent, tests pdfium sautés : {e}"),
    }
    v
}

fn open(b: &dyn PdfBackend, bytes: Vec<u8>) -> Arc<dyn PdfDocument> {
    b.open(bytes.into(), None).expect("ouverture")
}

fn full_page(doc: &dyn PdfDocument, page: usize, scale: f32) -> nb_pdf::Bitmap {
    let (w, h) = doc.page_info(page).unwrap().rendered_size();
    let req = RenderRequest {
        page,
        transform: Affine::scale(scale as f64, scale as f64),
        width: (w * scale).ceil() as u32,
        height: (h * scale).ceil() as u32,
        page_background: Some([255, 255, 255]),
        annotations: true,
    };
    doc.render(&req, &CancelToken::new()).unwrap()
}

#[test]
fn page_geometry_rotation_and_crop() {
    for b in backends() {
        let doc = open(&*b, common::sample_pdf());
        assert_eq!(doc.page_count(), 3);
        let p1 = doc.page_info(0).unwrap();
        assert_eq!(p1.rendered_size(), (612.0, 792.0));
        let p2 = doc.page_info(1).unwrap();
        assert_eq!(p2.rotate, 90);
        // CropBox 802 × 565, tournée d'un quart de tour.
        assert_eq!(p2.rendered_size(), (565.0, 802.0));
        assert_eq!(p2.media_box.width(), 842.0);
    }
}

#[test]
fn golden_pages() {
    let doc = open(&HayroBackend::new(), common::sample_pdf());
    for page in 0..3 {
        let bmp = full_page(&*doc, page, 1.0);
        common::check_golden(&format!("sample_p{}", page + 1), &bmp, 8, 0.002);
    }
    // Couleurs attendues au centre des formes de la page 1 (rectangle rouge, disque bleu).
    let bmp = full_page(&*doc, 0, 1.0);
    let red = common::mean_rgb(&bmp, 100, 220, 240, 300);
    assert!(red[0] > 200.0 && red[1] < 70.0 && red[2] < 70.0, "{red:?}");
    let blue = common::mean_rgb(&bmp, 400, 240, 440, 280);
    assert!(blue[2] > 200.0 && blue[0] < 70.0, "{blue:?}");
}

#[test]
fn backends_agree() {
    let bs = backends();
    if bs.len() < 2 {
        return;
    }
    let (da, db) = (
        open(&*bs[0], common::sample_pdf()),
        open(&*bs[1], common::sample_pdf()),
    );
    for page in 0..3 {
        let a = full_page(&*da, page, 1.0);
        let b = full_page(&*db, page, 1.0);
        assert_eq!((a.width, a.height), (b.width, b.height));
        // Seuls les bords anticrénelés diffèrent (polices et chemins rastérisés différemment).
        let r = common::diff_ratio(&a, &b, 48);
        eprintln!(
            "page {} : {:.3} % de pixels différents",
            page + 1,
            r * 100.0
        );
        assert!(r < 0.03, "page {} : {r}", page + 1);
    }
    // Ordre des canaux : le rectangle rouge reste rouge dans les deux moteurs.
    for d in [&da, &db] {
        let red = common::mean_rgb(&full_page(&**d, 0, 1.0), 100, 220, 240, 300);
        assert!(
            red[0] > 200.0 && red[2] < 70.0,
            "{} : {red:?}",
            d.backend_name()
        );
    }
}

#[test]
fn tiles_match_full_render_at_any_zoom() {
    for backend in backends() {
        let doc = open(&*backend, common::sample_pdf());
        let info = doc.page_info(0).unwrap();
        let bg = PageBackground {
            paper: None,
            pdf: Some(PdfPageSource {
                layout: PdfLayout::FitCropBox,
                total_pages: 3,
                ..Default::default()
            }),
            quarter_turns: 0,
            size: Size::new(612.0, 792.0),
            margins: Default::default(),
        };
        let src = TileSource::for_page(doc.clone(), 0, &bg, Default::default()).unwrap();
        for zoom in [0.37f32, 1.0, 2.3] {
            let level = level_for_zoom(zoom);
            let s = level_scale(level);
            let full = src.render_page(s, &CancelToken::new()).unwrap();
            let tiles = visible_tiles(
                Size::new(612.0, 792.0),
                level,
                &RectF::new(0.0, 0.0, 612.0, 792.0),
            );
            for (x, y) in tiles {
                let t = src.render_tile(level, x, y, &CancelToken::new()).unwrap();
                assert_eq!((t.width, t.height), (TILE_SIZE, TILE_SIZE));
                // Compare la partie commune.
                let (ox, oy) = (x as u32 * TILE_SIZE, y as u32 * TILE_SIZE);
                let mut bad = 0;
                let mut n = 0;
                for ty in (0..TILE_SIZE).step_by(7) {
                    for tx in (0..TILE_SIZE).step_by(7) {
                        let (fx, fy) = (ox + tx, oy + ty);
                        if fx + 1 >= full.width || fy + 1 >= full.height {
                            continue;
                        }
                        n += 1;
                        let (p, q) = (t.pixel(tx, ty), full.pixel(fx, fy));
                        if p.iter().zip(q.iter()).any(|(a, b)| a.abs_diff(*b) > 24) {
                            bad += 1;
                        }
                    }
                }
                assert!(
                    bad as f32 <= n as f32 * 0.01 + 1.0,
                    "zoom {zoom} tuile ({x},{y}) : {bad}/{n}"
                );
            }
        }
        let _ = info;
    }
}

#[test]
fn tile_renderer_background_and_cancel() {
    let doc = open(&HayroBackend::new(), common::big_pdf(4));
    let bg = PageBackground {
        paper: None,
        pdf: Some(PdfPageSource::default()),
        quarter_turns: 0,
        size: Size::new(612.0, 792.0),
        margins: Default::default(),
    };
    let src = TileSource::for_page(doc.clone(), 0, &bg, Default::default()).unwrap();
    let r = TileRenderer::new(2, 64 << 20);
    let (tx, rx) = std::sync::mpsc::channel();
    let mut tickets = Vec::new();
    for (x, y) in visible_tiles(
        Size::new(612.0, 792.0),
        4,
        &RectF::new(0.0, 0.0, 612.0, 792.0),
    ) {
        let tx = tx.clone();
        tickets.push(r.request(&src, 4, x, y, -(x + y), move |k, res| {
            tx.send((k, res.map(|b| b.byte_size()))).unwrap()
        }));
    }
    // Annule la moitié des demandes tout de suite.
    for t in tickets.iter().skip(tickets.len() / 2) {
        t.cancel();
    }
    drop(tx);
    let results: Vec<_> = rx.iter().collect();
    assert_eq!(results.len(), tickets.len());
    let ok = results.iter().filter(|(_, r)| r.is_ok()).count();
    let cancelled = results
        .iter()
        .filter(|(_, r)| matches!(r, Err(PdfError::Cancelled)))
        .count();
    assert_eq!(ok + cancelled, tickets.len());
    assert!(ok >= tickets.len() / 2);
    // Une tuile rendue est en cache.
    let (k, _) = results.iter().find(|(_, r)| r.is_ok()).unwrap();
    assert!(r.cached(k).is_some());
    // Budget réglable à chaud : réduit à une tuile, l'éviction est immédiate.
    assert_eq!(r.cache_budget(), 64 << 20);
    r.set_cache_budget(nb_pdf::tiles::TILE_BYTES);
    assert!(r.stats().cache_bytes <= nb_pdf::tiles::TILE_BYTES);
    assert_eq!(TileRenderer::with_defaults().cache_budget(), nb_pdf::tiles::DEFAULT_CACHE_BYTES);
}

#[test]
fn text_extraction_and_search() {
    for b in backends() {
        let doc = open(&*b, common::sample_pdf());
        let t = doc.text(0).unwrap();
        let s = t.text();
        assert!(s.contains("Bonjour le monde"), "{}: {s:?}", b.name());
        assert!(s.contains("Deuxieme ligne"), "{s:?}");
        let m = t.search("bonjour le MONDE", true);
        assert_eq!(m.len(), 1);
        let r = m[0].rects[0];
        // Ligne de base à y = 140, corps 14 pt.
        assert!(
            r.y0 > 120.0 && r.y1 < 150.0 && r.x0 > 68.0 && r.x0 < 76.0,
            "{r:?}"
        );
        // Surligneur aimanté sur « monde ».
        let i = s.find("monde").unwrap();
        let mbox = t.chars[s[..i].chars().count()].bbox;
        let hl = t
            .snap_highlight(&[(mbox.x0 + 1.0, 137.0), (mbox.x0 + 40.0, 136.0)], 12.0)
            .unwrap();
        assert!(
            t.text_of(hl.range.clone()).starts_with("monde"),
            "{:?}",
            t.text_of(hl.range)
        );
        // Page tournée : texte toujours extrait, boîtes dans l'espace rendu.
        let t2 = doc.text(1).unwrap();
        assert!(t2.text().contains("Page deux paysage"), "{:?}", t2.text());
        let c = t2.chars.iter().find(|c| c.ch == 'P').unwrap();
        assert!(c.bbox.x1 <= 565.0 && c.bbox.y1 <= 802.0);
    }
}

#[test]
fn outline_and_links() {
    for b in backends() {
        let doc = open(&*b, common::sample_pdf());
        let o = doc.outline().unwrap();
        assert_eq!(o.len(), 2);
        assert_eq!(o[0].title, "Chapitre 1");
        assert_eq!(o[0].page, Some(0));
        assert!(o[0].open);
        assert_eq!(o[0].children[0].title, "Section 1.1");
        assert_eq!(o[1].title, "Chapitre 2 — paysage");
        assert_eq!(o[1].page, Some(1));
        assert_eq!(o[1].children[0].page, Some(2));
        assert_eq!(o.iter().map(|i| i.depth()).max(), Some(2));
        let links = doc.links(0).unwrap();
        assert_eq!(links.len(), 2);
        assert!(links
            .iter()
            .any(|l| matches!(l.target, LinkTarget::Page { page: 2, .. })));
        assert!(links
            .iter()
            .any(|l| l.target == LinkTarget::Uri("https://example.org/dowze-note".into())));
        let internal = links
            .iter()
            .find(|l| matches!(l.target, LinkTarget::Page { .. }))
            .unwrap();
        assert!(
            internal.rect.y0 > 680.0 && internal.rect.y1 < 710.0,
            "{:?}",
            internal.rect
        );
    }
}

#[test]
fn form_fields_read() {
    for b in backends() {
        let doc = open(&*b, common::form_pdf());
        let f = doc.form_fields().unwrap();
        let by = |n: &str| {
            f.iter()
                .find(|x| x.name == n)
                .unwrap_or_else(|| panic!("champ {n}"))
        };
        assert!(matches!(by("nom").kind, FieldKind::Text { .. }));
        assert_eq!(by("nom").value, Some(PdfFieldValue::Text("Ada".into())));
        assert_eq!(by("accord").kind, FieldKind::CheckBox);
        assert_eq!(by("accord").value, Some(PdfFieldValue::Bool(false)));
        assert_eq!(by("accord").widgets[0].on_state.as_deref(), Some("Oui"));
        assert_eq!(by("choix").kind, FieldKind::Radio);
        assert_eq!(by("choix").options, vec!["A".to_string(), "B".to_string()]);
        assert_eq!(by("choix").value, Some(PdfFieldValue::Text("B".into())));
        assert!(matches!(
            by("pays").kind,
            FieldKind::Choice { combo: true, .. }
        ));
        assert_eq!(by("pays").options.len(), 3);
        // Widget du champ texte : y = 792 − 712 = 80 en espace rendu.
        let w = by("nom").widgets[0].rect;
        assert!(
            (w.y0 - 80.0).abs() < 0.5 && (w.x0 - 180.0).abs() < 0.5,
            "{w:?}"
        );
    }
}

#[test]
fn password_prompt() {
    let enc: Arc<[u8]> = common::encrypt(&common::sample_pdf(), "secret").into();
    for b in backends() {
        assert_eq!(
            b.open(enc.clone(), None).err(),
            Some(PdfError::PasswordRequired)
        );
        let mut asked = Vec::new();
        let (doc, pw) = open_with_prompt(&*b, enc.clone(), &mut |attempt: u32| {
            asked.push(attempt);
            Some(if attempt == 1 {
                "faux".to_string()
            } else {
                "secret".to_string()
            })
        })
        .unwrap();
        assert_eq!(asked, vec![1, 2]);
        assert_eq!(pw.as_deref(), Some("secret"));
        assert_eq!(doc.page_count(), 3);
        assert!(doc.text(0).unwrap().text().contains("Bonjour"));
        // Annulation.
        let r = open_with_prompt(&*b, enc.clone(), &mut |_: u32| None);
        assert_eq!(r.err(), Some(PdfError::Cancelled));
    }
}

#[test]
fn quarter_turn_tiles_and_night_mode() {
    use nb_pdf::night::Inversion;
    for backend in backends() {
        let doc = open(&*backend, common::sample_pdf());
        let mk = |q: u8| PageBackground {
            paper: None,
            pdf: Some(PdfPageSource::default()),
            quarter_turns: q,
            size: Size::new(612.0, 792.0),
            margins: Default::default(),
        };
        let a = TileSource::for_page(doc.clone(), 0, &mk(0), Inversion::None)
            .unwrap()
            .render_page(0.5, &CancelToken::new())
            .unwrap();
        let b = TileSource::for_page(doc.clone(), 0, &mk(1), Inversion::None)
            .unwrap()
            .render_page(0.5, &CancelToken::new())
            .unwrap();
        assert_eq!((a.width, a.height), (306, 396));
        assert_eq!((b.width, b.height), (396, 306));
        // Quart de tour horaire : B(X, Y) = A(Y, h − 1 − X).
        let mut bad = 0;
        let mut n = 0;
        for y in (2..b.height - 2).step_by(5) {
            for x in (2..b.width - 2).step_by(5) {
                n += 1;
                let p = b.pixel(x, y);
                let q = a.pixel(y, a.height - 1 - x);
                if p.iter().zip(q.iter()).any(|(u, v)| u.abs_diff(*v) > 40) {
                    bad += 1;
                }
            }
        }
        assert!(bad * 100 < n * 2, "{} : {bad}/{n}", backend.name());
        // Mode nuit : fond noir, rectangle rouge → cyan.
        let night = TileSource::for_page(doc.clone(), 0, &mk(0), Inversion::Full)
            .unwrap()
            .render_page(0.5, &CancelToken::new())
            .unwrap();
        assert!(night.pixel(5, 5)[..3].iter().all(|c| *c < 5));
        let red = common::mean_rgb(&night, 50, 110, 120, 150);
        assert!(red[0] < 60.0 && red[1] > 180.0 && red[2] > 180.0, "{red:?}");
        if backend.name() == "hayro" {
            common::check_golden("night_p1", &night, 8, 0.003);
        }
    }
}

#[test]
fn document_cache_is_bounded() {
    use nb_pdf::backend::cache::DocumentCache;
    let assets = Arc::new(nb_pdf::MemoryAssets::new());
    let hashes: Vec<_> = (0..4)
        .map(|i| assets.insert(common::big_pdf(i + 1)))
        .collect();
    let cache = DocumentCache::new(Arc::new(HayroBackend::new()), assets.clone(), 2);
    for h in &hashes {
        let d = cache.get(h).unwrap();
        assert!(d.page_count() >= 1);
    }
    assert_eq!(cache.len(), 2);
    let again = cache.get(&hashes[3]).unwrap();
    assert_eq!(again.page_count(), 4);
    let mut v = std::collections::BTreeMap::new();
    v.insert("x".to_string(), PdfFieldValue::Bool(true));
    assert!(cache.get_filled(&hashes[0], &v).is_ok());
    assert_eq!(cache.len(), 2);
}

#[test]
#[ignore]
fn dump_backend_renders() {
    let bs = backends();
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target-pdf/dump");
    std::fs::create_dir_all(&dir).unwrap();
    for b in bs {
        for p in 0..3 {
            let bmp = full_page(&*open(&*b, common::sample_pdf()), p, 1.0);
            std::fs::write(
                dir.join(format!("{}_p{}.png", b.name(), p + 1)),
                bmp.to_png().unwrap(),
            )
            .unwrap();
        }
    }
}
