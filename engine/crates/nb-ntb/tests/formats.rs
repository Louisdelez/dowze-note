//! Exports texte, images de pages, import d'images, archive de bibliothèque, fichiers réels.

use nb_model::prelude::*;
use nb_model::study::{Rating, Review};
use nb_ntb::export::{export_page_images, to_markdown, to_plain_text, to_rtf, PageImageOptions, PageRenderer};
use nb_ntb::images::import_images;
use nb_ntb::library::{export_library, read_manifest, restore_library, OnConflict, RestoreOptions};
use nb_ntb::study::{apply_import, ImportedCard};
use nb_store::*;

fn rich_note() -> Note {
    let mut n = Note::new(NoteHeader { note_id: Uuid(42), ..Default::default() }, SiteId(1));
    n.set_time(1_000);
    n.commit(Payload::SetMetadata(Box::new(MetadataPatch { title: Some("Cours * 1".into()), ..Default::default() })));
    let p = n.append_page();
    // Deux blocs : le second est plus haut sur la page, il passe en premier.
    let low = n.create_text_block(p, Point::new(36.0, 400.0));
    n.insert_text(low, 0, "Liste\nun\ndeux\nfin");
    n.set_paragraph_style(low, 6..13, ParagraphStylePatch { list: Some(ListKind::Bullet), ..Default::default() });
    let high = n.create_text_block(p, Point::new(36.0, 36.0));
    n.insert_text(high, 0, "Bonjour le monde été");
    n.set_char_style(high, 0..7, CharStylePatch { bold: Some(true), ..Default::default() });
    n.set_char_style(high, 11..16, CharStylePatch { italic: Some(true), color: Some(Some(Color::rgb(255, 0, 0))), ..Default::default() });
    let table = n.create_block(
        p,
        Point::new(36.0, 600.0),
        BlockProps { kind: BlockKind::Table, ..Default::default() },
        Some(TableInit { rows: 2, columns: 2, header_row: true, ..Default::default() }),
    );
    let t = n.state().block(table).unwrap().table.clone().unwrap();
    let rows: Vec<_> = t.rows.ids().collect();
    let cols: Vec<_> = t.columns.ids().collect();
    for (r, row) in rows.iter().enumerate() {
        for (c, col) in cols.iter().enumerate() {
            let cell = n.commit(Payload::CreateTableCell(TableCell { table, row: *row, column: *col }));
            n.insert_text(cell, 0, &format!("c{r}{c}"));
        }
    }
    n
}

#[test]
fn text_exports() {
    let n = rich_note();
    let st = n.state();
    let txt = to_plain_text(st);
    assert_eq!(txt, "Bonjour le monde été\n\nListe\nun\ndeux\nfin\n\nc00\tc01\nc10\tc11\n");
    let md = to_markdown(st);
    assert!(md.starts_with("# Cours \\* 1\n\n**Bonjour** le *monde* été\n\nListe\n\n- un\n- deux\n\nfin\n"), "{md}");
    assert!(md.contains("| c00 | c01 |\n|---|---|\n| c10 | c11 |"), "{md}");
    let rtf = to_rtf(st);
    assert!(rtf.starts_with("{\\rtf1"));
    assert!(rtf.contains("{\\b Bonjour}"), "{rtf}");
    assert!(rtf.contains("\\red255\\green0\\blue0;"));
    assert!(rtf.contains("\\u233?"), "é échappé : {rtf}");
    assert!(rtf.contains("\\bullet\\tab"));
    assert!(rtf.contains("\\cell"));
    assert_eq!(rtf.matches('{').count(), rtf.matches('}').count());
}

struct FakeRenderer(usize);

impl PageRenderer for FakeRenderer {
    type Error = String;
    fn render_page(&mut self, state: &NoteState, page: PageId, opts: &PageImageOptions) -> core::result::Result<Vec<u8>, String> {
        self.0 += 1;
        let n = state.entities_on_page(page).len();
        Ok(format!("{n}@{}", opts.scale).into_bytes())
    }
}

#[test]
fn page_images_through_renderer_hook() {
    let mut n = rich_note();
    n.append_page();
    let mut r = FakeRenderer(0);
    let imgs = export_page_images(n.state(), &mut r, None, &PageImageOptions::default()).unwrap();
    assert_eq!(imgs.len(), 2);
    assert_eq!(imgs[0].file_name, "Cours * 1 - page 1.png".replace('*', "-"));
    assert_eq!(imgs[1].bytes, b"0@2");
    let one = export_page_images(n.state(), &mut r, Some(1..2), &PageImageOptions::default()).unwrap();
    assert_eq!((one.len(), one[0].number), (1, 2));
}

fn png(w: u32, h: u32) -> Vec<u8> {
    let mut v = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    v.extend(w.to_be_bytes());
    v.extend(h.to_be_bytes());
    v.extend([8, 6, 0, 0, 0]);
    v
}

#[test]
fn images_become_pages() {
    let mut store = MemStore::new();
    let mut n = Note::new(NoteHeader::default(), SiteId(1));
    n.append_page();
    let files = vec![("a.png".to_string(), png(2000, 1000)), ("b.png".to_string(), png(100, 100))];
    let out = import_images(&mut n, &mut store, &files, None).unwrap();
    assert_eq!(n.state().page_count(), 3);
    assert_eq!(n.state().page_at(1), Some(out[0].0));
    let b = n.state().block(out[0].1).unwrap();
    assert!(b.state.size.value.width <= 612.0);
    let hash = b.state.image.value.as_ref().unwrap().meta.hash;
    assert_eq!(store.asset(&hash).unwrap().unwrap(), files[0].1);
    // Un fichier refusé : rien n'est importé.
    let bad = vec![("ok.png".to_string(), png(1, 1)), ("x.heic".to_string(), b"....ftypheic".to_vec())];
    assert!(import_images(&mut n, &mut store, &bad, None).is_err());
    assert_eq!(n.state().page_count(), 3);
    // Une seule annulation par image (page et bloc).
    n.undo();
    assert_eq!(n.state().page_count(), 2);
    assert!(n.state().live_entity(out[1].1).is_none());
}

fn ws() -> Uuid {
    Uuid(0xAAAA)
}

fn fill_library(s: &mut dyn Store) -> Note {
    s.put_workspace(&Workspace { id: ws(), kind: WorkspaceKind::Private, name: "Perso".into(), updated_at: 1 }).unwrap();
    s.put_organizer(&Organizer {
        id: Uuid(7),
        kind: OrganizerKind::Subject,
        title: "Bio".into(),
        parent: None,
        workspace: ws(),
        color: Some("#00ff00".into()),
        emoji: None,
        locked: false,
        sibling_order: 1.0,
        updated_at: 1,
    })
    .unwrap();
    let mut n = rich_note();
    let files = vec![("img.png".to_string(), png(300, 200))];
    import_images(&mut n, s, &files, None).unwrap();
    let (deck, cards) = apply_import(&mut n, "Paquet", &[ImportedCard { front: "q".into(), back: "r".into() }]);
    assert_eq!(n.state().cards(deck).len(), 1);
    let mut summary = NoteSummary::new(Uuid(42), ws(), "Cours * 1", 5);
    summary.organizer = Some(Uuid(7));
    s.put_note(&summary).unwrap();
    let ops = n.take_outgoing(usize::MAX);
    let half = ops.len() / 2;
    s.append_ops(Uuid(42), &ops[..half], UploadState::Uploaded).unwrap();
    // Instantané au milieu : le journal antérieur peut être élagué.
    let mid = s.open_note(Uuid(42), SiteId(9)).unwrap();
    s.compact_note(Uuid(42), &mid, 10, CompactionPolicy { max_tail_ops: 1, max_tail_bytes: 1, keep_snapshots: 1 }).unwrap();
    s.append_ops(Uuid(42), &ops[half..], UploadState::Pending).unwrap();
    s.append_review(Uuid(42), &Review { card: cards[0], at_ms: 100, rating: Rating::Good }).unwrap();
    s.put_thumbnail(&Thumbnail { note: Uuid(42), site: SiteId(1), timestamp: 3, png: png(10, 10), upload: UploadState::Uploaded }).unwrap();
    s.create_audio_stream(&AudioStream { id: Uuid(900), note: Uuid(42), start_time: 1, last_update: 2, mime: "audio/mp4".into(), total_ms: 0 }).unwrap();
    s.append_audio_segment(Uuid(900), Uuid(901), 2, b"aac", 500).unwrap();
    n
}

#[test]
fn library_archive_roundtrip() {
    let mut a = MemStore::new();
    let original = fill_library(&mut a);
    let zip = export_library(&a, 1234).unwrap();
    let m = read_manifest(&zip).unwrap();
    assert_eq!((m.notes.len(), m.organizers.len(), m.audio.len(), m.reviews.len()), (1, 1, 1, 1));

    let mut b = MemStore::new();
    let rep = restore_library(&mut b, &zip, &RestoreOptions::default()).unwrap();
    assert_eq!(rep.notes, vec![(Uuid(42), Uuid(42))]);
    let restored = b.open_note(Uuid(42), SiteId(5)).unwrap();
    assert_eq!(restored.state(), original.state());
    assert_eq!(b.note(Uuid(42)).unwrap().unwrap().organizer, Some(Uuid(7)));
    assert_eq!(b.reviews(Uuid(42)).unwrap().len(), 1);
    assert_eq!(b.audio_data(Uuid(900)).unwrap(), b"aac");
    assert!(b.thumbnail(Uuid(42)).unwrap().is_some());
    let img = nb_ntb::library::referenced_assets(restored.state());
    assert_eq!(img.len(), 1);
    assert!(b.asset(img.iter().next().unwrap()).unwrap().is_some());
    assert_eq!(b.pending_ops(Uuid(42)).unwrap().len(), b.ops_after(Uuid(42), 0).unwrap().len());

    // Deuxième restauration : copie sous un nouvel identifiant, ou rien.
    let rep2 = restore_library(&mut b, &zip, &RestoreOptions::default()).unwrap();
    let (_, copy) = rep2.notes[0];
    assert_ne!(copy, Uuid(42));
    assert_eq!(b.open_note(copy, SiteId(5)).unwrap().state(), original.state());
    let rep3 = restore_library(&mut b, &zip, &RestoreOptions { on_conflict: OnConflict::Skip, new_id: None }).unwrap();
    assert_eq!(rep3.skipped, vec![Uuid(42)]);

    // Le `.ntb` de l'archive reste lisible seul (sans les ops d'étude).
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&zip[..])).unwrap();
    let mut ntb = Vec::new();
    std::io::Read::read_to_end(&mut z.by_name("notes/00000000-0000-0000-0000-00000000002a.ntb").unwrap(), &mut ntb).unwrap();
    let f = nb_ntb::read(&ntb).unwrap();
    assert!(!f.assets.is_empty());
}

#[test]
fn library_archive_on_sqlite() {
    let mut a = SqliteStore::open_in_memory().unwrap();
    let original = fill_library(&mut a);
    let zip = export_library(&a, 1).unwrap();
    let mut b = SqliteStore::open_in_memory().unwrap();
    restore_library(&mut b, &zip, &RestoreOptions::default()).unwrap();
    assert_eq!(b.open_note(Uuid(42), SiteId(5)).unwrap().state(), original.state());
}

/// Crochet de fichiers réels : si `DOWZE_NOTE_NTB_SAMPLES` désigne un dossier, chaque `.ntb` qu'il
/// contient (sous-dossiers compris) doit se relire à l'identique après réécriture.
#[test]
fn real_samples_roundtrip() {
    let Some(dir) = std::env::var_os("DOWZE_NOTE_NTB_SAMPLES") else { return };
    let mut stack = vec![std::path::PathBuf::from(dir)];
    let mut count = 0;
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            if p.extension().and_then(|x| x.to_str()).map(str::to_ascii_lowercase).as_deref() != Some("ntb") {
                continue;
            }
            let bytes = std::fs::read(&p).unwrap();
            let a = nb_ntb::read(&bytes).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let again = nb_ntb::read(&nb_ntb::write(&a).unwrap()).unwrap();
            assert_eq!(again.ops, a.ops, "{}", p.display());
            assert_eq!(again.assets, a.assets, "{}", p.display());
            let (mut x, mut y) = (Note::new(NoteHeader::default(), SiteId(0)), Note::new(NoteHeader::default(), SiteId(0)));
            x.receive_all(a.ops);
            y.receive_all(again.ops);
            assert_eq!(x.state(), y.state(), "{}", p.display());
            assert_eq!(x.pending_len(), 0, "{} : dépendances manquantes", p.display());
            count += 1;
        }
    }
    eprintln!("DOWZE_NOTE_NTB_SAMPLES : {count} fichiers relus");
}
