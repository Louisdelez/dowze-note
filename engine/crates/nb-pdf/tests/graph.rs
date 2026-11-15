//! Export PDF des graphes de fonctions : chemins vectoriels + vrai texte, rotation comprise.
#![cfg(feature = "graph")]

mod common;

use std::sync::Arc;

use nb_model::entities::{GraphProps, PlacementPatch};
use nb_model::note::{Note, NoteHeader};
use nb_model::op::{Payload, PlacementChange};
use nb_model::prelude::*;
use nb_pdf::backend::hayro::HayroBackend;
use nb_pdf::backend::{PdfBackend, PdfDocument, RenderRequest};
use nb_pdf::export::text::{BasicTextLayout, FontData};
use nb_pdf::export::{export_pdf, ExportContext, ExportOptions};
use nb_pdf::geom::Affine;
use nb_pdf::{CancelToken, MemoryAssets};

fn props(src: &[&str], pi: bool) -> GraphProps {
    let mut spec = nb_plot::GraphSpec::of(src);
    spec.pi_units = pi;
    spec.x_label = "temps".into();
    nb_plot::model::props_of(&spec)
}

fn export(note: &Note) -> (Vec<u8>, nb_pdf::export::ExportReport) {
    let backend = HayroBackend::new();
    let tl = BasicTextLayout::new(FontData { data: Arc::new(common::font_bytes()), index: 0 }).unwrap();
    let assets = MemoryAssets::new();
    let ctx = ExportContext { assets: &assets, backend: &backend, text: &tl, ink: Default::default() };
    export_pdf(note.state(), &ctx, &ExportOptions::default()).unwrap()
}

fn blue_pixels(doc: &dyn PdfDocument, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
    let (w, h) = doc.page_info(0).unwrap().rendered_size();
    let bmp = doc
        .render(
            &RenderRequest { page: 0, transform: Affine::scale(1.0, 1.0), width: w.ceil() as u32, height: h.ceil() as u32, page_background: Some([255, 255, 255]), annotations: true },
            &CancelToken::new(),
        )
        .unwrap();
    let mut n = 0;
    for y in y0..y1.min(bmp.height) {
        for x in x0..x1.min(bmp.width) {
            let i = ((y * bmp.width + x) * 4) as usize;
            let p = &bmp.data[i..i + 4];
            if p[2] > 170 && p[0] < 100 {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn graph_exports_as_vectors_and_real_text() {
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    let page = note.append_page();
    note.create_graph(page, Point::new(40.0, 60.0), props(&["x^2 - 2", "sin x"], true));
    let (bytes, report) = export(&note);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let backend = HayroBackend::new();
    let doc = backend.open(bytes.clone().into(), None).unwrap();
    // Étiquettes en vrai texte : lettres, π, coordonnées des points remarquables.
    let t = doc.text(0).unwrap().text();
    assert!(t.contains("temps"), "{t:?}");
    assert!(t.contains('π'), "{t:?}");
    assert!(t.contains("(0,") || t.contains("(-"), "{t:?}");
    // Courbe bleue dans le cadre (vectoriel : rendu net à toute échelle).
    assert!(blue_pixels(&*doc, 40, 60, 400, 330) > 200);
    assert_eq!(blue_pixels(&*doc, 420, 400, 600, 780), 0);
}

#[test]
fn rotated_graph_follows_its_placement() {
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    let page = note.append_page();
    let g = note.create_graph(page, Point::new(400.0, 60.0), props(&["x"], false));
    // Quart de tour : le cadre 360 × 270 occupe x ∈ [130, 400], y ∈ [60, 420].
    note.commit(Payload::ModifyPlacements(vec![PlacementChange { target: g, patch: PlacementPatch { rotation: Some(std::f32::consts::FRAC_PI_2), ..Default::default() } }]));
    let (bytes, _) = export(&note);
    let backend = HayroBackend::new();
    let doc = backend.open(bytes.into(), None).unwrap();
    assert!(blue_pixels(&*doc, 130, 60, 400, 420) > 100);
    assert_eq!(blue_pixels(&*doc, 400, 60, 612, 420), 0);
    assert!(doc.text(0).unwrap().text().contains("temps"));
}
