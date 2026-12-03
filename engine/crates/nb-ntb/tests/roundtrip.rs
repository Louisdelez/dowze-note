//! Aller-retour `.ntb` : notes Dowze Note couvrant chaque type d'op → écriture → lecture → état
//! matérialisé identique ; seconde écriture identique octet pour octet. Toutes les données de
//! test sont fabriquées ici (aucun gabarit ni fichier tiers).

use std::collections::BTreeMap;

use nb_model::op::{PdfFieldChange, BODY_TEXT};
use nb_model::path::{self, PathElement, SampleAttrs, Segment};
use nb_model::prelude::*;
use nb_model::text::{Alignment, WritingDirection};
use nb_ntb::archive::{self, sha512, NtbError, NtbFile};
use nb_ntb::codec::{self, BundleHeader};
use nb_ntb::fb;
use proptest::prelude::*;

fn note(site: u16) -> Note {
    let mut n = Note::new(NoteHeader::default(), SiteId(site));
    n.set_time(1_700_000_000_000);
    n
}

fn header() -> BundleHeader {
    BundleHeader {
        note_id: Uuid::from_random_bytes([7; 16]),
        legacy_note_id: None,
        editor_site: 0,
        editor_user_id: Some("00000000-0000-4000-8000-000000000001".into()),
        created_at: 1_700_000_000_000,
        creator_user_id: Some("00000000-0000-4000-8000-000000000001".into()),
        schema_version: codec::SCHEMA_VERSION,
    }
}

fn stroke(n: usize) -> Vec<u8> {
    let els: Vec<PathElement> = (0..n)
        .map(|i| PathElement {
            segment: if i == 0 { Segment::MoveTo(Point::new(0.0, 0.0)) } else { Segment::LineTo(Point::new(i as f32 * 2.0, i as f32)) },
            attrs: Some(SampleAttrs { width: 1.0 + i as f32 / 10.0, force: 0.5, altitude: 1.0, azimuth: 2.0 }),
        })
        .collect();
    path::encode(&els)
}

/// Écrit, relit, rejoue dans une réplique fraîche ; vérifie la stabilité de la réécriture.
fn roundtrip(n: &Note, assets: &BTreeMap<AssetHash, Vec<u8>>) -> (Note, Vec<u8>) {
    let mut file = NtbFile::new(header(), n.log().iter().cloned().collect());
    file.assets = assets.clone();
    file.thumbnail = Some(b"\x89PNG fake thumbnail".to_vec());
    let bytes = archive::write(&file).unwrap();
    let back = archive::read(&bytes).unwrap();
    assert_eq!(back.header, file.header);
    assert_eq!(back.assets, file.assets);
    assert_eq!(back.thumbnail, file.thumbnail);
    let mut copy = note(42);
    copy.receive_all(back.ops.clone());
    assert_eq!(copy.pending_len(), 0);
    let again = archive::write(&back).unwrap();
    assert_eq!(again, bytes, "seconde écriture différente");
    (copy, bytes)
}

fn ntb_kinds(bytes: &[u8]) -> std::collections::BTreeSet<u8> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut bundle = Vec::new();
    std::io::Read::read_to_end(&mut z.by_name("noteBundle").unwrap(), &mut bundle).unwrap();
    let root = fb::root(&bundle).unwrap();
    root.tables(6).unwrap().unwrap().iter().map(|o| o.get::<u8>(4).unwrap().unwrap()).collect()
}

/// Note qui utilise tous les types d'op durables exprimables en `.ntb`.
fn full_note() -> (Note, BTreeMap<AssetHash, Vec<u8>>) {
    let mut assets = BTreeMap::new();
    let pdf_bytes = b"%PDF-1.7 synthetic".to_vec();
    let pdf_hash = sha512(&pdf_bytes);
    assets.insert(pdf_hash, pdf_bytes.clone());
    let img_bytes = b"\x89PNG synthetic image".to_vec();
    let img_hash = sha512(&img_bytes);
    assets.insert(img_hash, img_bytes);
    let audio_bytes = b"OggS synthetic audio".to_vec();
    let audio_hash = sha512(&audio_bytes);
    assets.insert(audio_hash, audio_bytes);

    let mut n = note(0);
    // 1 SetMetadata.
    n.commit(Payload::SetMetadata(
        MetadataPatch {
            title: Some("Note de test".into()),
            layout: Some(LayoutMode::Pageless),
            default_font_family: Some("Georgia".into()),
            default_font_size: Some(16.0),
            handwriting_language: Some(Some("fr-FR".into())),
            align_text_to_lines: Some(true),
            block_wrap: Some(false),
            measurement_scale: Some(MeasurementScale { factor: 0.5, unit: MeasureUnit::Inches }),
            measurements_shown: Some(true),
            page_background: Some(PageBackground { paper: Some(Paper { flair: Some(Flair::Dots), spacing: Some(20.0), bleeds: true, ..Default::default() }), ..Default::default() }),
            ..Default::default()
        }
        .into(),
    ));
    // 3 CreatePage (dont une plage PDF), 4 ModifyPage (fond, signet, déplacement).
    let p = n.append_page();
    let pdf = PdfPageSource {
        meta: AssetMeta { hash: pdf_hash, file_name: "cours.pdf".into(), mime_type: "application/pdf".into(), file_size: pdf_bytes.len() as u64 },
        layout: PdfLayout::FitCropBox,
        total_pages: 5,
        pages_consumed: 2,
        page_offset: 1,
        crop_boxes: vec![Size::A4, Size::A4],
    };
    let pdf_pages = n.add_pages(Some(0), 2, PageProps { background: PageBackground { paper: None, pdf: Some(pdf), quarter_turns: 1, size: Size::A4, margins: Margins::uniform(0.0) }, bookmarked: true });
    n.commit(Payload::ModifyPages { pages: vec![p], patch: PagePatch { bookmarked: Some(true), ..Default::default() }.into(), move_to: None });
    n.move_page(0, 2);
    n.commit(Payload::SetMetadata(MetadataPatch { cover_page: Some(Some(pdf_pages)), ..Default::default() }.into()));
    // 2 AssetCloudPersisted (site serveur).
    n.receive(Op { id: OpId::new(SiteId::SERVER, 50), seq: 1, client_time: 0, server_time: Some(1_700_000_000_500), audio_time: None, transient: None, payload: Payload::AssetPersisted { hash: pdf_hash } });
    // 5, 6 enregistrements.
    let rec = n.commit(Payload::CreateRecording(
        RecordingProps {
            asset: AssetMeta { hash: audio_hash, file_name: "rec.ogg".into(), mime_type: "audio/ogg".into(), file_size: 20 },
            start_time: 1_700_000_001_000,
            end_time: 1_700_000_061_000,
            name: "Cours".into(),
            segments: vec![RecordingSegment { start_ms: 0, end_ms: 60_000 }],
            z: Some(3),
        }
        .into(),
    ));
    n.commit(Payload::ModifyRecording { recording: rec, patch: RecordingPatch { name: Some("Cours 1".into()), segments: Some(vec![RecordingSegment { start_ms: 0, end_ms: 30_000 }]), ..Default::default() }.into() });
    // 15–17 encre (audio_time, diffusion, modification).
    n.set_audio_time(Some(1_700_000_002_000));
    let ink = n.create_ink(p, Point::new(100.0, 120.0), InkProps {
        tool: Tool::Pencil,
        style: StrokeStyle::Dash,
        color: Color::rgb(10, 20, 30),
        width: 1.5,
        path: stroke(4),
        custom_path: Some(path::encode(&[PathElement { segment: Segment::MoveTo(Point::default()), attrs: None }, PathElement { segment: Segment::LineTo(Point::new(3.0, 3.0)), attrs: None }])),
        style_map: vec![StrokeParams { pencil_seed: 42, pencil_reference: Point::new(1.0, 2.0), dash_phase: 0.5, dash_period: 4.0 }],
        audio_duration: Some(800),
        nib_angle: Some(45),
        nib_flatness: Some(3),
        effects: 5,
        effects_tinted: false,
        ..Default::default()
    });
    n.set_audio_time(None);
    n.append_ink_path(ink, stroke(3), stroke(2));
    let tape = n.create_ink(p, Point::new(10.0, 10.0), InkProps { tool: Tool::Tape, tape_pattern: Some(2), path: stroke(2), fill_color: Some(Color::rgb(1, 2, 3)), fill_path: Some(stroke(2)), ..Default::default() });
    n.commit(Payload::ModifyInks {
        inks: vec![ink],
        placement: PlacementPatch { page: Some(p), origin: Some(Point::new(5.0, 6.0)), rotation: Some(0.25), scale: Some(Scale { x: 2.0, y: 2.0 }), z: Some(Some(9)), ..Default::default() }.into(),
        patch: InkPatch { color: Some(Color::rgb(200, 0, 0)), width: Some(3.0), fill_color: Some(None), style_map: Some(vec![]), effects: Some(1), effects_tinted: Some(true), nib_angle: Some(Some(10)), ..Default::default() }.into(),
    });
    // 18, 19 formes.
    let line = n.commit(Payload::CreateShape {
        placement: PlacementProps { page: p, origin: Point::new(1.0, 1.0), z: Some(4), locked: true, ..Default::default() },
        props: ShapeProps { geometry: ShapeGeometry::Line { start: Point::default(), control1: Some(Point::new(1.0, 2.0)), control2: None, end: Point::new(50.0, 0.0), arrow_head: true }, measurement_unit: Some(MeasureUnit::Feet), force: Some(0.7), smart_highlight: true, ..Default::default() }.into(),
    });
    let poly = n.commit(Payload::CreateShape {
        placement: PlacementProps { page: p, ..Default::default() },
        props: ShapeProps { geometry: ShapeGeometry::Polygon { points: (0..6).map(|i| Point::new(i as f32, (i * 2) as f32)).collect() }, fill_color: Some(Color::rgb(0, 0, 255)), style: StrokeStyle::Dots, tape_pattern: None, ..Default::default() }.into(),
    });
    let ell = n.commit(Payload::CreateShape { placement: PlacementProps { page: p, ..Default::default() }, props: ShapeProps::default().into() });
    n.commit(Payload::ModifyShapes {
        shapes: vec![poly, ell],
        placement: PlacementPatch { rotation: Some(1.0), locked: Some(true), ..Default::default() }.into(),
        patch: ShapePatch { border_width: Some(2.0), fill_color: Some(Some(Color::WHITE)), geometry: Some(ShapeGeometry::Ellipse { size: Size::new(30.0, 40.0) }), tool: Some(Tool::Highlighter), style: Some(StrokeStyle::FixedWidth), measurement_unit: Some(Some(MeasureUnit::Meters)), ..Default::default() }.into(),
    });
    // 20, 21 groupes.
    let g = n.commit(Payload::CreateGroup(GroupProps { members: vec![ink, line] }));
    n.commit(Payload::ModifyGroup { group: g, patch: GroupPatch { members: Some(vec![ink, line, poly]) } });
    // 22, 23 blocs : texte, image, maths, tableau.
    let tb = n.create_text_block(p, Point::new(36.0, 300.0));
    let img = n.create_block(p, Point::new(300.0, 300.0), BlockProps {
        kind: BlockKind::Image,
        image: Some(ImageAsset { meta: AssetMeta { hash: img_hash, mime_type: "image/png".into(), ..Default::default() }, pixel_size: Size::new(80.0, 60.0) }),
        web_url: Some("https://example.org/i.png".into()),
        caption: true,
        ..Default::default()
    }, None);
    let math = n.create_block(p, Point::default(), BlockProps { kind: BlockKind::Math, math_latex: Some("x^2".into()), math_color: Some(Color::BLACK), ..Default::default() }, None);
    let note_block = n.create_block(p, Point::default(), BlockProps { kind: BlockKind::Text, paper: Some(Paper { background: Color::rgb(255, 250, 200), ..Default::default() }), margins: Some(Margins { top: 8.0, bottom: 8.0, left: 12.0, right: 12.0 }), fit_width_to_text: true, corner: Corner::Round, text_wrap: TextWrap::NoWrap, ..Default::default() }, None);
    n.commit(Payload::ModifyBlocks {
        blocks: vec![img],
        placement: PlacementPatch { scale: Some(Scale { x: 0.5, y: 0.5 }), ..Default::default() }.into(),
        patch: BlockPatch { crop: Some(Some(Rect { origin: Point::new(1.0, 1.0), size: Size::new(10.0, 10.0) })), flip_horizontal: Some(true), flip_vertical: Some(false), caption: Some(false), size: Some(Size::new(100.0, 75.0)), ..Default::default() }.into(),
    });
    n.commit(Payload::ModifyBlocks { blocks: vec![math], placement: Default::default(), patch: BlockPatch { math_latex: Some(Some("\\sqrt{2}".into())), math_color: Some(None), ..Default::default() }.into() });
    n.commit(Payload::ModifyBlocks { blocks: vec![note_block], placement: Default::default(), patch: BlockPatch { paper: Some(None), fit_width_to_text: Some(false), corner: Some(Corner::Square), text_wrap: Some(TextWrap::PixelAlign), ..Default::default() }.into() });
    let t = n.create_block(p, Point::new(0.0, 500.0), BlockProps { kind: BlockKind::Table, ..Default::default() }, Some(TableInit { rows: 2, columns: 2, column_width: 100.0, row_height: 30.0, header_row: true, column_widths: vec![150.0], row_heights: vec![] }));
    // 34–36 tableaux.
    let axis = n.commit(Payload::InsertTableAxis { table: t, axis: Axis::Columns, after: Some(t.item(0)), count: 2, sizes: vec![80.0, 90.0] });
    let cell = n.commit(Payload::CreateTableCell(TableCell { table: t, row: t.item(1), column: axis.item(0) }));
    n.insert_text(cell, 0, "42");
    n.commit(Payload::ModifyTable { table: t, column_widths: vec![(axis.item(1), 60.0)], row_heights: vec![(t.item(0), 44.0)], header_row: Some(false) });
    // 7–14, 28 texte.
    n.insert_text(tb, 0, "Titre\nPremier paragraphe\nSecond 😀");
    n.insert_text(tb, 5, "!"); // InsertChar
    n.insert_text(BODY_TEXT, 0, "Corps de la note");
    n.delete_text(tb, 0..1); // RemoveChar
    let rm = n.delete_text(tb, 2..4).unwrap(); // RemoveChars
    let Some(Op { payload: Payload::RemoveText { chars, .. }, .. }) = n.log().get(rm).cloned() else { panic!() };
    n.commit(Payload::ReviveText { field: tb, chars });
    n.set_char_style(tb, 0..4, CharStylePatch { bold: Some(true), italic: Some(false), underline: Some(true), strikethrough: Some(true), highlight: Some(Some(Color::HIGHLIGHTER)), color: Some(Some(Color::rgb(170, 170, 170))), font_family: Some(Some("Courier New".into())), font_size: Some(Some(24.0)), superscript: Some(true), subscript: Some(false), code: Some(true), ..Default::default() });
    n.set_char_style(tb, 6..10, CharStylePatch { link: Some(Some("https://example.org".into())), ..Default::default() });
    n.set_char_style(tb, 2..3, CharStylePatch { color: Some(None), font_size: Some(None), highlight: Some(None), ..Default::default() });
    n.set_paragraph_style(tb, 7..8, ParagraphStylePatch { list: Some(ListKind::CheckBox), indent: Some(2), alignment: Some(Alignment::Center), line_spacing: Some(1.5), ..Default::default() });
    n.set_paragraph_style(tb, 0..1, ParagraphStylePatch { list: Some(ListKind::CodeBlock), code_language: Some(Some("rust".into())), direction: Some(WritingDirection::RightToLeft), alignment: Some(Alignment::Natural), ..Default::default() });
    n.set_paragraph_style(tb, 30..31, ParagraphStylePatch { direction: Some(WritingDirection::Natural), code_language: Some(None), ..Default::default() });
    n.set_checkbox(tb, 8, true);
    n.set_checkbox(tb, 0, false);
    n.commit(Payload::ClearStyle { field: tb, start: Boundary::Start, end: Boundary::End, paragraph: true });
    n.commit(Payload::ClearStyle { field: BODY_TEXT, start: Boundary::Start, end: Boundary::End, paragraph: false });
    // 24 positions, 25 suppression / résurrection.
    n.translate(&[tape, line], 3.0, 4.0);
    n.bring_to_front(&[ell]);
    n.commit(Payload::ModifyPlacements(vec![PlacementChange { target: ell, patch: PlacementPatch { page: Some(pdf_pages), origin: Some(Point::new(2.0, 2.0)), rotation: Some(0.5), scale: Some(Scale { x: 1.5, y: 1.0 }), ..Default::default() } }]));
    n.commit(Payload::SetDeleted { delete: vec![DeleteTarget::Entity(tape), DeleteTarget::Page(pdf_pages.op.item(1)), DeleteTarget::TableAxis { table: t, axis: Axis::Rows, id: t.item(1) }], revive: vec![] });
    n.commit(Payload::SetDeleted { delete: vec![], revive: vec![DeleteTarget::Entity(tape), DeleteTarget::Page(pdf_pages.op.item(1))] });
    // 27 champs PDF.
    n.commit(Payload::SetPdfField(PdfFieldChange { asset: pdf_hash, key: "nom".into(), value: Some(PdfFieldValue::Text("Ada".into())) }.into()));
    n.commit(Payload::SetPdfField(PdfFieldChange { asset: pdf_hash, key: "ok".into(), value: Some(PdfFieldValue::Bool(true)) }.into()));
    // 30, 31 commentaires (quatre ancres).
    let tf = n.state().text(tb).unwrap();
    let (a, f) = (tf.chars.nth(0).unwrap(), tf.chars.nth(3).unwrap());
    let c1 = n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Text { field: tb, anchor: a, focus: f }, text: "Pourquoi ?".into(), resolved: false }.into()));
    n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Reply(c1), text: "Parce que.".into(), resolved: false }.into()));
    let c3 = n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Canvas { page: p, origin: Point::new(4.0, 5.0) }, text: "Ici".into(), resolved: false }.into()));
    n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Entities(vec![ink, line]), text: "Ceux-là".into(), resolved: false }.into()));
    n.commit(Payload::ModifyComment { comment: c3, patch: CommentPatch { anchor: Some(CommentAnchor::Canvas { page: p, origin: Point::new(9.0, 9.0) }), text: Some("Ici !".into()), resolved: Some(true) }.into() });
    // 32, 33 connecteurs (trois sortes d'extrémités ; page = page de l'entité de départ).
    let k = n.commit(Payload::CreateConnector {
        placement: PlacementProps { page: p, z: Some(7), ..Default::default() },
        props: ConnectorProps { start: Endpoint::Attached { entity: tb, side: Side::Right }, end: Endpoint::Fractional { entity: img, at: Point::new(0.5, 0.25) }, bends: vec![Bend { pin: BendPin::Y, offset: 3.0 }], start_cap: Cap::Oval, label_position: Some(0.3), ..Default::default() }.into(),
    });
    n.commit(Payload::CreateConnector {
        placement: PlacementProps { page: pdf_pages, ..Default::default() },
        props: ConnectorProps { start: Endpoint::Free { page: pdf_pages, at: Point::new(1.0, 1.0) }, end: Endpoint::Free { page: pdf_pages, at: Point::new(9.0, 9.0) }, path_style: ConnectorPath::Straight, ..Default::default() }.into(),
    });
    n.commit(Payload::ModifyConnectors {
        connectors: vec![k],
        placement: PlacementPatch { z: Some(Some(11)), locked: Some(true), ..Default::default() }.into(),
        patch: ConnectorPatch { path_style: Some(ConnectorPath::Curved), end: Some(Endpoint::Attached { entity: math, side: Side::Auto }), bends: Some(vec![]), end_cap: Some(Cap::Diamond), label_position: Some(None), color: Some(Color::rgb(1, 1, 1)), border_width: Some(1.0), ..Default::default() }.into(),
    });
    n.insert_text(k, 0, "étiquette");
    // Ops acquittées : horodatage serveur.
    let out = n.take_outgoing(3);
    for (i, o) in out.iter().enumerate() {
        n.on_ack(&OpAck { id: o.id, server_time: Some(1_700_000_100_000 + i as i64), server_seq: None, status: AckStatus::Accepted });
    }
    (n, assets)
}

#[test]
fn every_op_kind_roundtrips_to_identical_state() {
    let (n, assets) = full_note();
    let (copy, bytes) = roundtrip(&n, &assets);
    assert_eq!(copy.state(), n.state());
    let kinds = ntb_kinds(&bytes);
    let expected: std::collections::BTreeSet<u8> = (1..=36).filter(|k| *k != 26 && *k != 29).collect();
    assert_eq!(kinds, expected, "types d'op `.ntb` écrits");
    // Rendu dérivé : page PDF affichée.
    let pdf_page = n.state().page_props.keys().find(|p| n.state().page_props[p].background.value.pdf.is_some()).copied().unwrap();
    assert_eq!(copy.state().pdf_page_index(pdf_page), n.state().pdf_page_index(pdf_page));
    // Les ops acquittées gardent leur horodatage serveur.
    assert!(archive::read(&bytes).unwrap().ops.iter().filter(|o| o.server_time.is_some()).count() >= 4);
}

#[test]
fn undo_redo_history_roundtrips() {
    let (mut n, assets) = full_note();
    for _ in 0..15 {
        n.undo();
    }
    for _ in 0..5 {
        n.redo();
    }
    let (copy, _) = roundtrip(&n, &assets);
    // Les annulations de style (suppression de marques) sont réécrites : comparer le rendu.
    for (key, t) in &n.state().texts {
        let c = &copy.state().texts[key];
        assert_eq!(c.plain_text(), t.plain_text());
        assert_eq!(c.paragraphs(), t.paragraphs());
    }
    assert_eq!(copy.state().pages().map(|p| p.id).collect::<Vec<_>>(), n.state().pages().map(|p| p.id).collect::<Vec<_>>());
    let live = |s: &NoteState| s.live_entities().map(|e| (e.id, e.page(), e.z())).collect::<Vec<_>>();
    assert_eq!(live(copy.state()), live(n.state()));
}

#[test]
fn extensions_are_rewritten() {
    let mut n = note(0);
    let p = n.append_page();
    let b = n.create_text_block(p, Point::default());
    n.insert_text(b, 0, "abcdef");
    n.set_char_style(b, 0..3, CharStylePatch { bold: Some(true), ..Default::default() });
    n.undo(); // suppression de marque
    n.set_char_style(b, 3..6, CharStylePatch { italic: Some(true), ..Default::default() });
    // Déplacement de « ab » après « f », puis retour (Restore), puis nouveau déplacement.
    let t = n.state().text(b).unwrap();
    let chars = t.char_range(0, 2);
    let last = t.chars.nth_slot(5);
    n.commit(Payload::MoveText { field: b, chars: chars.clone(), to: MoveTarget::After(last) });
    assert_eq!(n.state().text(b).unwrap().plain_text(), "cdefab");
    n.undo();
    assert_eq!(n.state().text(b).unwrap().plain_text(), "abcdef");
    n.redo();
    n.delete_text(b, 5..6); // supprime « b » (caractère déplacé)
    n.set_char_style(b, 4..5, CharStylePatch { underline: Some(true), ..Default::default() });
    // Page déplacée puis remise en place par annulation.
    n.append_page();
    n.append_page();
    n.move_page(0, 2);
    n.undo();
    // Op neutralisée.
    let out = n.take_outgoing(usize::MAX);
    let last_op = out.last().unwrap().id;
    n.on_ack(&OpAck { id: last_op, server_time: None, server_seq: None, status: AckStatus::Rejected { error: NakError::ValidationError, retryable: false, retry_after_ms: None } });

    let (copy, bytes) = roundtrip(&n, &BTreeMap::new());
    let a = n.state().text(b).unwrap();
    let c = copy.state().text(b).unwrap();
    assert_eq!(c.plain_text(), "cdefa");
    assert_eq!(c.plain_text(), a.plain_text());
    assert_eq!(c.runs(), a.runs());
    assert_eq!(copy.state().pages().map(|p| p.id).collect::<Vec<_>>(), n.state().pages().map(|p| p.id).collect::<Vec<_>>());
    assert!(!ntb_kinds(&bytes).is_empty());
}

#[test]
fn reader_accepts_stored_entries_extensions_and_extra_files() {
    let (n, assets) = full_note();
    let mut file = NtbFile::new(header(), n.log().iter().cloned().collect());
    file.assets = assets;
    file.extra.insert("index/ios/a.plist".into(), b"<plist/>".to_vec());
    let bytes = archive::write(&file).unwrap();
    // Réécrit l'archive en entrées « stockées », assets nommés `<sha512>.<ext>`.
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..])).unwrap();
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let name = f.name().to_owned();
        if f.is_dir() {
            continue;
        }
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut data).unwrap();
        let name = if name.starts_with("assets/") { format!("{name}.pdf") } else { name };
        w.start_file(name, opts).unwrap();
        std::io::Write::write_all(&mut w, &data).unwrap();
    }
    let stored = w.finish().unwrap().into_inner();
    let back = archive::read(&stored).unwrap();
    assert_eq!(back.assets, file.assets);
    assert_eq!(back.extra.get("index/ios/a.plist").map(Vec::as_slice), Some(&b"<plist/>"[..]));
    let mut copy = note(9);
    copy.receive_all(back.ops);
    assert_eq!(copy.state(), n.state());
}

fn zip_with(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (n, d) in entries {
        w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut w, d).unwrap();
    }
    w.finish().unwrap().into_inner()
}

#[test]
fn reader_rejections() {
    let bundle = codec::encode_bundle(&header(), &[]);
    assert!(matches!(archive::read(&zip_with(&[("manifest.json", b"{}"), ("noteBundle", &bundle)])), Err(NtbError::MissingEntry("version"))));
    assert!(matches!(archive::read(&zip_with(&[("version", b"2"), ("manifest.json", b"{}"), ("noteBundle", &bundle)])), Err(NtbError::UnsupportedVersion(_))));
    assert!(matches!(archive::read(&zip_with(&[("version", b"1"), ("noteBundle", &bundle)])), Err(NtbError::MissingEntry("manifest.json"))));
    assert!(matches!(archive::read(&zip_with(&[("version", b"1"), ("manifest.json", b"{")])), Err(NtbError::Manifest(_))));
    assert!(matches!(archive::read(&zip_with(&[("version", b"1"), ("manifest.json", b"{}")])), Err(NtbError::MissingEntry("noteBundle"))));
    let bad_asset = format!("assets/{}", "0".repeat(128));
    assert!(matches!(archive::read(&zip_with(&[("version", b"1"), ("manifest.json", b"{}"), ("noteBundle", &bundle), (&bad_asset, b"x")])), Err(NtbError::AssetHashMismatch(_))));
    let newer = codec::encode_bundle(&BundleHeader { schema_version: 99, ..header() }, &[]);
    assert!(matches!(archive::read(&zip_with(&[("version", b"1"), ("manifest.json", b"{}"), ("noteBundle", &newer)])), Err(NtbError::SchemaTooNew(99))));
    assert!(matches!(archive::read(&zip_with(&[("version", b"1"), ("manifest.json", b"{}"), ("noteBundle", &[1, 2, 3])])), Err(NtbError::Bundle(_))));
}

#[test]
fn minimal_file_per_spec_procedure() {
    // format-ntb.md §9 : métadonnées, une page sans `Location`, une encre sur SeqId(0, 1, 0).
    let mut n = note(0);
    n.commit(Payload::SetMetadata(MetadataPatch { title: Some("Minimal".into()), layout: Some(LayoutMode::Paged), ..Default::default() }.into()));
    let p = n.append_page();
    assert_eq!(p, OpId::new(SiteId(0), 2).item(0));
    n.create_ink(p, Point::new(72.0, 72.0), InkProps { path: stroke(3), ..Default::default() });
    let file = NtbFile::new(header(), n.log().iter().cloned().collect());
    let bytes = archive::write(&file).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..])).unwrap();
    let names: Vec<&str> = z.file_names().collect();
    assert_eq!(names, vec!["version", "noteBundle", "manifest.json"]);
    let mut v = String::new();
    std::io::Read::read_to_string(&mut z.by_name("version").unwrap(), &mut v).unwrap();
    assert_eq!(v, "1");
    let mut bundle = Vec::new();
    std::io::Read::read_to_end(&mut z.by_name("noteBundle").unwrap(), &mut bundle).unwrap();
    let (h, ops) = codec::decode_bundle(&bundle).unwrap();
    assert_eq!(h.schema_version, 21);
    assert_eq!(ops.len(), 3);
    // Chemin recopié octet pour octet.
    let Payload::CreateInk { props, .. } = &ops[2].payload else { panic!() };
    assert_eq!(props.path, stroke(3));
}

#[test]
fn foreign_order_duplicates_and_default_background() {
    // Ops dans le désordre, doublon avec et sans `ServerTime`, page sans fond explicite.
    let mut n = note(3);
    n.commit(Payload::SetMetadata(MetadataPatch { page_background: Some(PageBackground { size: Size::A4, ..Default::default() }), ..Default::default() }.into()));
    let p = n.append_page();
    n.create_ink(p, Point::default(), InkProps::default());
    let mut ops: Vec<Op> = n.log().iter().cloned().collect();
    let mut dup = ops[2].clone();
    dup.server_time = Some(123);
    ops.push(dup);
    ops.reverse();
    let mut encoded = codec::encode_bundle(&header(), &ops);
    // Réécrit le CreatePage sans `Background` : décode, retire le fond, réencode à la main.
    let (_, mut decoded) = codec::decode_bundle(&encoded).unwrap();
    assert_eq!(decoded.len(), 4);
    for o in &mut decoded {
        if let Payload::CreatePages { props, .. } = &mut o.payload {
            props.background = PageBackground { size: Size::A4, ..Default::default() };
        }
    }
    encoded = codec::encode_bundle(&header(), &decoded);
    let file = zip_with(&[("version", b"1"), ("manifest.json", b"{\"appVersion\":\"x\"}"), ("noteBundle", &encoded)]);
    let back = archive::read(&file).unwrap();
    assert_eq!(back.ops.len(), 3);
    assert_eq!(back.ops.iter().find(|o| o.id == ops[0].id).unwrap().server_time, Some(123));
    let mut copy = note(9);
    copy.receive_all(back.ops);
    assert_eq!(copy.state().page_props[&p].background.value.size, Size::A4);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// Notes aléatoires (encre, texte, styles, pages, placements, suppressions, annulations) :
    /// l'aller-retour conserve le rendu et la réécriture est stable.
    #[test]
    fn random_notes_roundtrip(actions in prop::collection::vec((0u8..12, any::<u16>(), any::<u16>()), 1..80)) {
        let mut n = note(0);
        let p = n.append_page();
        let b = n.create_text_block(p, Point::default());
        let mut inks = Vec::new();
        for (k, a, c) in actions {
            n.set_time(1_700_000_000_000 + a as i64);
            let len = n.state().text(b).map_or(0, |t| t.len());
            match k {
                0 => inks.push(n.create_ink(p, Point::new(a as f32 % 500.0, c as f32 % 700.0), InkProps { path: stroke(2 + a as usize % 5), color: Color::rgb(a as u8, c as u8, 0), ..Default::default() })),
                1 => { n.insert_text(b, a as usize % (len + 1), ["x", "yz", "\n", "é😀"][c as usize % 4]); }
                2 if len > 0 => { let s = a as usize % len; n.delete_text(b, s..(s + 1 + c as usize % 3).min(len)); }
                3 if len > 1 => { let s = a as usize % (len - 1); n.set_char_style(b, s..s + 1, CharStylePatch { bold: Some(c % 2 == 0), color: Some(Some(Color::rgb(c as u8, 0, 0))), ..Default::default() }); }
                4 if len > 0 => { n.set_paragraph_style(b, a as usize % len..a as usize % len + 1, ParagraphStylePatch { list: Some(ListKind::Bullet), indent: Some((c % 8) as u8), ..Default::default() }); }
                5 if !inks.is_empty() => { let i = inks[a as usize % inks.len()]; n.translate(&[i], 1.0, 2.0); }
                6 if !inks.is_empty() => { let i = inks[a as usize % inks.len()]; n.set_deleted(vec![DeleteTarget::Entity(i)], c % 2 == 0); }
                7 => { n.append_page(); }
                8 => { let pc = n.state().page_count(); if pc > 0 { n.move_page(a as usize % pc, c as usize % pc); } }
                9 => { n.undo(); }
                10 => { n.redo(); }
                11 if len > 0 => { n.set_checkbox(b, a as usize % len, c % 2 == 0); }
                _ => {}
            }
        }
        let file = NtbFile::new(header(), n.log().iter().cloned().collect());
        let bytes = archive::write(&file).unwrap();
        let back = archive::read(&bytes).unwrap();
        prop_assert_eq!(archive::write(&back).unwrap(), bytes);
        let mut copy = note(9);
        copy.receive_all(back.ops);
        prop_assert_eq!(copy.pending_len(), 0);
        let (s, c) = (n.state(), copy.state());
        prop_assert_eq!(c.text(b).unwrap().paragraphs(), s.text(b).unwrap().paragraphs());
        prop_assert_eq!(c.pages().map(|p| p.id).collect::<Vec<_>>(), s.pages().map(|p| p.id).collect::<Vec<_>>());
        let live = |s: &NoteState| s.live_entities().map(|e| (e.id, e.page(), e.z(), e.placement.as_ref().map(|p| p.origin.value))).collect::<Vec<_>>();
        prop_assert_eq!(live(c), live(s));
    }
}

#[test]
fn graphs_survive_roundtrip_in_extension_entry() {
    let mut n = note(3);
    let p = n.append_page();
    let b = n.create_text_block(p, Point::new(10.0, 10.0));
    n.insert_text(b, 0, "Graphe :");
    let props = GraphProps {
        functions: vec![GraphFunction { source: "x^2".into(), color: Color { r: 1, g: 2, b: 3, a: 255 } }, GraphFunction { source: "2x+3".into(), color: Color { r: 9, g: 8, b: 7, a: 255 } }],
        x_range: Some(GraphRange { min: -4.0, max: 6.0 }),
        x_label: "temps".into(),
        ..Default::default()
    };
    let g = n.create_graph(p, Point::new(40.0, 80.0), props);
    n.modify_graph(g, GraphPatch { pi_units: Some(true), ..Default::default() });
    // Op générique mixte : un placement de bloc et un placement de graphe.
    n.translate(&[b, g], 5.0, 7.0);
    let g2 = n.create_graph(p, Point::new(0.0, 300.0), GraphProps::default());
    n.commit(Payload::SetDeleted { delete: vec![DeleteTarget::Entity(g2)], revive: Vec::new() });
    let (copy, bytes) = roundtrip(&n, &BTreeMap::new());
    assert_eq!(copy.state(), n.state());
    // Le bundle reste du `.ntb` pur ; l'extension est une entrée à part.
    let file = archive::read(&bytes).unwrap();
    assert!(file.extra.is_empty(), "entrée d'extension consommée à la lecture");
    let z = zip::ZipArchive::new(std::io::Cursor::new(bytes.clone())).unwrap();
    assert!(z.file_names().any(|f| f == nb_ntb::ext::ENTRY));
    let bundle_kinds = ntb_kinds(&bytes);
    assert!(bundle_kinds.contains(&24) && bundle_kinds.contains(&22));
}
