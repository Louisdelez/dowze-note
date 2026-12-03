//! Aller-retour import → annotation → export → nouveau rendu, formulaires, opérations de pages.

mod common;

use std::sync::Arc;

use nb_ink::{build_stroke, synth, vec2, Brush, EncodedStroke, InkConstants};
use nb_model::entities::{BlockProps, InkProps, ShapeProps};
use nb_model::note::{Note, NoteHeader};
use nb_model::op::{Payload, PdfFieldChange};
use nb_model::prelude::*;
use nb_pdf::backend::hayro::HayroBackend;
use nb_pdf::backend::{PdfBackend, PdfDocument, RenderRequest};
use nb_pdf::export::images::{export_images, ImageFormat, PdfRasterizer};
use nb_pdf::export::text::{BasicTextLayout, FontData};
use nb_pdf::export::{export_pdf, ExportContext, ExportOptions, PdfA};
use nb_pdf::geom::Affine;
use nb_pdf::import::{self, AddSpace, ImportOptions};
use nb_pdf::structure::LinkTarget;
use nb_pdf::{CancelToken, MemoryAssets};

fn render(doc: &dyn PdfDocument, page: usize, scale: f32) -> nb_pdf::Bitmap {
    let (w, h) = doc.page_info(page).unwrap().rendered_size();
    doc.render(
        &RenderRequest {
            page,
            transform: Affine::scale(scale as f64, scale as f64),
            width: (w * scale).ceil() as u32,
            height: (h * scale).ceil() as u32,
            page_background: Some([255, 255, 255]),
            annotations: true,
        },
        &CancelToken::new(),
    )
    .unwrap()
}

fn layout() -> BasicTextLayout {
    BasicTextLayout::new(FontData { data: Arc::new(common::font_bytes()), index: 0 }).unwrap()
}

fn add_stroke(note: &mut Note, page: PageId, brush: Brush, samples: Vec<nb_ink::InputSample>, c: &InkConstants) -> EntityId {
    let stroke = build_stroke(brush, c, &samples).unwrap();
    let enc = EncodedStroke::encode(&stroke, c);
    let tool = match brush.tool {
        nb_ink::Tool::Highlighter => Tool::Highlighter,
        _ => Tool::Pen,
    };
    let style = match brush.style {
        nb_ink::StrokeStyle::VariableWidth => StrokeStyle::VariableWidth,
        _ => StrokeStyle::FixedWidth,
    };
    note.create_ink(
        page,
        Point::new(enc.origin.x, enc.origin.y),
        InkProps {
            tool,
            style,
            color: Color { r: brush.color.r, g: brush.color.g, b: brush.color.b, a: brush.color.a },
            width: brush.width,
            path: enc.path,
            ..Default::default()
        },
    )
}

struct Fixture {
    note: Note,
    assets: Arc<MemoryAssets>,
    pdf_hash: AssetHash,
}

fn annotated_note() -> Fixture {
    let backend = HayroBackend::new();
    let c = InkConstants::default();
    let assets = Arc::new(MemoryAssets::new());
    let prepared = import::prepare(&backend, common::sample_pdf().into(), "essai.pdf", None, &ImportOptions::default()).unwrap();
    assets.insert(prepared.bytes.clone());
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    let pages = import::note_from_pdf(&mut note, "essai.pdf", &prepared, &ImportOptions::default()).unwrap();
    assert_eq!(pages.len(), 3);
    let p1 = pages[0];
    // Encre : un mot cursif noir et une vague bleue.
    let mut rng = synth::Rng::new(7);
    add_stroke(&mut note, p1, Brush::fountain(&c), synth::cursive_word(vec2(330.0, 560.0), 40.0, 5, &mut rng, 0.0), &c);
    let mut blue = Brush::ballpoint(&c);
    blue.color = nb_ink::Rgba8::rgb(20, 60, 200);
    blue.width = 3.0;
    add_stroke(&mut note, p1, blue, synth::wave(vec2(330.0, 620.0), 220.0, 15.0, 0.0), &c);
    // Surligneur sur « Bonjour le monde » (ligne de base 140, corps 14).
    let hl = Brush::highlighter(&c);
    let samples: Vec<_> = (0..40).map(|i| nb_ink::InputSample::new(72.0 + i as f32 * 3.0, 135.0, i as f64 * 8.0)).collect();
    add_stroke(&mut note, p1, hl, samples, &c);
    // Forme : ellipse rouge à bord épais, sur la page 3.
    note.commit(Payload::CreateShape {
        placement: PlacementProps { page: pages[2], origin: Point::new(300.0, 300.0), ..Default::default() },
        props: Box::new(ShapeProps { geometry: ShapeGeometry::Ellipse { size: Size::new(160.0, 90.0) }, color: Color::rgb(200, 0, 0), border_width: 5.0, ..Default::default() }),
    });
    // Bloc texte sur la page 1.
    let tb = note.create_text_block(p1, Point::new(330.0, 440.0));
    note.insert_text(tb, 0, "Annotation Dowze Note");
    // Image (PNG) sur la page 3, retournée horizontalement.
    let png = common::gradient_png(40, 30);
    let meta = nb_pdf::asset_meta(&png, "image.png", "image/png");
    assets.insert(png);
    note.create_block(
        pages[2],
        Point::new(72.0, 500.0),
        BlockProps {
            kind: BlockKind::Image,
            size: Size::new(200.0, 150.0),
            image: Some(ImageAsset { meta, pixel_size: Size::new(40.0, 30.0) }),
            flip_horizontal: true,
            ..Default::default()
        },
        None,
    );
    Fixture { note, assets, pdf_hash: prepared.meta.hash }
}

#[test]
fn import_maps_pages_and_layout() {
    let f = annotated_note();
    let st = f.note.state();
    assert_eq!(st.page_count(), 3);
    let p: Vec<_> = st.pages().collect();
    // Page 2 : tournée par /Rotate → taille de page 565 × 802.
    assert_eq!(p[1].props.background.value.size, Size::new(565.0, 802.0));
    for (i, page) in p.iter().enumerate() {
        assert_eq!(st.pdf_page_index(page.id), Some(i as u32));
        let src = page.props.background.value.pdf.as_ref().unwrap();
        assert_eq!(src.total_pages, 3);
        assert_eq!(src.layout, PdfLayout::FitCropBox);
        assert_eq!(src.meta.hash, f.pdf_hash);
    }
    assert_eq!(st.metadata.title.value, "essai");
}

#[test]
fn export_roundtrip_keeps_vector_pages_and_annotations() {
    let f = annotated_note();
    let backend = HayroBackend::new();
    let tl = layout();
    let ctx = ExportContext { assets: &*f.assets, backend: &backend, text: &tl, ink: InkConstants::default() };
    let t0 = std::time::Instant::now();
    let (bytes, report) = export_pdf(f.note.state(), &ctx, &ExportOptions::default()).unwrap();
    eprintln!("export 3 pages : {:?}, {} octets, {report:?}", t0.elapsed(), bytes.len());
    assert_eq!(report.pages, 3);
    assert_eq!(report.vector_pdf_pages, 3);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);

    let out = backend.open(bytes.into(), None).unwrap();
    assert_eq!(out.page_count(), 3);
    assert_eq!(out.page_info(1).unwrap().rendered_size(), (565.0, 802.0));
    // Texte : celui du PDF d'origine (vectoriel) et celui du bloc (vrai texte).
    let t = out.text(0).unwrap().text();
    assert!(t.contains("Bonjour le monde"), "{t:?}");
    assert!(t.contains("Annotation Dowze Note"), "{t:?}");
    // Liens recréés : page 3 et adresse externe.
    let links = out.links(0).unwrap();
    assert!(links.iter().any(|l| matches!(l.target, LinkTarget::Page { page: 2, .. })), "{links:?}");
    assert!(links.iter().any(|l| l.target == LinkTarget::Uri("https://example.org/dowze-note".into())));
    // Plan rapporté aux pages exportées.
    let o = out.outline().unwrap();
    assert_eq!(o.len(), 2);
    assert_eq!(o[1].page, Some(1));

    // Nouveau rendu : identique à l'original hors annotations.
    let src = backend.open(common::sample_pdf().into(), None).unwrap();
    let a = render(&*src, 0, 1.0);
    let b = render(&*out, 0, 1.0);
    let red_a = common::mean_rgb(&a, 100, 220, 240, 300);
    let red_b = common::mean_rgb(&b, 100, 220, 240, 300);
    for k in 0..3 {
        assert!((red_a[k] - red_b[k]).abs() < 2.0, "{red_a:?} {red_b:?}");
    }
    let image_a = common::mean_rgb(&a, 80, 460, 320, 630);
    let image_b = common::mean_rgb(&b, 80, 460, 320, 630);
    for k in 0..3 {
        assert!((image_a[k] - image_b[k]).abs() < 3.0, "{image_a:?} {image_b:?}");
    }
    // Encre noire présente là où l'original est blanc.
    let ink = common::mean_rgb(&b, 330, 520, 560, 600);
    let blank = common::mean_rgb(&a, 330, 520, 560, 600);
    assert!(blank[0] > 250.0 && ink[0] < blank[0] - 8.0, "{ink:?}");
    // Surligneur en « multiplier » : fond jaune, texte noir toujours lisible.
    let hl = common::mean_rgb(&b, 150, 129, 160, 131);
    // Jaune #fff600 à 42 % en « multiplier » sur blanc : B = 255 × (1 − 0,42) ≈ 148.
    assert!(hl[0] > 240.0 && hl[1] > 235.0 && (hl[2] - 148.0).abs() < 12.0, "{hl:?}");
    common::check_golden("roundtrip_p1", &b, 8, 0.003);
    common::check_golden("roundtrip_p2", &render(&*out, 1, 1.0), 8, 0.003);
    common::check_golden("roundtrip_p3", &render(&*out, 2, 1.0), 8, 0.003);
}

#[test]
fn export_options() {
    let f = annotated_note();
    let backend = HayroBackend::new();
    let tl = layout();
    let ctx = ExportContext { assets: &*f.assets, backend: &backend, text: &tl, ink: InkConstants::default() };
    // Plage de pages.
    let (bytes, r) = export_pdf(f.note.state(), &ctx, &ExportOptions { pages: Some(2..3), ..Default::default() }).unwrap();
    assert_eq!(r.pages, 1);
    let one = backend.open(bytes.into(), None).unwrap();
    assert_eq!(one.page_count(), 1);
    assert!(one.text(0).unwrap().text().contains("Destination du lien"));
    // Annotations seules : plus de texte d'origine, l'ellipse reste.
    let (bytes, r) = export_pdf(f.note.state(), &ctx, &ExportOptions { annotations_only: true, ..Default::default() }).unwrap();
    assert_eq!(r.vector_pdf_pages, 0);
    let ann = backend.open(bytes.into(), None).unwrap();
    assert!(!ann.text(0).unwrap().text().contains("Bonjour"));
    let bmp = render(&*ann, 2, 1.0);
    common::check_golden("annotations_only_p3", &bmp, 8, 0.003);
    // PDF/A-2b : pages PDF pixellisées.
    let (bytes, r) = export_pdf(f.note.state(), &ctx, &ExportOptions { pdfa: Some(PdfA::A2b), rasterize_dpi: 100.0, ..Default::default() }).unwrap();
    assert_eq!(r.rasterized_pdf_pages, 3);
    let s = String::from_utf8_lossy(&bytes);
    assert!(s.contains("pdfaid:part"), "métadonnées PDF/A");
    let a = backend.open(bytes.into(), None).unwrap();
    assert!(a.text(0).unwrap().text().contains("Annotation Dowze Note"));
}

#[test]
fn export_images_png_and_jpeg() {
    let f = annotated_note();
    let backend = HayroBackend::new();
    let tl = layout();
    let ctx = ExportContext { assets: &*f.assets, backend: &backend, text: &tl, ink: InkConstants::default() };
    let mut r = PdfRasterizer::new(&ctx, ExportOptions::default());
    let pngs = export_images(f.note.state(), &mut r, Some(0..2), 72.0, ImageFormat::Png).unwrap();
    assert_eq!(pngs.len(), 2);
    let p = nb_pdf::Bitmap::from_png(&pngs[0]).unwrap();
    assert_eq!((p.width, p.height), (612, 792));
    let jpgs = export_images(f.note.state(), &mut r, Some(1..2), 36.0, ImageFormat::Jpeg(85)).unwrap();
    assert_eq!(&jpgs[0][..2], &[0xFF, 0xD8]);
}

#[test]
fn whiteboard_single_page() {
    let backend = HayroBackend::new();
    let c = InkConstants::default();
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    note.commit(Payload::SetMetadata(Box::new(MetadataPatch { layout: Some(LayoutMode::Whiteboard), ..Default::default() })));
    let page = note.append_page();
    add_stroke(&mut note, page, Brush::ballpoint(&c), synth::wave(vec2(-400.0, -200.0), 1800.0, 60.0, 0.0), &c);
    let tl = layout();
    let assets = MemoryAssets::new();
    let ctx = ExportContext { assets: &assets, backend: &backend, text: &tl, ink: c };
    let (bytes, r) = export_pdf(note.state(), &ctx, &ExportOptions::default()).unwrap();
    assert_eq!(r.pages, 1);
    let doc = backend.open(bytes.into(), None).unwrap();
    let (w, h) = doc.page_info(0).unwrap().rendered_size();
    // Trait de 1 800 pt de long + marges de 36 pt.
    assert!(w > 1800.0 && w < 1900.0 && h > 150.0 && h < 260.0, "{w} × {h}");
}

#[test]
fn form_values_written_back() {
    let backend = HayroBackend::new();
    let assets = Arc::new(MemoryAssets::new());
    let prepared = import::prepare(&backend, common::form_pdf().into(), "formulaire.pdf", None, &ImportOptions::default()).unwrap();
    assets.insert(prepared.bytes.clone());
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    import::note_from_pdf(&mut note, "formulaire.pdf", &prepared, &ImportOptions::default()).unwrap();
    let h = prepared.meta.hash;
    for (k, v) in [
        ("nom", PdfFieldValue::Text("Grace Hopper".into())),
        ("accord", PdfFieldValue::Bool(true)),
        ("choix", PdfFieldValue::Text("A".into())),
        ("pays", PdfFieldValue::Text("Suisse".into())),
    ] {
        note.commit(Payload::SetPdfField(Box::new(PdfFieldChange { asset: h, key: k.into(), value: Some(v) })));
    }
    // Rendu dans l'application : PDF rempli dérivé.
    let values = nb_pdf::forms::note_values(note.state(), &h);
    let filled = nb_pdf::forms::fill(&prepared.bytes, &values).unwrap();
    let fd = backend.open(filled.into(), None).unwrap();
    let fields = fd.form_fields().unwrap();
    let get = |n: &str| fields.iter().find(|f| f.name == n).unwrap().value.clone();
    assert_eq!(get("nom"), Some(PdfFieldValue::Text("Grace Hopper".into())));
    assert_eq!(get("accord"), Some(PdfFieldValue::Bool(true)));
    assert_eq!(get("choix"), Some(PdfFieldValue::Text("A".into())));
    assert_eq!(get("pays"), Some(PdfFieldValue::Text("Suisse".into())));
    common::check_golden("form_filled", &render(&*fd, 0, 1.0), 8, 0.003);
    // Export : valeurs aplaties dans la page incorporée.
    let tl = layout();
    let ctx = ExportContext { assets: &*assets, backend: &backend, text: &tl, ink: InkConstants::default() };
    let (bytes, r) = export_pdf(note.state(), &ctx, &ExportOptions::default()).unwrap();
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    let out = backend.open(bytes.into(), None).unwrap();
    let t = out.text(0).unwrap().text();
    assert!(t.contains("Grace Hopper") && t.contains("Suisse"), "{t:?}");
    let bmp = render(&*out, 0, 1.0);
    // Case cochée : carré plein (y = 792 − 648 + 3 … 13).
    let cb = common::mean_rgb(&bmp, 184, 148, 192, 156);
    assert!(cb[0] < 60.0, "case {cb:?}");
    common::check_golden("form_exported", &bmp, 8, 0.003);
}

#[test]
fn page_operations() {
    let mut f = annotated_note();
    let backend = HayroBackend::new();
    let ids: Vec<PageId> = f.note.state().pages().map(|p| p.id).collect();
    // Pivoter la page 3 : taille affichée échangée, source ramenée à une page.
    import::rotate_pages(&mut f.note, &[ids[2]], true);
    let bg = f.note.state().page_props[&ids[2]].background.value.clone();
    assert_eq!(bg.quarter_turns, 1);
    assert_eq!(nb_pdf::geom::displayed_size(&bg), Size::new(792.0, 612.0));
    assert_eq!(f.note.state().pdf_page_index(ids[2]), Some(2));
    // Copier le fond de la page 2 et le coller dans une nouvelle page en fin.
    let copied = import::copy_page_background(f.note.state(), ids[1]).unwrap();
    assert_eq!(copied.pdf.as_ref().unwrap().pages_consumed, 1);
    let new = import::paste_background_as_page(&mut f.note, Some(2), &copied);
    assert_eq!(f.note.state().pdf_page_index(new), Some(1));
    // Réordonner : la nouvelle page en tête.
    import::move_page(&mut f.note, 3, 0);
    assert_eq!(f.note.state().page_at(0), Some(new));
    // Supprimer la page d'origine 1.
    import::delete_pages(&mut f.note, &[ids[0]]);
    assert_eq!(f.note.state().page_count(), 3);
    // Export : 3 pages, la page pivotée en paysage.
    let tl = layout();
    let ctx = ExportContext { assets: &*f.assets, backend: &backend, text: &tl, ink: InkConstants::default() };
    let (bytes, _) = export_pdf(f.note.state(), &ctx, &ExportOptions::default()).unwrap();
    let out = backend.open(bytes.into(), None).unwrap();
    assert_eq!(out.page_count(), 3);
    assert_eq!(out.page_info(0).unwrap().rendered_size(), (565.0, 802.0));
    assert_eq!(out.page_info(2).unwrap().rendered_size(), (792.0, 612.0));
    common::check_golden("rotated_page", &render(&*out, 2, 0.5), 8, 0.003);
    // Annulation de la rotation : la page 3 affiche toujours la page PDF 3.
    f.note.undo(); // suppression
    f.note.undo(); // déplacement
    f.note.undo(); // collage
    f.note.undo(); // rotation
    assert_eq!(f.note.state().page_props[&ids[2]].background.value.quarter_turns, 0);
    assert_eq!(f.note.state().pdf_page_index(ids[2]), Some(2), "rang PDF après annulation");
}

#[test]
fn add_space_and_password_import() {
    let backend = HayroBackend::new();
    let opts = ImportOptions { add_space: AddSpace::Right, ..Default::default() };
    let p = import::prepare(&backend, common::sample_pdf().into(), "x.pdf", None, &opts).unwrap();
    assert_eq!(p.doc.page_info(0).unwrap().rendered_size(), (918.0, 792.0));
    // Page tournée : la bande est ajoutée à droite de la page affichée.
    let (w, h) = p.doc.page_info(1).unwrap().rendered_size();
    assert!((w - 847.5).abs() < 0.5 && (h - 802.0).abs() < 0.5, "{w} × {h}");
    let bmp = render(&*p.doc, 1, 0.5);
    common::check_golden("add_space_right_p2", &bmp, 8, 0.003);
    // PDF protégé : l'asset stocké est déchiffré.
    let enc = common::encrypt(&common::sample_pdf(), "secret");
    assert!(import::prepare(&backend, enc.clone().into(), "x.pdf", None, &ImportOptions::default()).is_err());
    let p = import::prepare(&backend, enc.into(), "x.pdf", Some("secret"), &ImportOptions::default()).unwrap();
    let again = backend.open(p.bytes.clone(), None).unwrap();
    assert_eq!(again.page_count(), 3);
}

#[test]
fn images_to_pages_and_outline() {
    let backend = HayroBackend::new();
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    let png = common::gradient_png(300, 200);
    let meta = nb_pdf::asset_meta(&png, "scan.png", "image/png");
    let pages = import::images_to_pages(&mut note, None, &vec![ImageAsset { meta, pixel_size: Size::new(300.0, 200.0) }; 2], &Default::default());
    assert_eq!(pages.len(), 2);
    assert_eq!(note.state().page_count(), 2);
    let blocks = note.state().entities_on_page(pages[0]);
    assert_eq!(blocks.len(), 1);
    // Plan rapporté aux pages de note.
    let prepared = import::prepare(&backend, common::sample_pdf().into(), "s.pdf", None, &ImportOptions::default()).unwrap();
    let created = import::insert_pdf(&mut note, Some(1), &prepared, &ImportOptions::default()).unwrap();
    let o = import::note_outline(note.state(), &prepared.meta.hash, &*prepared.doc, &prepared.outline);
    assert_eq!(o[0].page, Some(created[0]));
    assert_eq!(o[1].children[0].page, Some(created[2]));
    assert!(o[0].top.unwrap() > 0.0);
}

#[test]
fn paper_and_body_text() {
    let backend = HayroBackend::new();
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    for flair in [Flair::Lines, Flair::Grid, Flair::Dots] {
        let bg = PageBackground {
            paper: Some(Paper { flair: Some(flair), spacing: Some(24.0), background: Color::rgb(255, 252, 240), ..Default::default() }),
            ..Default::default()
        };
        let after = note.state().page_count().checked_sub(1);
        note.add_pages(after, 1, PageProps { background: bg, bookmarked: false });
    }
    let long = "Le corps de la note se répartit sur les pages. ".repeat(150);
    note.insert_text(nb_model::op::BODY_TEXT, 0, &long);
    let tl = layout();
    let assets = MemoryAssets::new();
    let ctx = ExportContext { assets: &assets, backend: &backend, text: &tl, ink: InkConstants::default() };
    let (bytes, _) = export_pdf(note.state(), &ctx, &ExportOptions::default()).unwrap();
    let doc = backend.open(bytes.into(), None).unwrap();
    assert_eq!(doc.page_count(), 3);
    assert!(doc.text(0).unwrap().text().contains("Le corps de la note"));
    assert!(doc.text(1).unwrap().text().contains("Le corps de la note"), "le texte continue page 2");
    for (i, name) in ["paper_lines", "paper_grid", "paper_dots"].iter().enumerate() {
        common::check_golden(name, &render(&*doc, i, 0.5), 8, 0.003);
    }
    // Sans papier : fond blanc, mais le texte reste.
    let (bytes, _) = export_pdf(note.state(), &ctx, &ExportOptions { include_paper: false, ..Default::default() }).unwrap();
    let plain = backend.open(bytes.into(), None).unwrap();
    let b = render(&*plain, 1, 0.5);
    assert_eq!(b.pixel(2, 300), [255, 255, 255, 255]);
}
