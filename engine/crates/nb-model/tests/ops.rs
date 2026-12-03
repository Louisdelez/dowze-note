//! Tests unitaires par type d'op (les 36 charges utiles).

mod common;

use std::collections::BTreeSet;

use common::*;
use nb_model::path::{self, PathElement, SampleAttrs, Segment};
use nb_model::op::PdfFieldChange;
use nb_model::prelude::*;
use nb_model::text::Alignment;

fn page_note() -> (Note, PageId) {
    let mut n = note(1);
    let p = n.append_page();
    (n, p)
}

fn stroke_bytes(n: usize, x0: f32) -> Vec<u8> {
    let els: Vec<PathElement> = (0..n)
        .map(|i| PathElement {
            segment: if i == 0 { Segment::MoveTo(Point::new(x0, 0.0)) } else { Segment::LineTo(Point::new(x0 + i as f32, i as f32)) },
            attrs: Some(SampleAttrs { width: 2.0, force: 0.5, altitude: 1.2, azimuth: 0.3 }),
        })
        .collect();
    path::encode(&els)
}

#[test]
fn set_metadata() {
    let mut n = note(1);
    n.commit(Payload::SetMetadata(MetadataPatch {
        title: Some("Cours de physique".into()),
        layout: Some(LayoutMode::Pageless),
        default_font_family: Some("Georgia".into()),
        default_font_size: Some(18.0),
        handwriting_language: Some(Some("fr-FR".into())),
        measurement_scale: Some(MeasurementScale { factor: 0.5, unit: MeasureUnit::Meters }),
        page_background: Some(PageBackground { paper: Some(Paper { flair: Some(Flair::Grid), spacing: Some(24.0), ..Default::default() }), ..Default::default() }),
        ..Default::default()
    }.into()));
    let m = &n.state().metadata;
    assert_eq!(m.title.value, "Cours de physique");
    assert_eq!(m.layout.value, LayoutMode::Pageless);
    assert_eq!(m.default_font_size.value, 18.0);
    assert_eq!(m.handwriting_language.value.as_deref(), Some("fr-FR"));
    assert_eq!(m.measurement_scale.value.unit, MeasureUnit::Meters);
    // La page suivante hérite du fond par défaut.
    let p = n.append_page();
    assert_eq!(n.state().page_props[&p].background.value.paper.as_ref().unwrap().flair, Some(Flair::Grid));
    check_replication(&n);
}

#[test]
fn asset_persisted_from_server() {
    let mut n = note(1);
    let hash = AssetHash([7; 8]);
    let op = Op {
        id: OpId::new(SiteId::SERVER, 5),
        seq: 1,
        client_time: 0,
        server_time: Some(10),
        audio_time: None,
        transient: None,
        payload: Payload::AssetPersisted { hash },
    };
    assert_eq!(n.receive(op), Delivery::Applied(0));
    assert!(n.state().persisted_assets.contains(&hash));
    check_replication(&n);
}

#[test]
fn pages_create_modify_move_bookmark() {
    let mut n = note(1);
    let first = n.add_pages(None, 3, PageProps::default());
    let ids: Vec<PageId> = n.state().pages().map(|p| p.id).collect();
    assert_eq!(ids, vec![first, first.op.item(1), first.op.item(2)]);
    // Fond PDF + signet.
    let pdf = PageBackground {
        paper: None,
        pdf: Some(PdfPageSource { meta: AssetMeta { hash: AssetHash([1; 8]), ..Default::default() }, total_pages: 10, page_offset: 3, pages_consumed: 1, ..Default::default() }),
        quarter_turns: 1,
        size: Size::A4,
        margins: Margins::uniform(0.0),
    };
    assert!(pdf.is_valid());
    n.commit(Payload::ModifyPages { pages: vec![ids[1]], patch: PagePatch { background: Some(pdf), bookmarked: Some(true) }.into(), move_to: None });
    assert!(n.state().page_props[&ids[1]].bookmarked.value);
    // Trieur de pages : la page 0 passe en dernier, puis la dernière revient en tête.
    n.move_page(0, 2);
    let order: Vec<PageId> = n.state().pages().map(|p| p.id).collect();
    assert_eq!(order, vec![ids[1], ids[2], ids[0]]);
    n.move_page(2, 0);
    let order: Vec<PageId> = n.state().pages().map(|p| p.id).collect();
    assert_eq!(order, ids);
    // Insertion au milieu.
    let mid = n.add_pages(Some(0), 1, PageProps::default());
    assert_eq!(n.state().page_at(1), Some(mid));
    check_replication(&n);
}

#[test]
fn recording_with_segmentation() {
    let mut n = note(1);
    let r = n.commit(Payload::CreateRecording(RecordingProps {
        asset: AssetMeta { hash: AssetHash([3; 8]), mime_type: "audio/ogg".into(), ..Default::default() },
        start_time: 1_000,
        end_time: 61_000,
        name: "Cours 1".into(),
        segments: vec![RecordingSegment { start_ms: 0, end_ms: 30_000 }],
        z: None,
    }.into()));
    n.commit(Payload::ModifyRecording {
        recording: r,
        patch: RecordingPatch {
            name: Some("Cours 1 (revu)".into()),
            segments: Some(vec![RecordingSegment { start_ms: 0, end_ms: 30_000 }, RecordingSegment { start_ms: 35_000, end_ms: 60_000 }]),
            ..Default::default()
        }.into(),
    });
    let EntityBody::Recording(rec) = &n.state().entity(r).unwrap().body else { panic!() };
    assert_eq!(rec.name.value, "Cours 1 (revu)");
    assert_eq!(rec.segments.value.len(), 2);
    check_replication(&n);
}

#[test]
fn text_insert_remove_revive_move() {
    let (mut n, p) = page_note();
    let b = n.create_text_block(p, Point::new(10.0, 10.0));
    n.insert_text(b, 0, "Hello world");
    n.insert_text(b, 5, ",");
    assert_eq!(text(&n, b), "Hello, world");
    // Au-delà de la fin : borné avant le terminateur.
    n.insert_text(b, 999, "!");
    assert_eq!(text(&n, b), "Hello, world!");
    let rm = n.delete_text(b, 5..6).unwrap();
    assert_eq!(text(&n, b), "Hello world!");
    let Some(Op { payload: Payload::RemoveText { chars, .. }, .. }) = n.log().get(rm).cloned() else { panic!() };
    n.commit(Payload::ReviveText { field: b, chars });
    assert_eq!(text(&n, b), "Hello, world!");
    // Déplace « world » au début.
    let t = n.state().text(b).unwrap();
    let chars = t.char_range(7, 12);
    n.commit(Payload::MoveText { field: b, chars, to: MoveTarget::After(None) });
    assert_eq!(text(&n, b), "worldHello, !");
    n.delete_text(b, 0..999);
    assert_eq!(text(&n, b), "");
    assert_eq!(n.state().text(b).unwrap().len(), 0);
    assert_eq!(n.state().text(b).unwrap().paragraphs().len(), 1);
    // Corps de la note (champ `TextField` absent dans `.ntb`).
    n.insert_text(nb_model::op::BODY_TEXT, 0, "corps");
    assert_eq!(text(&n, nb_model::op::BODY_TEXT), "corps");
    check_replication(&n);
}

#[test]
fn char_styles_clear_and_runs() {
    let (mut n, p) = page_note();
    let b = n.create_text_block(p, Point::default());
    n.insert_text(b, 0, "gras italique lien");
    n.set_char_style(b, 0..4, CharStylePatch { bold: Some(true), ..Default::default() });
    n.set_char_style(b, 5..13, CharStylePatch { italic: Some(true), color: Some(Some(Color::rgb(255, 0, 0))), ..Default::default() });
    n.set_char_style(b, 14..18, CharStylePatch { link: Some(Some("https://example.org".into())), underline: Some(true), ..Default::default() });
    let runs = n.state().text(b).unwrap().runs();
    let summary: Vec<(String, bool, bool, bool)> =
        runs.iter().map(|r| (r.text.clone(), r.style.bold, r.style.italic, r.style.link.is_some())).collect();
    assert_eq!(
        summary,
        vec![
            ("gras".into(), true, false, false),
            (" ".into(), false, false, false),
            ("italique".into(), false, true, false),
            (" ".into(), false, false, false),
            ("lien".into(), false, false, true),
        ]
    );
    // Taper après « gras » prolonge le gras ; après « lien », pas le lien.
    n.insert_text(b, 4, "!");
    n.insert_text(b, 19, "?");
    let runs = n.state().text(b).unwrap().runs();
    assert_eq!(runs[0].text, "gras!");
    assert!(runs.last().unwrap().text.ends_with('?') && runs.last().unwrap().style.link.is_none());
    // Effacement.
    n.clear_char_style(b, 0..20);
    assert!(n.state().text(b).unwrap().runs().iter().all(|r| !r.style.bold && !r.style.italic && r.style.link.is_none()));
    // Taille, police, exposant, code, barré, surlignage.
    n.set_char_style(
        b,
        0..2,
        CharStylePatch {
            font_size: Some(Some(30.0)),
            font_family: Some(Some("Courier New".into())),
            superscript: Some(true),
            strikethrough: Some(true),
            highlight: Some(Some(Color::HIGHLIGHTER)),
            code: Some(true),
            subscript: Some(false),
            ..Default::default()
        },
    );
    let r0 = &n.state().text(b).unwrap().runs()[0];
    assert_eq!(r0.text, "gr");
    assert!(r0.style.code && r0.style.superscript && r0.style.strikethrough);
    assert_eq!(r0.style.font_size, Some(30.0));
    check_replication(&n);
}

#[test]
fn paragraph_styles_lists_and_checkbox() {
    let (mut n, p) = page_note();
    let b = n.create_text_block(p, Point::default());
    n.insert_text(b, 0, "Titre\nTâche 1\nTâche 2\nfin");
    n.set_paragraph_style(b, 7..15, ParagraphStylePatch { list: Some(ListKind::CheckBox), indent: Some(1), ..Default::default() });
    n.set_paragraph_style(b, 0..1, ParagraphStylePatch { alignment: Some(Alignment::Center), ..Default::default() });
    n.set_paragraph_style(b, 22..23, ParagraphStylePatch { list: Some(ListKind::CodeBlock), code_language: Some(Some("rust".into())), direction: Some(nb_model::text::WritingDirection::RightToLeft), line_spacing: Some(1.5), ..Default::default() });
    n.set_checkbox(b, 8, true);
    let paras = n.state().text(b).unwrap().paragraphs();
    let s: Vec<(String, ListKind, bool, u8)> = paras.iter().map(|p| (p.text(), p.style.list, p.style.checked, p.style.indent)).collect();
    assert_eq!(
        s,
        vec![
            ("Titre".into(), ListKind::None, false, 0),
            ("Tâche 1".into(), ListKind::CheckBox, true, 1),
            ("Tâche 2".into(), ListKind::CheckBox, false, 1),
            ("fin".into(), ListKind::CodeBlock, false, 0),
        ]
    );
    assert_eq!(paras[0].style.alignment, Alignment::Center);
    assert_eq!(paras[3].style.code_language.as_deref(), Some("rust"));
    // Effacement des styles de paragraphe.
    n.commit(Payload::ClearStyle { field: b, start: Boundary::Start, end: Boundary::End, paragraph: true });
    assert!(n.state().text(b).unwrap().paragraphs().iter().all(|p| p.style == ParagraphStyle::default()));
    check_replication(&n);
}

#[test]
fn ink_create_stream_modify() {
    let (mut n, p) = page_note();
    n.set_audio_time(Some(12_000));
    let ink = n.create_ink(p, Point::new(100.0, 100.0), InkProps { tool: Tool::Pencil, style: StrokeStyle::VariableWidth, width: 1.5, color: Color::rgb(10, 20, 30), style_map: vec![StrokeParams { pencil_seed: 77, ..Default::default() }], ..Default::default() });
    n.set_audio_time(None);
    // Diffusion en direct : trois lots + éléments estimés.
    n.append_ink_path(ink, stroke_bytes(5, 0.0), stroke_bytes(1, 99.0));
    n.append_ink_path(ink, stroke_bytes(5, 10.0), stroke_bytes(2, 99.0));
    n.append_ink_path(ink, stroke_bytes(5, 20.0), Vec::new());
    let i = n.state().ink(ink).unwrap();
    // Les moveto de tête des lots 2 et 3 sont ignorés (ils prolongent le même sous-chemin).
    assert_eq!(i.path_elements().unwrap().len(), 13);
    assert_eq!(path::count(&i.full_path().unwrap()).unwrap(), 13);
    assert_eq!(i.estimated_path(), Some(&[][..]));
    assert_eq!(n.state().entity(ink).unwrap().audio_time, 12_000);
    // Gomme partielle : réécriture du chemin (les lots antérieurs sont absorbés).
    n.commit(Payload::ModifyInks { inks: vec![ink], placement: Default::default(), patch: InkPatch { path: Some(stroke_bytes(3, 0.0)), color: Some(Color::rgb(200, 0, 0)), style: Some(StrokeStyle::Dash), ..Default::default() }.into() });
    let i = n.state().ink(ink).unwrap();
    assert_eq!(path::count(&i.full_path().unwrap()).unwrap(), 3);
    assert_eq!(i.state.color.value, Color::rgb(200, 0, 0));
    assert_eq!(i.state.style.value, StrokeStyle::Dash);
    // Relecture : à t = 11 s le trait n'existe pas encore.
    assert!(n.state().entities_on_page_at_audio_time(p, 11_000).is_empty());
    assert_eq!(n.state().entities_on_page_at_audio_time(p, 12_000).len(), 1);
    check_replication(&n);
}

#[test]
fn shapes_line_polygon_ellipse() {
    let (mut n, p) = page_note();
    let pl = PlacementProps { page: p, ..Default::default() };
    let line = n.commit(Payload::CreateShape { placement: pl.clone(), props: ShapeProps { geometry: ShapeGeometry::Line { start: Point::new(0.0, 0.0), control1: None, control2: None, end: Point::new(100.0, 0.0), arrow_head: true }, ..Default::default() }.into() });
    let poly = n.commit(Payload::CreateShape { placement: pl.clone(), props: ShapeProps { geometry: ShapeGeometry::Polygon { points: (0..6).map(|i| Point::new(i as f32, (i * i) as f32)).collect() }, fill_color: Some(Color::rgb(0, 0, 255)), ..Default::default() }.into() });
    let ell = n.commit(Payload::CreateShape { placement: pl, props: ShapeProps::default().into() });
    let EntityBody::Shape(s) = &n.state().entity(line).unwrap().body else { panic!() };
    assert_eq!(s.border_width.value, 4.0);
    assert_eq!(s.style.value, StrokeStyle::FixedWidth);
    n.commit(Payload::ModifyShapes { shapes: vec![poly, ell], placement: PlacementPatch { rotation: Some(0.5), ..Default::default() }.into(), patch: ShapePatch { border_width: Some(2.0), measurement_unit: Some(Some(MeasureUnit::Inches)), ..Default::default() }.into() });
    for id in [poly, ell] {
        let e = n.state().entity(id).unwrap();
        let EntityBody::Shape(s) = &e.body else { panic!() };
        assert_eq!(s.border_width.value, 2.0);
        assert_eq!(e.placement.as_ref().unwrap().rotation.value, 0.5);
    }
    // Le trait n'est pas affecté par un ModifyShapes qui le viserait.
    let ink = n.create_ink(p, Point::default(), InkProps::default());
    n.commit(Payload::ModifyShapes { shapes: vec![ink], placement: Default::default(), patch: ShapePatch { border_width: Some(9.0), ..Default::default() }.into() });
    assert!(matches!(n.state().entity(ink).unwrap().body, EntityBody::Ink(_)));
    check_replication(&n);
}

#[test]
fn groups() {
    let (mut n, p) = page_note();
    let a = n.create_ink(p, Point::default(), InkProps::default());
    let b = n.create_ink(p, Point::default(), InkProps::default());
    let c = n.create_ink(p, Point::default(), InkProps::default());
    let g = n.commit(Payload::CreateGroup(GroupProps { members: vec![a, b] }));
    n.commit(Payload::ModifyGroup { group: g, patch: GroupPatch { members: Some(vec![a, b, c]) } });
    let EntityBody::Group(gs) = &n.state().entity(g).unwrap().body else { panic!() };
    assert_eq!(gs.members.value, vec![a, b, c]);
    check_replication(&n);
}

#[test]
fn blocks_image_math_table() {
    let (mut n, p) = page_note();
    let img = n.create_block(p, Point::new(50.0, 50.0), BlockProps { kind: BlockKind::Image, image: Some(ImageAsset { meta: AssetMeta { hash: AssetHash([9; 8]), mime_type: "image/png".into(), file_size: 1234, ..Default::default() }, pixel_size: Size::new(800.0, 600.0) }), ..Default::default() }, None);
    n.commit(Payload::ModifyBlocks { blocks: vec![img], placement: PlacementPatch { scale: Some(Scale { x: 0.5, y: 0.5 }), ..Default::default() }.into(), patch: BlockPatch { crop: Some(Some(Rect { origin: Point::new(10.0, 10.0), size: Size::new(100.0, 100.0) })), flip_horizontal: Some(true), caption: Some(true), corner: Some(Corner::Round), ..Default::default() }.into() });
    // Légende : champ de texte du bloc image.
    n.insert_text(img, 0, "Figure 1");
    let b = n.state().block(img).unwrap();
    assert!(b.state.flip_horizontal.value && b.state.caption.value);
    assert_eq!(text(&n, img), "Figure 1");
    let math = n.create_block(p, Point::default(), BlockProps { kind: BlockKind::Math, math_latex: Some("e^{i\\pi}+1=0".into()), ..Default::default() }, None);
    n.commit(Payload::ModifyBlocks { blocks: vec![math], placement: Default::default(), patch: BlockPatch { math_latex: Some(Some("\\int_0^1 x\\,dx".into())), math_color: Some(Some(Color::rgb(0, 128, 0))), ..Default::default() }.into() });
    assert_eq!(n.state().block(math).unwrap().state.math_latex.value.as_deref(), Some("\\int_0^1 x\\,dx"));
    check_replication(&n);
}

#[test]
fn tables_axes_cells_sizes() {
    let (mut n, p) = page_note();
    let t = n.create_block(p, Point::default(), BlockProps { kind: BlockKind::Table, ..Default::default() }, Some(TableInit { rows: 2, columns: 3, column_width: 100.0, row_height: 30.0, header_row: true, column_widths: vec![150.0], row_heights: vec![] }));
    let tbl = |n: &Note| n.state().block(t).unwrap().table.clone().unwrap();
    assert_eq!(tbl(&n).rows.len(), 2);
    assert_eq!(tbl(&n).columns.len(), 3);
    assert_eq!(tbl(&n).size_of(Axis::Columns, t.item(0)), Some(150.0));
    assert_eq!(tbl(&n).size_of(Axis::Columns, t.item(1)), Some(100.0));
    // Insère une colonne après la première.
    let ins = n.commit(Payload::InsertTableAxis { table: t, axis: Axis::Columns, after: Some(t.item(0)), count: 1, sizes: vec![80.0] });
    let cols: Vec<AxisId> = tbl(&n).columns.ids().collect();
    assert_eq!(cols, vec![t.item(0), ins.item(0), t.item(1), t.item(2)]);
    // Cellule + texte.
    let cell = n.commit(Payload::CreateTableCell(TableCell { table: t, row: t.item(1), column: ins.item(0) }));
    n.insert_text(cell, 0, "42");
    assert_eq!(tbl(&n).cell(t.item(1), ins.item(0)), Some(cell));
    assert_eq!(text(&n, cell), "42");
    // Tailles et en-tête.
    n.commit(Payload::ModifyTable { table: t, column_widths: vec![(ins.item(0), 60.0)], row_heights: vec![(t.item(0), 44.0)], header_row: Some(false) });
    assert_eq!(tbl(&n).size_of(Axis::Columns, ins.item(0)), Some(60.0));
    assert_eq!(tbl(&n).size_of(Axis::Rows, t.item(0)), Some(44.0));
    assert!(!tbl(&n).header_row.value);
    // Suppression d'une ligne.
    n.set_deleted(vec![DeleteTarget::TableAxis { table: t, axis: Axis::Rows, id: t.item(0) }], true);
    assert_eq!(tbl(&n).rows.len(), 1);
    check_replication(&n);
}

#[test]
fn placements_batch_and_z_order() {
    let (mut n, p) = page_note();
    let p2 = n.append_page();
    let a = n.create_ink(p, Point::new(0.0, 0.0), InkProps::default());
    let b = n.create_ink(p, Point::new(0.0, 0.0), InkProps::default());
    let order = |n: &Note, page| n.state().entities_on_page(page).iter().map(|e| e.id).collect::<Vec<_>>();
    assert_eq!(order(&n, p), vec![a, b]);
    n.bring_to_front(&[a]);
    assert_eq!(order(&n, p), vec![b, a]);
    n.translate(&[a, b], 5.0, 7.0);
    assert_eq!(n.state().entity(b).unwrap().placement.as_ref().unwrap().origin.value, Point::new(5.0, 7.0));
    // Changement de page par lot.
    n.commit(Payload::ModifyPlacements(vec![PlacementChange { target: b, patch: PlacementPatch { page: Some(p2), locked: Some(true), ..Default::default() } }]));
    assert_eq!(order(&n, p), vec![a]);
    assert_eq!(order(&n, p2), vec![b]);
    check_replication(&n);
}

#[test]
fn delete_and_revive() {
    let (mut n, p) = page_note();
    let a = n.create_ink(p, Point::default(), InkProps::default());
    n.set_deleted(vec![DeleteTarget::Entity(a), DeleteTarget::Page(p)], true);
    assert!(n.state().live_entity(a).is_none());
    assert_eq!(n.state().page_count(), 0);
    n.set_deleted(vec![DeleteTarget::Entity(a), DeleteTarget::Page(p)], false);
    assert!(n.state().live_entity(a).is_some());
    assert_eq!(n.state().page_count(), 1);
    check_replication(&n);
}

#[test]
fn transient_and_presence_are_not_persisted() {
    let (mut a, p) = page_note();
    let mut b = note(2);
    pull(&mut b, &a);
    let ink = a.create_ink(p, Point::default(), InkProps::default());
    pull(&mut b, &a);
    let inter = OpId::new(SiteId(1), 10_000);
    let t = Some(Transient { interaction: inter, timeout_ms: Some(5_000) });
    let drag = a.make_transient(Payload::ModifyPlacements(vec![PlacementChange { target: ink, patch: PlacementPatch { origin: Some(Point::new(9.0, 9.0)), ..Default::default() } }]), t);
    let presence = a.make_transient(Payload::Presence(PresenceInfo { page: Some(p), cursor: Some(Point::new(1.0, 2.0)), tool: PeerTool::Pen, ..Default::default() }.into()), None);
    assert_eq!(b.receive(drag), Delivery::Transient);
    assert_eq!(b.receive(presence), Delivery::Transient);
    assert_eq!(b.presence().transient_ops().count(), 1);
    assert_eq!(b.presence().peers().count(), 1);
    // L'état persistant n'a pas bougé.
    assert_eq!(b.state().entity(ink).unwrap().placement.as_ref().unwrap().origin.value, Point::default());
    let end = a.make_transient(Payload::EndTransient { interaction: inter, replaced_by: None }, None);
    b.receive(end);
    assert_eq!(b.presence().transient_ops().count(), 0);
    assert_eq!(b.log().len(), a.log().len());
}

#[test]
fn pdf_form_fields() {
    let mut n = note(1);
    let asset = AssetHash([5; 8]);
    n.commit(Payload::SetPdfField(PdfFieldChange { asset, key: "nom".into(), value: Some(PdfFieldValue::Text("Ada".into())) }.into()));
    n.commit(Payload::SetPdfField(PdfFieldChange { asset, key: "accord".into(), value: Some(PdfFieldValue::Bool(true)) }.into()));
    n.commit(Payload::SetPdfField(PdfFieldChange { asset, key: "nom".into(), value: Some(PdfFieldValue::Text("Ada L.".into())) }.into()));
    assert_eq!(n.state().pdf_field(&asset, "nom"), Some(&PdfFieldValue::Text("Ada L.".into())));
    assert_eq!(n.state().pdf_field(&asset, "accord"), Some(&PdfFieldValue::Bool(true)));
    check_replication(&n);
}

#[test]
fn comments_anchors_and_resolution() {
    let (mut n, p) = page_note();
    let b = n.create_text_block(p, Point::default());
    n.insert_text(b, 0, "texte commenté");
    let t = n.state().text(b).unwrap();
    let (s, e) = (t.chars.nth(0).unwrap(), t.chars.nth(4).unwrap());
    let c1 = n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Text { field: b, anchor: s, focus: e }, text: "Pourquoi ?".into(), resolved: false }.into()));
    let c2 = n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Reply(c1), text: "Parce que.".into(), resolved: false }.into()));
    let c3 = n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Canvas { page: p, origin: Point::new(5.0, 5.0) }, text: "Ici".into(), resolved: false }.into()));
    let _c4 = n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Entities(vec![b]), text: "Bloc".into(), resolved: false }.into()));
    n.commit(Payload::ModifyComment { comment: c1, patch: CommentPatch { resolved: Some(true), ..Default::default() }.into() });
    n.commit(Payload::ModifyComment { comment: c3, patch: CommentPatch { text: Some("Ici !".into()), ..Default::default() }.into() });
    let EntityBody::Comment(cs) = &n.state().entity(c1).unwrap().body else { panic!() };
    assert!(cs.resolved.value);
    let EntityBody::Comment(r) = &n.state().entity(c2).unwrap().body else { panic!() };
    assert_eq!(r.anchor.value, CommentAnchor::Reply(c1));
    check_replication(&n);
}

#[test]
fn connectors() {
    let (mut n, p) = page_note();
    let a = n.create_text_block(p, Point::new(0.0, 0.0));
    let b = n.create_text_block(p, Point::new(300.0, 0.0));
    let c = n.commit(Payload::CreateConnector {
        placement: PlacementProps { page: p, ..Default::default() },
        props: ConnectorProps { start: Endpoint::Attached { entity: a, side: Side::Right }, end: Endpoint::Fractional { entity: b, at: Point::new(0.0, 0.5) }, ..Default::default() }.into(),
    });
    let EntityBody::Connector(cs) = &n.state().entity(c).unwrap().body else { panic!() };
    assert_eq!(cs.end_cap.value, Cap::FilledTriangle);
    assert_eq!(cs.path_style.value, ConnectorPath::Orthogonal);
    n.commit(Payload::ModifyConnectors { connectors: vec![c], placement: Default::default(), patch: ConnectorPatch { path_style: Some(ConnectorPath::Curved), bends: Some(vec![Bend { pin: BendPin::X, offset: 12.0 }]), end: Some(Endpoint::Free { page: p, at: Point::new(1.0, 1.0) }), label_position: Some(Some(0.5)), ..Default::default() }.into() });
    n.insert_text(c, 0, "étiquette");
    let EntityBody::Connector(cs) = &n.state().entity(c).unwrap().body else { panic!() };
    assert_eq!(cs.path_style.value, ConnectorPath::Curved);
    assert_eq!(text(&n, c), "étiquette");
    check_replication(&n);
}

/// Toutes les charges utiles sont couvertes, correspondent aux 36 types `.ntb` et passent
/// l'aller-retour binaire.
#[test]
fn all_payload_kinds_cover_the_36_ntb_kinds() {
    let mut kinds = BTreeSet::new();
    let mut ntb_kinds = BTreeSet::new();
    let (mut n, p) = page_note();
    let ink = n.create_ink(p, Point::default(), InkProps::default());
    n.append_ink_path(ink, stroke_bytes(2, 0.0), vec![]);
    n.commit(Payload::ModifyInks { inks: vec![ink], placement: Default::default(), patch: InkPatch { width: Some(3.0), ..Default::default() }.into() });
    let b = n.create_text_block(p, Point::default());
    n.insert_text(b, 0, "abc\ndef");
    n.insert_text(b, 0, "x");
    n.delete_text(b, 0..1);
    n.delete_text(b, 0..2);
    let first = n.state().text(b).unwrap().chars.nth(0).unwrap();
    n.commit(Payload::ReviveText { field: b, chars: vec![] });
    n.commit(Payload::MoveText { field: b, chars: vec![first], to: MoveTarget::After(None) });
    n.set_char_style(b, 0..2, CharStylePatch { bold: Some(true), ..Default::default() });
    n.set_paragraph_style(b, 0..1, ParagraphStylePatch { indent: Some(2), ..Default::default() });
    n.clear_char_style(b, 0..2);
    n.set_checkbox(b, 0, true);
    let shape = n.commit(Payload::CreateShape { placement: PlacementProps { page: p, ..Default::default() }, props: ShapeProps::default().into() });
    n.commit(Payload::ModifyShapes { shapes: vec![shape], placement: Default::default(), patch: ShapePatch::default().into() });
    let g = n.commit(Payload::CreateGroup(GroupProps { members: vec![ink, shape] }));
    n.commit(Payload::ModifyGroup { group: g, patch: GroupPatch::default() });
    n.commit(Payload::ModifyBlocks { blocks: vec![b], placement: Default::default(), patch: BlockPatch { caption: Some(true), ..Default::default() }.into() });
    n.translate(&[ink], 1.0, 1.0);
    n.set_deleted(vec![DeleteTarget::Entity(shape)], true);
    n.commit(Payload::SetMetadata(MetadataPatch { title: Some("t".into()), ..Default::default() }.into()));
    n.commit(Payload::ModifyPages { pages: vec![p], patch: PagePatch { bookmarked: Some(true), ..Default::default() }.into(), move_to: None });
    n.append_page();
    n.move_page(0, 1);
    let r = n.commit(Payload::CreateRecording(RecordingProps::default().into()));
    n.commit(Payload::ModifyRecording { recording: r, patch: RecordingPatch::default().into() });
    n.commit(Payload::SetPdfField(PdfFieldChange { asset: AssetHash::default(), key: "k".into(), value: None }.into()));
    let c = n.commit(Payload::CreateComment(CommentProps::default().into()));
    n.commit(Payload::ModifyComment { comment: c, patch: CommentPatch::default().into() });
    let k = n.commit(Payload::CreateConnector { placement: PlacementProps { page: p, ..Default::default() }, props: ConnectorProps::default().into() });
    n.commit(Payload::ModifyConnectors { connectors: vec![k], placement: Default::default(), patch: ConnectorPatch::default().into() });
    let t = n.create_block(p, Point::default(), BlockProps { kind: BlockKind::Table, ..Default::default() }, None);
    n.commit(Payload::ModifyTable { table: t, column_widths: vec![], row_heights: vec![], header_row: Some(true) });
    n.commit(Payload::CreateTableCell(TableCell { table: t, row: t.item(0), column: t.item(0) }));
    n.commit(Payload::InsertTableAxis { table: t, axis: Axis::Rows, after: None, count: 2, sizes: vec![] });
    let server = Op { id: OpId::new(SiteId::SERVER, 1), seq: 1, client_time: 0, server_time: None, audio_time: None, transient: None, payload: Payload::AssetPersisted { hash: AssetHash::default() } };
    n.receive(server);
    for op in n.log().iter() {
        kinds.insert(op.payload.kind());
        ntb_kinds.extend(op.payload.ntb_kind());
    }
    let transients = [
        n.make_transient(Payload::Presence(PresenceInfo::default().into()), None),
        n.make_transient(Payload::EndTransient { interaction: OpId::ZERO, replaced_by: None }, None),
    ];
    for op in &transients {
        let bytes = nb_model::codec::encode_op(op);
        assert_eq!(&nb_model::codec::decode_op(&bytes).unwrap(), op);
        kinds.insert(op.payload.kind());
        ntb_kinds.extend(op.payload.ntb_kind());
    }
    // 35 types Dowze Note (dont l'extension MoveText) couvrent les 36 types `.ntb`.
    assert_eq!(kinds.len(), 35, "{kinds:?}");
    assert_eq!(ntb_kinds, (1..=36).collect::<BTreeSet<u8>>());
    check_replication(&n);
}

#[test]
fn concurrent_table_cells_share_text_by_coordinates() {
    let (mut a, p) = page_note();
    let t = a.create_block(p, Point::default(), BlockProps { kind: BlockKind::Table, ..Default::default() }, Some(TableInit { rows: 1, columns: 1, ..Default::default() }));
    let mut b = note(2);
    pull(&mut b, &a);
    let ca = a.commit(Payload::CreateTableCell(TableCell { table: t, row: t.item(0), column: t.item(0) }));
    let cb = b.commit(Payload::CreateTableCell(TableCell { table: t, row: t.item(0), column: t.item(0) }));
    a.insert_text(ca, 0, "A");
    b.insert_text(cb, 0, "B");
    pull(&mut a, &b);
    pull(&mut b, &a);
    assert_eq!(a.state(), b.state());
    // Les deux entités sont des alias de la même cellule : un seul texte, visible par l'une et l'autre.
    assert_eq!(text(&a, ca), text(&a, cb));
    assert_eq!(text(&a, ca).len(), 2);
    let tbl = a.state().block(t).unwrap().table.clone().unwrap();
    assert_eq!(tbl.cell(t.item(0), t.item(0)), Some(ca.min(cb)));
}

#[test]
fn modify_pages_with_move_and_background_is_one_op_and_undoable() {
    let mut n = note(1);
    n.add_pages(None, 3, PageProps::default());
    n.undo_manager().clear();
    let ids: Vec<PageId> = n.state().pages().map(|p| p.id).collect();
    let last = n.state().pages.nth_slot(2);
    n.commit(Payload::ModifyPages { pages: vec![ids[0]], patch: PagePatch { bookmarked: Some(true), ..Default::default() }.into(), move_to: Some(MoveTarget::After(last)) });
    assert_eq!(n.state().pages().map(|p| p.id).collect::<Vec<_>>(), vec![ids[1], ids[2], ids[0]]);
    assert!(n.state().page_props[&ids[0]].bookmarked.value);
    n.undo();
    assert_eq!(n.state().pages().map(|p| p.id).collect::<Vec<_>>(), ids);
    assert!(!n.state().page_props[&ids[0]].bookmarked.value);
    check_replication(&n);
}
