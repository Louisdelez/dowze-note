//! Mesures sur un PDF synthétique de 1 000 pages (produit par krilla) : ouverture, première
//! tuile, mémoire, texte, export. À lancer en mode release :
//!
//! ```text
//! CARGO_TARGET_DIR=target-pdf cargo test --release -p nb-pdf --test perf -- --ignored --nocapture
//! ```

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

use nb_model::note::{Note, NoteHeader};
use nb_model::prelude::*;
use nb_pdf::backend::hayro::HayroBackend;
use nb_pdf::backend::PdfBackend;
use nb_pdf::export::text::{BasicTextLayout, FontData};
use nb_pdf::export::{export_pdf, ExportContext, ExportOptions};
use nb_pdf::import::{self, ImportOptions};
use nb_pdf::tiles::{level_for_zoom, visible_tiles, TileRenderer, TileSource};
use nb_pdf::{CancelToken, MemoryAssets, RectF};

struct Counting;

static CUR: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let c = CUR.fetch_add(l.size(), Ordering::Relaxed) + l.size();
            PEAK.fetch_max(c, Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) };
        CUR.fetch_sub(l.size(), Ordering::Relaxed);
    }
}

#[global_allocator]
static A: Counting = Counting;

fn mb(b: usize) -> f64 {
    b as f64 / (1024.0 * 1024.0)
}

fn reset_peak() -> usize {
    let c = CUR.load(Ordering::Relaxed);
    PEAK.store(c, Ordering::Relaxed);
    c
}

#[test]
#[ignore]
fn thousand_pages() {
    let t = Instant::now();
    let bytes: Arc<[u8]> = common::big_pdf(1000).into();
    eprintln!("génération : {:?}, {:.1} Mo", t.elapsed(), mb(bytes.len()));

    let backends: Vec<Arc<dyn PdfBackend>> = {
        #[allow(unused_mut)]
        let mut v: Vec<Arc<dyn PdfBackend>> = vec![Arc::new(HayroBackend::new())];
        #[cfg(feature = "pdfium")]
        if let Ok(b) = nb_pdf::backend::pdfium::PdfiumBackend::shared() {
            v.push(b);
        }
        v
    };
    for backend in backends {
        let base = reset_peak();
        let t = Instant::now();
        let doc = backend.open(bytes.clone(), None).unwrap();
        let open = t.elapsed();
        assert_eq!(doc.page_count(), 1000);
        let open_mem = PEAK.load(Ordering::Relaxed) - base;
        let t = Instant::now();
        for i in 0..1000 {
            doc.page_info(i).unwrap();
        }
        let infos = t.elapsed();

        // Première tuile de la page 500 au zoom 1 (niveau 0), puis la page entière à 200 %.
        let bg = PageBackground { paper: None, pdf: Some(PdfPageSource::default()), quarter_turns: 0, size: Size::new(612.0, 792.0), margins: Default::default() };
        let src = TileSource::for_page(doc.clone(), 499, &bg, Default::default()).unwrap();
        let t = Instant::now();
        let first = src.render_tile(0, 0, 0, &CancelToken::new()).unwrap();
        let first_tile = t.elapsed();
        assert_eq!(first.width, 512);
        let level = level_for_zoom(2.0);
        let tiles = visible_tiles(Size::new(612.0, 792.0), level, &RectF::new(0.0, 0.0, 612.0, 792.0));
        let renderer = TileRenderer::with_defaults();
        let t = Instant::now();
        let (tx, rx) = std::sync::mpsc::channel();
        for (x, y) in &tiles {
            let tx = tx.clone();
            renderer.request(&src, level, *x, *y, 0, move |_, r| tx.send(r.is_ok()).unwrap());
        }
        drop(tx);
        assert!(rx.iter().all(|ok| ok));
        let page_tiles = t.elapsed();

        // Parcours des 1 000 pages en vignettes (cache borné).
        let base2 = reset_peak();
        let small = TileRenderer::new(4, 32 << 20);
        let t = Instant::now();
        let (tx, rx) = std::sync::mpsc::channel();
        for p in 0..1000 {
            let s = TileSource::for_page(doc.clone(), p, &bg, Default::default()).unwrap();
            let tx = tx.clone();
            small.request(&s, -4, 0, 0, 0, move |_, r| tx.send(r.is_ok()).unwrap());
        }
        drop(tx);
        assert!(rx.iter().all(|ok| ok));
        let thumbs = t.elapsed();
        let thumbs_peak = PEAK.load(Ordering::Relaxed).saturating_sub(base2);
        let cache = small.stats().cache_bytes;
        assert!(cache <= 32 << 20);

        let t = Instant::now();
        let text = doc.text(733).unwrap();
        let text_time = t.elapsed();
        assert!(text.text().contains("Page 734"));
        eprintln!(
            "[{}] ouverture {open:?} (+{:.1} Mo) ; géométrie des 1 000 pages {infos:?} ; 1re tuile 512 px {first_tile:?} ; \
             page entière à 200 % ({} tuiles, {} fils) {page_tiles:?} ; 1 000 vignettes {thumbs:?} (pic +{:.1} Mo, cache {:.1} Mo) ; texte d'une page {text_time:?}",
            backend.name(),
            mb(open_mem),
            tiles.len(),
            4,
            mb(thumbs_peak),
            mb(cache),
        );
    }

    // Export d'une note de 1 000 pages PDF annotées (un bloc texte toutes les 10 pages).
    let backend = HayroBackend::new();
    let assets = Arc::new(MemoryAssets::new());
    let prepared = import::prepare(&backend, bytes.clone(), "gros.pdf", None, &ImportOptions::default()).unwrap();
    assets.insert(prepared.bytes.clone());
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    let t = Instant::now();
    let pages = import::note_from_pdf(&mut note, "gros.pdf", &prepared, &ImportOptions::default()).unwrap();
    let import_time = t.elapsed();
    for (i, p) in pages.iter().enumerate().step_by(10) {
        let b = note.create_text_block(*p, Point::new(300.0, 700.0));
        note.insert_text(b, 0, &format!("Note {i}"));
    }
    let tl = BasicTextLayout::new(FontData { data: Arc::new(common::font_bytes()), index: 0 }).unwrap();
    let ctx = ExportContext { assets: &*assets, backend: &backend, text: &tl, ink: Default::default() };
    let base = reset_peak();
    let t = Instant::now();
    let (out, report) = export_pdf(note.state(), &ctx, &ExportOptions::default()).unwrap();
    let export = t.elapsed();
    let export_peak = PEAK.load(Ordering::Relaxed).saturating_sub(base);
    assert_eq!(report.vector_pdf_pages, 1000);
    let re = backend.open(out.clone().into(), None).unwrap();
    assert_eq!(re.page_count(), 1000);
    assert!(re.text(990).unwrap().text().contains("Note 990"));
    eprintln!(
        "import (1 op CreatePages) {import_time:?} ; export de 1 000 pages {export:?} ({:.1} Mo, pic +{:.1} Mo)",
        mb(out.len()),
        mb(export_peak)
    );
}
