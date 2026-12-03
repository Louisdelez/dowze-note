//! Import `.note` iOS → ops (fonction `legacy-note`). Fixtures synthétiques fabriquées ici.
#![cfg(feature = "legacy-note")]

use std::collections::BTreeMap;
use std::io::{Cursor, Write};

use dowze_note_core::{Asset, Element, ImageEl, InkKind, Page, Paper, PaperStyle, Recording, Stroke, TextAlign, TextBox};
use nb_model::prelude::*;
use nb_ntb::archive::{self, sha512, NtbFile};
use nb_ntb::codec::BundleHeader;
use nb_ntb::legacy::{from_core_note, import_note};
use plist::{Dictionary, Uid, Value};

/// `.note` synthétique minimal : archive à clés (un trait, un texte) dans un ZIP.
fn synthetic_note() -> Vec<u8> {
    let uid = |n: u64| Value::Uid(Uid::new(n));
    let mut objs: Vec<Value> = vec![Value::String("$null".into())];
    let push = |v: Value, objs: &mut Vec<Value>| {
        objs.push(v);
        (objs.len() - 1) as u64
    };
    let mut pts = Vec::new();
    for v in [10.0f32, 100.0, 20.0, 100.0, 30.0, 100.0, 40.0, 100.0] {
        pts.extend_from_slice(&v.to_le_bytes());
    }
    let mut hash = Dictionary::new();
    hash.insert("curvesnumpoints".into(), Value::Data(4i32.to_le_bytes().to_vec()));
    hash.insert("curvespoints".into(), Value::Data(pts));
    hash.insert("curveswidth".into(), Value::Data(2.0f32.to_le_bytes().to_vec()));
    hash.insert("curvescolors".into(), Value::Data(vec![0x17, 0x49, 0xB3, 0xFF]));
    hash.insert("curvesstyles".into(), Value::Data(vec![3]));
    hash.insert("numcurves".into(), Value::Integer(1.into()));
    let hash_id = push(Value::Dictionary(hash), &mut objs);
    let mut overlay = Dictionary::new();
    overlay.insert("SpatialHash".into(), uid(hash_id));
    let overlay_id = push(Value::Dictionary(overlay), &mut objs);
    let mut reflow = Dictionary::new();
    reflow.insert("pageWidthInDocumentCoordsKey".into(), Value::Real(679.0));
    let reflow_id = push(Value::Dictionary(reflow), &mut objs);
    let text_id = push(Value::String("\nBonjour".into()), &mut objs);
    let mut attr = Dictionary::new();
    attr.insert("stringKey".into(), uid(text_id));
    let attr_id = push(Value::Dictionary(attr), &mut objs);
    let mut rich = Dictionary::new();
    rich.insert("Handwriting Overlay".into(), uid(overlay_id));
    rich.insert("reflowState".into(), uid(reflow_id));
    rich.insert("attributedString".into(), uid(attr_id));
    let rich_id = push(Value::Dictionary(rich), &mut objs);
    let name_id = push(Value::String("Synthétique".into()), &mut objs);
    let mut session = Dictionary::new();
    session.insert("richText".into(), uid(rich_id));
    session.insert("name".into(), uid(name_id));
    let session_id = push(Value::Dictionary(session), &mut objs);
    let mut top = Dictionary::new();
    top.insert("$0".into(), uid(session_id));
    let mut root = Dictionary::new();
    root.insert("$archiver".into(), Value::String("GLKeyedArchiver".into()));
    root.insert("$top".into(), Value::Dictionary(top));
    root.insert("$objects".into(), Value::Array(objs));
    let mut plist_bytes = Vec::new();
    Value::Dictionary(root).to_writer_binary(&mut plist_bytes).unwrap();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("Synth/Session.plist", zip::write::SimpleFileOptions::default()).unwrap();
    zip.write_all(&plist_bytes).unwrap();
    zip.finish().unwrap().into_inner()
}

fn replay(ops: Vec<Op>) -> Note {
    let mut n = Note::new(NoteHeader::default(), SiteId(9));
    n.receive_all(ops);
    assert_eq!(n.pending_len(), 0);
    n
}

#[test]
fn synthetic_note_file_to_ops_and_ntb() {
    let imported = import_note("Synth.note", &synthetic_note(), 1_000).unwrap();
    let n = replay(imported.ops.clone());
    let s = n.state();
    assert_eq!(s.metadata.title.value, "Synthétique");
    assert_eq!(s.page_count(), 1);
    let page = s.page_at(0).unwrap();
    let ents = s.entities_on_page(page);
    let inks: Vec<_> = ents.iter().filter_map(|e| s.ink(e.id)).collect();
    assert_eq!(inks.len(), 1);
    assert_eq!(inks[0].state.color.value, Color::rgb(0x17, 0x49, 0xB3));
    assert!(inks[0].path_elements().unwrap().len() > 2);
    let texts: Vec<String> = ents.iter().filter_map(|e| s.text(e.id)).map(|t| t.plain_text()).collect();
    assert_eq!(texts, vec!["Bonjour".to_string()]);
    // Et l'ensemble passe en `.ntb`.
    let mut file = NtbFile::new(BundleHeader::default(), imported.ops);
    file.assets = imported.assets;
    let back = archive::read(&archive::write(&file).unwrap()).unwrap();
    assert_eq!(replay(back.ops).state(), s);
}

#[test]
fn core_note_with_pdf_background_images_and_recording() {
    let mut note = dowze_note_core::Note::new("Cours", Paper { style: PaperStyle::Grid, ..Default::default() }, 5_000);
    note.pages.clear();
    let pdf_bytes = b"%PDF-1.4 synthetic (not parsed)".to_vec();
    // Fond rastérisé par dowze-note-import pour la page 2 de « cours.pdf ».
    let mut raster = Asset::from_bytes("image/png", "cours.pdf p2", b"\x89PNG raster");
    raster.width = 1224;
    raster.height = 1584;
    let raster_id = note.add_asset(raster);
    let img_id = note.add_asset(Asset::from_bytes("image/jpeg", "photo.jpg", b"\xff\xd8 photo"));
    let audio_id = note.add_asset(Asset::from_bytes("audio/mp4", "rec.m4a", b"audio"));
    note.recordings.push(Recording { id: "r1".into(), asset: audio_id, started: 10_000, duration_ms: 60_000, title: "Cours 1".into(), transcript: vec![] });
    let mut p1 = Page::new(Paper::default());
    p1.background = Some(dowze_note_core::PageBackground { asset: raster_id, source_page: 1 });
    let mut s = Stroke::new(InkKind::Highlighter, dowze_note_core::Color::rgb(255, 246, 0), 12.0);
    s.points = vec![dowze_note_core::Point { x: 50.0, y: 60.0, pressure: 0.5, t: 0 }, dowze_note_core::Point { x: 80.0, y: 62.0, pressure: 0.5, t: 0 }];
    s.audio = Some(dowze_note_core::AudioLink { recording: "r1".into(), offset_ms: 2_500 });
    s.created = 12_500;
    p1.elements.push(Element::Stroke(s));
    let mut tb = TextBox::new(36.0, 400.0);
    tb.text = "Titre".into();
    tb.bold = true;
    tb.align = TextAlign::Center;
    p1.elements.push(Element::Text(tb));
    p1.elements.push(Element::Image(ImageEl { id: "i".into(), rect: dowze_note_core::Rect { x: 10.0, y: 10.0, w: 100.0, h: 80.0 }, asset: img_id, rotation: 90.0, created: 0, crop: None }));
    note.pages.push(p1);
    note.pages.push(Page::new(Paper { style: PaperStyle::Dotted, ..Default::default() }));

    let mut pdfs = BTreeMap::new();
    pdfs.insert("cours.pdf".to_string(), pdf_bytes.clone());
    let imported = from_core_note(&note, &pdfs);
    let n = replay(imported.ops.clone());
    let st = n.state();
    let pages: Vec<PageId> = st.pages().map(|p| p.id).collect();
    assert_eq!(pages.len(), 2);
    let bg = &st.page_props[&pages[0]].background.value;
    let pdf = bg.pdf.as_ref().expect("fond PDF vectoriel");
    assert_eq!(pdf.meta.hash, sha512(&pdf_bytes));
    assert_eq!(st.pdf_page_index(pages[0]), Some(1));
    assert_eq!(st.page_props[&pages[1]].background.value.paper.as_ref().unwrap().flair, Some(Flair::Dots));
    let ents = st.entities_on_page(pages[0]);
    assert_eq!(ents.len(), 3);
    let ink = st.ink(ents[0].id).unwrap();
    assert_eq!(ink.state.tool.value, Tool::Highlighter);
    assert_eq!(ents[0].audio_time, 12_500);
    let text = st.text(ents[1].id).unwrap();
    assert!(text.runs()[0].style.bold);
    assert_eq!(text.paragraphs()[0].style.alignment, nb_model::text::Alignment::Center);
    assert!((ents[2].placement.as_ref().unwrap().rotation.value - core::f32::consts::FRAC_PI_2).abs() < 1e-5);
    let rec = st.live_entities().find(|e| matches!(e.body, EntityBody::Recording(_))).unwrap();
    let EntityBody::Recording(r) = &rec.body else { unreachable!() };
    assert_eq!((r.start_time.value, r.end_time.value), (10_000, 70_000));
    assert_eq!(imported.assets.len(), 3); // PDF, image, audio (le raster n'est plus utilisé)
}
