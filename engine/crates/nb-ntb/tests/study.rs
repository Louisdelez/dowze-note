//! Import de paquets Anki synthétiques (générés ici, aucun fichier tiers).
#![cfg(not(target_arch = "wasm32"))]

use std::io::Write;

use nb_ntb::study::{parse_apkg_pure, read_cards, StudyFormat, StudyImportError, FREE_IMPORT_CARD_LIMIT};

/// Base Anki minimale (table `notes`) sérialisée.
fn collection(notes: &[&str]) -> Vec<u8> {
    let mut c = rusqlite::Connection::open_in_memory().unwrap();
    c.execute_batch(
        "CREATE TABLE notes (id INTEGER PRIMARY KEY, guid TEXT, mid INTEGER, mod INTEGER, usn INTEGER,
         tags TEXT, flds TEXT, sfld TEXT, csum INTEGER, flags INTEGER, data TEXT);",
    )
    .unwrap();
    for (i, f) in notes.iter().enumerate() {
        c.execute(
            "INSERT INTO notes VALUES (?1, 'g', 1, 0, -1, '', ?2, '', 0, 0, '')",
            rusqlite::params![i as i64 + 1, f],
        )
        .unwrap();
    }
    c.serialize("main").unwrap().to_vec()
}

fn apkg(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(bytes).unwrap();
    }
    w.write_all(b"").unwrap();
    w.finish().unwrap().into_inner()
}

#[test]
fn reads_legacy_and_zstd_collections() {
    let db = collection(&["un\x1fone", "<i>deux</i>\x1ftwo&nbsp;!", "{{c1::trois}} = 3\x1f"]);
    let legacy = apkg(&[("collection.anki2", db.clone()), ("media", b"{}".to_vec())]);
    let cards = read_cards(StudyFormat::Apkg, &legacy, Some(FREE_IMPORT_CARD_LIMIT)).unwrap();
    assert_eq!(cards.len(), 3);
    assert_eq!((cards[1].front.as_str(), cards[1].back.as_str()), ("deux", "two !"));
    assert_eq!(cards[2].front, "[…] = 3");

    // Format récent : `collection.anki21b` (zstd) prioritaire sur la base factice `anki2`.
    let modern = collection(&["moderne\x1fmodern"]);
    let z = ruzstd::encoding::compress_to_vec(&modern[..], ruzstd::encoding::CompressionLevel::Fastest);
    let dummy = collection(&["Please update to the latest Anki version\x1f"]);
    let file = apkg(&[("collection.anki2", dummy), ("collection.anki21b", z)]);
    let cards = read_cards(StudyFormat::Apkg, &file, None).unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].back, "modern");
    // Lecteur pur Rust (chemin wasm32) : mêmes cartes, y compris en zstd.
    assert_eq!(parse_apkg_pure(&file).unwrap(), cards);
    assert_eq!(parse_apkg_pure(&legacy).unwrap(), read_cards(StudyFormat::Apkg, &legacy, None).unwrap());

    // Limite du plan.
    let many: Vec<String> = (0..3001).map(|i| format!("q{i}\x1fa{i}")).collect();
    let refs: Vec<&str> = many.iter().map(String::as_str).collect();
    let big = apkg(&[("collection.anki21", collection(&refs))]);
    assert!(matches!(
        read_cards(StudyFormat::Apkg, &big, Some(FREE_IMPORT_CARD_LIMIT)),
        Err(StudyImportError::QuotaExceeded { count: 3001, limit: 3000 })
    ));
    assert!(matches!(read_cards(StudyFormat::Apkg, b"not a zip", None), Err(StudyImportError::Format(_))));
}
