//! Tests du stockage : même suite sur SQLite (mémoire et fichier) et sur le backend mémoire
//! (avec rechargement), comparaison différentielle aléatoire, migrations, journal, compaction,
//! serveur multi-fenêtres.

use std::path::PathBuf;

use nb_model::prelude::*;
use nb_store::memory::{MemStore, Table};
use nb_store::server::{Event, StoreServer};
use nb_store::*;
use proptest::prelude::*;

fn tmp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nb-store-tests-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
    }
    p
}

const WS: Uuid = Uuid(0xAAAA);

fn org(id: u128, kind: OrganizerKind, parent: Option<u128>, order: f64) -> Organizer {
    Organizer {
        id: Uuid(id),
        kind,
        title: format!("org {id}"),
        parent: parent.map(Uuid),
        workspace: WS,
        color: (kind == OrganizerKind::Subject).then(|| "#ff8800".into()),
        emoji: (kind == OrganizerKind::Subject).then(|| "📚".into()),
        locked: kind == OrganizerKind::Subject,
        sibling_order: order,
        updated_at: 1,
    }
}

fn note_ops(id: NoteId, site: u16, n: usize) -> (Note, Vec<Op>) {
    let mut note = Note::new(NoteHeader { note_id: id, created_at: 5, ..Default::default() }, SiteId(site));
    note.set_time(1_000);
    let p = note.append_page();
    let b = note.create_text_block(p, Point::default());
    for i in 0..n {
        note.set_time(1_000 + i as i64);
        note.insert_text(b, i, "x");
    }
    let ops = note.take_outgoing(usize::MAX);
    (note, ops)
}

/// Suite commune à tous les backends.
fn exercise(s: &mut dyn Store) {
    // Bibliothèque.
    s.set_library_state(&LibraryState { private_workspace: Some(WS), sequence_id: 7, device_id: Some(Uuid(3)), ..Default::default() }).unwrap();
    assert_eq!(s.library_state().unwrap().sequence_id, 7);
    s.put_workspace(&Workspace { id: WS, kind: WorkspaceKind::Private, name: "Perso".into(), updated_at: 1 }).unwrap();
    s.put_workspace(&Workspace { id: Uuid(0xBBBB), kind: WorkspaceKind::SharedWithMe, name: "Partagées".into(), updated_at: 1 }).unwrap();
    assert_eq!(s.workspaces().unwrap().len(), 2);
    s.delete_workspace(Uuid(0xBBBB)).unwrap();
    assert_eq!(s.workspaces().unwrap().len(), 1);
    s.put_organizer(&org(1, OrganizerKind::Subject, None, 1000.0)).unwrap();
    s.put_organizer(&org(2, OrganizerKind::Folder, Some(1), 500.0)).unwrap();
    s.put_organizer(&org(3, OrganizerKind::Divider, None, 500.0)).unwrap();
    s.put_organizer(&org(4, OrganizerKind::Folder, Some(2), 0.0)).unwrap();
    let o: Vec<u128> = s.organizers(Some(WS)).unwrap().iter().map(|o| o.id.0).collect();
    assert_eq!(o, vec![3, 1, 2, 4]);
    assert!(s.organizer(Uuid(1)).unwrap().unwrap().locked);

    // Notes : filtres, tri, favoris, corbeille, récents.
    for (i, title) in ["Zèbre", "abeille", "Été", "biologie"].iter().enumerate() {
        let mut n = NoteSummary::new(Uuid(100 + i as u128), WS, *title, 10 + i as i64);
        n.organizer = if i % 2 == 0 { Some(Uuid(2)) } else { None };
        n.has_recordings = i == 3;
        n.preview = format!("contenu {i} ÉTUDE");
        s.put_note(&n).unwrap();
    }
    let titles = |v: Vec<NoteSummary>| v.into_iter().map(|n| n.title).collect::<Vec<_>>();
    let by_title = NoteSort { key: SortKey::Title, ascending: true };
    assert_eq!(titles(s.list_notes(&NoteFilter::default(), by_title).unwrap()), vec!["abeille", "biologie", "Zèbre", "Été"]);
    assert_eq!(titles(s.list_notes(&NoteFilter::default(), NoteSort::default()).unwrap()), vec!["biologie", "Été", "abeille", "Zèbre"]);
    assert_eq!(s.list_notes(&NoteFilter { organizer: Some(Some(Uuid(2))), ..Default::default() }, by_title).unwrap().len(), 2);
    assert_eq!(s.list_notes(&NoteFilter { organizer: Some(None), ..Default::default() }, by_title).unwrap().len(), 2);
    assert_eq!(s.list_notes(&NoteFilter { with_recordings: true, ..Default::default() }, by_title).unwrap().len(), 1);
    assert_eq!(titles(s.list_notes(&NoteFilter { text: Some("été".into()), ..Default::default() }, by_title).unwrap()), vec!["Été"]);
    assert_eq!(s.list_notes(&NoteFilter { text: Some("étude".into()), ..Default::default() }, by_title).unwrap().len(), 4);
    assert_eq!(s.list_notes(&NoteFilter { limit: Some(1), ..Default::default() }, by_title).unwrap().len(), 1);
    s.set_favorite(Uuid(101), true).unwrap();
    assert_eq!(titles(s.list_notes(&NoteFilter { favorites_only: true, ..Default::default() }, by_title).unwrap()), vec!["abeille"]);
    s.touch_opened(Uuid(102), 50).unwrap();
    s.touch_opened(Uuid(100), 60).unwrap();
    assert_eq!(titles(s.recents(10).unwrap()), vec!["Zèbre", "Été"]);
    s.trash_note(Uuid(100), 70).unwrap();
    s.trash_note(Uuid(103), 90).unwrap();
    assert_eq!(s.list_notes(&NoteFilter::default(), by_title).unwrap().len(), 2);
    assert_eq!(s.list_notes(&NoteFilter { trash: TrashFilter::Trashed, ..Default::default() }, by_title).unwrap().len(), 2);
    s.restore_note(Uuid(103), 95).unwrap();
    assert_eq!(s.empty_trash(80).unwrap(), 1);
    assert!(s.note(Uuid(100)).unwrap().is_none());
    assert!(s.set_favorite(Uuid(100), true).is_err());

    // Suppression d'un organiseur : enfants et notes remontent.
    s.delete_organizer(Uuid(2), 99).unwrap();
    assert_eq!(s.organizer(Uuid(4)).unwrap().unwrap().parent, Some(Uuid(1)));
    assert_eq!(s.note(Uuid(102)).unwrap().unwrap().organizer, Some(Uuid(1)));

    // Journal : ajout atomique, doublons, ouverture, envoi, neutralisation.
    let id = Uuid(500);
    s.put_note(&NoteSummary::new(id, WS, "journal", 5)).unwrap();
    let (note, ops) = note_ops(id, 1, 30);
    assert_eq!(s.append_ops(id, &ops[..10], UploadState::Pending).unwrap(), 10);
    assert_eq!(s.append_ops(id, &ops, UploadState::Pending).unwrap(), ops.len() - 10);
    assert_eq!(s.append_ops(id, &ops, UploadState::Pending).unwrap(), 0);
    let opened = s.open_note(id, SiteId(1)).unwrap();
    assert_eq!(opened.state(), note.state());
    assert_eq!(s.pending_ops(id).unwrap().len(), ops.len());
    let receipts: Vec<OpReceipt> = ops[..5].iter().enumerate().map(|(i, o)| OpReceipt { id: o.id, server_seq: Some(i as u64 + 1), server_time: Some(9_000) }).collect();
    s.mark_uploaded(id, &receipts).unwrap();
    assert_eq!(s.pending_ops(id).unwrap().len(), ops.len() - 5);
    let stored = s.ops_after(id, 0).unwrap();
    assert_eq!(stored[0].server_seq, Some(1));
    assert_eq!(stored[0].op.server_time, Some(9_000));
    assert_eq!(stored[0].upload, UploadState::Uploaded);
    let last = ops.last().unwrap().id;
    s.neutralize_op(id, last).unwrap();
    let reopened = s.open_note(id, SiteId(1)).unwrap();
    assert_eq!(text_of(&reopened).chars().count(), 29);

    // Compaction : instantané + queue, élagage des ops confirmées.
    let small = CompactionPolicy { max_tail_ops: 10, max_tail_bytes: u64::MAX, keep_snapshots: 2 };
    assert!(s.compact_note(id, &reopened, 2_000, small).unwrap());
    let snap = s.latest_snapshot(id).unwrap().unwrap();
    assert_eq!(snap.covered, stored.last().unwrap().local_seq);
    assert!(!s.compact_note(id, &reopened, 2_001, small).unwrap(), "rien de nouveau");
    let mut more = reopened.clone();
    let b = more.state().live_entities().find(|e| more.state().text(e.id).is_some()).unwrap().id;
    for i in 0..12 {
        more.insert_text(b, i, "y");
    }
    s.append_ops(id, &more.take_outgoing(usize::MAX), UploadState::Pending).unwrap();
    let after = s.open_note(id, SiteId(1)).unwrap();
    assert_eq!(after.state(), more.state());
    assert!(s.compact_note(id, &after, 3_000, small).unwrap());
    assert_eq!(s.prune_ops(id, s.latest_snapshot(id).unwrap().unwrap().covered, i64::MAX).unwrap(), 6, "5 confirmées + 1 neutralisée");
    assert_eq!(s.open_note(id, SiteId(1)).unwrap().state(), more.state());

    // Assets (dédoublonnés), vignettes (plus récente gagne).
    let h = s.put_asset(b"pdf bytes", "application/pdf").unwrap();
    assert_eq!(s.put_asset(b"pdf bytes", "application/pdf").unwrap(), h);
    assert_eq!(h, sha512(b"pdf bytes"));
    assert_eq!(s.asset(&h).unwrap().unwrap(), b"pdf bytes");
    assert_eq!(s.pending_assets().unwrap().len(), 1);
    s.set_asset_upload(&h, UploadState::Uploaded).unwrap();
    assert!(s.pending_assets().unwrap().is_empty());
    assert_eq!(s.asset_info(&h).unwrap().unwrap().size, 9);
    let th = |ts: u32, png: &[u8]| Thumbnail { note: id, site: SiteId(1), timestamp: ts, png: png.to_vec(), upload: UploadState::Pending };
    assert!(s.put_thumbnail(&th(10, b"a")).unwrap());
    assert!(!s.put_thumbnail(&th(5, b"old")).unwrap());
    assert!(s.put_thumbnail(&th(12, b"b")).unwrap());
    assert_eq!(s.thumbnail(id).unwrap().unwrap().png, b"b");
    assert_eq!(s.pending_thumbnails().unwrap(), vec![id]);
    s.set_thumbnail_upload(id, UploadState::Uploaded).unwrap();
    assert!(s.pending_thumbnails().unwrap().is_empty());

    // Audio : segments ordonnés, flux prêts.
    let st = AudioStream { id: Uuid(77), note: id, start_time: 1_000, last_update: 1_000, mime: "audio/mp4".into(), total_ms: 0 };
    s.create_audio_stream(&st).unwrap();
    s.append_audio_segment(Uuid(77), Uuid(2), 3_000, b"CD", 1_000).unwrap();
    s.append_audio_segment(Uuid(77), Uuid(1), 2_000, b"AB", 1_000).unwrap();
    assert_eq!(s.audio_data(Uuid(77)).unwrap(), b"ABCD");
    assert_eq!(s.audio_streams(Some(id)).unwrap()[0].total_ms, 2_000);
    assert!(s.ready_audio_streams(10_000, 30_000).unwrap().is_empty());
    assert_eq!(s.ready_audio_streams(40_000, 30_000).unwrap().len(), 1);
    assert!(s.append_audio_segment(Uuid(78), Uuid(3), 1, b"", 0).is_err());

    // Mutations, réglages, recherches récentes.
    for (k, t) in [(3u128, 30), (1, 10), (2, 20)] {
        s.enqueue_mutation(&Mutation { key: Uuid(k), timestamp: t, kind: "modifyNote".into(), payload: vec![k as u8] }).unwrap();
    }
    s.enqueue_mutation(&Mutation { key: Uuid(1), timestamp: 99, kind: "dup".into(), payload: vec![] }).unwrap();
    assert_eq!(s.pending_mutations().unwrap().iter().map(|m| m.key.0).collect::<Vec<_>>(), vec![1, 2, 3]);
    s.remove_mutations(&[Uuid(1), Uuid(3)]).unwrap();
    assert_eq!(s.pending_mutations().unwrap().len(), 1);
    // Références d'assets relevées dans les ops écrites (locales ou distantes) ; tranches.
    {
        let img = s.put_asset(b"\x89PNG fake image bytes", "image/png").unwrap();
        let mut n = Note::new(NoteHeader::default(), SiteId(9));
        let p = n.append_page();
        let meta = AssetMeta { hash: img, file_name: "a.png".into(), mime_type: "image/png".into(), file_size: 22 };
        n.create_block(p, Point::default(), BlockProps { kind: BlockKind::Image, image: Some(ImageAsset { meta: meta.clone(), pixel_size: Size::new(1.0, 1.0) }), ..Default::default() }, None);
        let ops = n.take_outgoing(usize::MAX);
        s.append_ops(Uuid(900), &ops, UploadState::Uploaded).unwrap();
        assert_eq!(s.asset_refs(Uuid(900)).unwrap(), vec![meta]);
        assert_eq!(s.notes_for_asset(&img).unwrap(), vec![Uuid(900)]);
        assert_eq!(s.asset_range(&img, 5, 4).unwrap().unwrap(), b"fake");
        assert_eq!(s.asset_range(&img, 19, 100).unwrap().unwrap(), b"es");
    }
    s.set_setting("theme", b"dark").unwrap();
    assert_eq!(s.setting("theme").unwrap().unwrap(), b"dark");
    assert!(s.setting("absent").unwrap().is_none());
    s.set_setting("search/doc/b", b"2").unwrap();
    s.set_setting("search/doc/a", b"1").unwrap();
    s.set_setting("search/docs", b"x").unwrap();
    assert_eq!(s.settings_with_prefix("search/doc/").unwrap(), vec![("search/doc/a".into(), b"1".to_vec()), ("search/doc/b".into(), b"2".to_vec())]);
    s.delete_setting("search/doc/a").unwrap();
    assert_eq!(s.settings_with_prefix("search/doc/").unwrap().len(), 1);
    // Journal de révisions (étude).
    {
        use nb_model::study::{Rating, Review, Scheduler, SchedulerConfig};
        let c1 = nb_model::ids::OpId::new(SiteId(1), 1);
        let c2 = nb_model::ids::OpId::new(SiteId(1), 2);
        let n = Uuid(77);
        s.append_review(n, &Review { card: c1, at_ms: 1_000, rating: Rating::Good }).unwrap();
        s.append_review(n, &Review { card: c2, at_ms: 2_000, rating: Rating::Again }).unwrap();
        s.append_review(n, &Review { card: c1, at_ms: 700_000, rating: Rating::Good }).unwrap();
        let revs = s.reviews(n).unwrap();
        assert_eq!(revs.len(), 3);
        let sch = Scheduler::replay(SchedulerConfig::default(), &revs);
        assert_eq!(sch.get(c1).reps, 2);
        assert_eq!(s.reset_reviews(n, Some(&[c2])).unwrap(), 1);
        assert_eq!(s.reviews(n).unwrap().len(), 2);
        assert_eq!(s.reset_reviews(n, None).unwrap(), 2);
        assert!(s.reviews(n).unwrap().is_empty());
    }
    for i in 0..25 {
        s.add_recent_search(&format!("requête {i}"), i).unwrap();
    }
    s.add_recent_search("REQUÊTE 3", 100).unwrap();
    let r = s.recent_searches(30).unwrap();
    assert_eq!(r.len(), 20);
    assert_eq!(r[0], "REQUÊTE 3");
    s.clear_recent_searches().unwrap();
    assert!(s.recent_searches(5).unwrap().is_empty());

    // Purge d'une note : tout ce qui s'y rattache disparaît.
    s.purge_note(id).unwrap();
    assert!(s.ops_after(id, 0).unwrap().is_empty());
    assert!(s.latest_snapshot(id).unwrap().is_none());
    assert!(s.thumbnail(id).unwrap().is_none());
    assert!(s.audio_streams(Some(id)).unwrap().is_empty());
    assert!(s.asset(&h).unwrap().is_some(), "assets partagés conservés");
}

fn text_of(n: &Note) -> String {
    let s = n.state();
    s.live_entities().filter_map(|e| s.text(e.id)).map(|t| t.plain_text()).collect()
}

#[test]
fn sqlite_in_memory() {
    exercise(&mut SqliteStore::open_in_memory().unwrap());
}

#[test]
fn sqlite_file_wal_and_reopen() {
    let p = tmp("suite.db");
    {
        let mut s = SqliteStore::open(&p).unwrap();
        exercise(&mut s);
        assert!(s.integrity_check().unwrap());
    }
    let s = SqliteStore::open(&p).unwrap();
    assert_eq!(s.schema_version().unwrap(), sqlite::SCHEMA_VERSION);
    assert_eq!(s.library_state().unwrap().sequence_id, 7);
    let conn = rusqlite_mode(&p);
    assert_eq!(conn, "wal");
}

fn rusqlite_mode(p: &PathBuf) -> String {
    // Lecture du mode de journal sans dépendre de rusqlite dans les tests : en-tête du fichier
    // (octets 18–19 = 2 en mode WAL).
    let b = std::fs::read(p).unwrap();
    if b.len() > 19 && b[18] == 2 && b[19] == 2 {
        "wal".into()
    } else {
        "autre".into()
    }
}

#[test]
fn memory_store_and_reload_from_records() {
    let mut s = MemStore::new();
    exercise(&mut s);
    let records = s.records().unwrap();
    assert!(records.iter().any(|c| c.table == Table::Op || c.table == Table::Asset));
    let reloaded = MemStore::from_records(records.into_iter().map(|c| (c.table, c.key, c.value.unwrap()))).unwrap();
    assert_eq!(reloaded.library_state().unwrap(), s.library_state().unwrap());
    assert_eq!(reloaded.list_notes(&NoteFilter { trash: TrashFilter::All, ..Default::default() }, NoteSort::default()).unwrap(), s.list_notes(&NoteFilter { trash: TrashFilter::All, ..Default::default() }, NoteSort::default()).unwrap());
    // Journal incrémental : rejouer les changements sur une copie donne la même base.
    let mut a = MemStore::new();
    let mut persisted = std::collections::BTreeMap::new();
    let (_, ops) = note_ops(Uuid(1), 1, 5);
    a.append_ops(Uuid(1), &ops, UploadState::Pending).unwrap();
    a.put_note(&NoteSummary::new(Uuid(1), WS, "x", 0)).unwrap();
    for c in a.take_changes().unwrap() {
        persisted.insert((c.table, c.key), c.value);
    }
    a.purge_note(Uuid(1)).unwrap();
    for c in a.take_changes().unwrap() {
        persisted.insert((c.table, c.key), c.value);
    }
    assert!(a.take_changes().unwrap().is_empty());
    let b = MemStore::from_records(persisted.into_iter().filter_map(|((t, k), v)| v.map(|v| (t, k, v)))).unwrap();
    assert!(b.note(Uuid(1)).unwrap().is_none());
    assert!(b.ops_after(Uuid(1), 0).unwrap().is_empty());
}

#[test]
fn migrations_refuse_newer_schema() {
    let p = tmp("newer.db");
    drop(SqliteStore::open(&p).unwrap());
    // Simule une base écrite par une version future.
    {
        let s = SqliteStore::open(&p).unwrap();
        drop(s);
        let c = std::process::Command::new("sqlite3").arg(&p).arg("PRAGMA user_version = 99;").status();
        if !c.map(|s| s.success()).unwrap_or(false) {
            eprintln!("sqlite3 absent : contrôle de version future ignoré");
            return;
        }
    }
    assert!(matches!(SqliteStore::open(&p), Err(StoreError::TooNew { found: 99, .. })));
}

#[derive(Clone, Debug)]
enum Act {
    PutNote(u8, u8, bool),
    Trash(u8, i64),
    Restore(u8),
    Fav(u8, bool),
    Open(u8, i64),
    Purge(u8),
    PutOrg(u8, Option<u8>, i16),
    DelOrg(u8),
    Asset(u8),
    Search(u8, i64),
    Mutation(u8, i64),
    Thumb(u8, u32),
}

fn act() -> impl Strategy<Value = Act> {
    prop_oneof![
        (0u8..12, 0u8..4, any::<bool>()).prop_map(|(a, b, c)| Act::PutNote(a, b, c)),
        (0u8..12, 0i64..100).prop_map(|(a, t)| Act::Trash(a, t)),
        (0u8..12).prop_map(Act::Restore),
        (0u8..12, any::<bool>()).prop_map(|(a, b)| Act::Fav(a, b)),
        (0u8..12, 0i64..100).prop_map(|(a, t)| Act::Open(a, t)),
        (0u8..12).prop_map(Act::Purge),
        (0u8..4, prop::option::of(0u8..4), -5i16..5).prop_map(|(a, p, o)| Act::PutOrg(a, p, o)),
        (0u8..4).prop_map(Act::DelOrg),
        (0u8..6).prop_map(Act::Asset),
        (0u8..30, 0i64..50).prop_map(|(q, t)| Act::Search(q, t)),
        (0u8..10, 0i64..20).prop_map(|(k, t)| Act::Mutation(k, t)),
        (0u8..12, 0u32..10).prop_map(|(n, t)| Act::Thumb(n, t)),
    ]
}

fn apply(s: &mut dyn Store, a: &Act) -> String {
    let nid = |n: u8| Uuid(1000 + n as u128);
    let r: Result<String> = (|| -> Result<String> {
        Ok(match a {
            Act::PutNote(n, o, fav) => {
                let mut x = NoteSummary::new(nid(*n), WS, format!("Note {}", (*n as char as u32 * 7) % 13), *n as i64);
                x.organizer = (*o > 0).then_some(Uuid(*o as u128));
                x.favorite = *fav;
                s.put_note(&x).map(|_| String::new())?
            }
            Act::Trash(n, t) => format!("{:?}", s.trash_note(nid(*n), *t).is_ok()),
            Act::Restore(n) => format!("{:?}", s.restore_note(nid(*n), 1).is_ok()),
            Act::Fav(n, f) => format!("{:?}", s.set_favorite(nid(*n), *f).is_ok()),
            Act::Open(n, t) => format!("{:?}", s.touch_opened(nid(*n), *t).is_ok()),
            Act::Purge(n) => s.purge_note(nid(*n)).map(|_| String::new())?,
            Act::PutOrg(i, p, o) => s.put_organizer(&org(*i as u128 + 1, OrganizerKind::Folder, p.map(|p| p as u128 + 1), *o as f64)).map(|_| String::new())?,
            Act::DelOrg(i) => s.delete_organizer(Uuid(*i as u128 + 1), 5).map(|_| String::new())?,
            Act::Asset(i) => format!("{}", s.put_asset(&[*i; 3], "x/y")?),
            Act::Search(q, t) => s.add_recent_search(&format!("Q{}", q % 25), *t).map(|_| String::new())?,
            Act::Mutation(k, t) => s.enqueue_mutation(&Mutation { key: Uuid(*k as u128), timestamp: *t, kind: "k".into(), payload: vec![] }).map(|_| String::new())?,
            Act::Thumb(n, t) => format!("{:?}", s.put_thumbnail(&Thumbnail { note: nid(*n), site: SiteId(1), timestamp: *t, png: vec![*t as u8], upload: UploadState::Pending })?),
        })
    })();
    r.unwrap_or_else(|e| format!("erreur {e}"))
}

fn observe(s: &dyn Store) -> String {
    let all = NoteFilter { trash: TrashFilter::All, ..Default::default() };
    let mut out = String::new();
    for sort in [NoteSort { key: SortKey::Title, ascending: true }, NoteSort::default(), NoteSort { key: SortKey::LastOpened, ascending: false }] {
        out += &format!("{:?}\n", s.list_notes(&all, sort).unwrap());
    }
    out += &format!("{:?}\n", s.list_notes(&NoteFilter { favorites_only: true, ..Default::default() }, NoteSort::default()).unwrap());
    out += &format!("{:?}\n", s.recents(5).unwrap());
    out += &format!("{:?}\n", s.organizers(None).unwrap());
    out += &format!("{:?}\n", s.pending_assets().unwrap());
    out += &format!("{:?}\n", s.recent_searches(50).unwrap());
    out += &format!("{:?}\n", s.pending_mutations().unwrap());
    out += &format!("{:?}\n", s.pending_thumbnails().unwrap());
    out
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, ..ProptestConfig::default() })]

    /// SQLite et le backend mémoire (utilisé sur le web) ont exactement la même sémantique.
    #[test]
    fn sqlite_and_memory_agree(acts in prop::collection::vec(act(), 1..60)) {
        let mut a = SqliteStore::open_in_memory().unwrap();
        let mut b = MemStore::new();
        for x in &acts {
            prop_assert_eq!(apply(&mut a, x), apply(&mut b, x));
        }
        prop_assert_eq!(observe(&a), observe(&b));
        let reloaded = MemStore::from_records(b.records().unwrap().into_iter().map(|c| (c.table, c.key, c.value.unwrap()))).unwrap();
        prop_assert_eq!(observe(&reloaded), observe(&b));
    }
}

#[test]
fn single_writer_server_broadcasts_between_windows() {
    let server = StoreServer::spawn(SqliteStore::open_in_memory().unwrap());
    let w1 = server.client();
    let w2 = server.client();
    let id = Uuid(42);
    w1.call(move |s| s.put_note(&NoteSummary::new(id, WS, "partagée", 0))).unwrap();
    let (note, ops) = note_ops(id, 1, 20);
    // Deux fenêtres écrivent en parallèle : les écritures sont sérialisées.
    let half = ops.len() / 2;
    let (a, b) = (ops[..half].to_vec(), ops[half..].to_vec());
    let t = std::thread::spawn(move || {
        let n = w2.append_ops(id, b).unwrap();
        (w2, n)
    });
    let n1 = w1.append_ops(id, a).unwrap();
    let (w2, n2) = t.join().unwrap();
    assert_eq!(n1 + n2, ops.len());
    // Chaque fenêtre reçoit les ops de l'autre, pas les siennes.
    let e2 = w2.events().recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    assert!(matches!(e2, Event::OpsAppended { ref ops, .. } if ops.len() == half));
    let e1 = w1.events().recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    assert!(matches!(e1, Event::OpsAppended { ref ops, .. } if ops.len() == ops.len()));
    assert!(w1.events().try_recv().is_err());
    let opened = w1.call(move |s| s.open_note(id, SiteId(1))).unwrap();
    assert_eq!(opened.state(), note.state());
    w2.publish(Event::LibraryChanged);
    assert_eq!(w1.events().recv_timeout(std::time::Duration::from_secs(5)).unwrap(), Event::LibraryChanged);
    drop(w2);
    server.shutdown();
}

const CHILD_ENV: &str = "NB_STORE_CRASH_CHILD";
const BATCH: usize = 50;

/// Processus enfant du test d'arrêt brutal : écrit des lots d'ops sans fin.
#[test]
fn crash_child() {
    let Ok(path) = std::env::var(CHILD_ENV) else { return };
    let mut s = SqliteStore::open(&path).unwrap();
    let id = Uuid(7);
    s.put_note(&NoteSummary::new(id, WS, "crash", 0)).unwrap();
    let mut note = Note::new(NoteHeader { note_id: id, ..Default::default() }, SiteId(1));
    let p = note.append_page();
    let b = note.create_text_block(p, Point::default());
    let mut i = 0usize;
    loop {
        for _ in 0..BATCH - if i == 0 { 2 } else { 0 } {
            note.insert_text(b, 0, "k");
        }
        s.append_ops(id, &note.take_outgoing(usize::MAX), UploadState::Pending).unwrap();
        let mut sum = s.note(id).unwrap().unwrap();
        sum.updated_at = i as i64;
        s.put_note(&sum).unwrap();
        i += 1;
        println!("lot {i}");
    }
}

#[test]
fn kill_during_writes_leaves_consistent_database() {
    use std::io::BufRead;
    let p = tmp("crash.db");
    let exe = std::env::current_exe().unwrap();
    let mut child = std::process::Command::new(exe)
        .args(["--exact", "crash_child", "--nocapture", "--test-threads=1"])
        .env(CHILD_ENV, &p)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let out = child.stdout.take().unwrap();
    let mut seen = 0usize;
    for line in std::io::BufReader::new(out).lines() {
        let line = line.unwrap();
        if let Some(n) = line.strip_prefix("lot ") {
            seen = n.trim().parse().unwrap();
            if seen >= 40 {
                break;
            }
        }
    }
    // Arrêt brutal (SIGKILL) au milieu des écritures.
    child.kill().unwrap();
    child.wait().unwrap();
    let s = SqliteStore::open(&p).unwrap();
    assert!(s.integrity_check().unwrap());
    let ops = s.ops_after(Uuid(7), 0).unwrap();
    assert_eq!(ops.len() % BATCH, 0, "un lot n'est jamais écrit à moitié");
    assert!(ops.len() >= seen * BATCH, "tout lot annoncé est durable");
    let note = s.open_note(Uuid(7), SiteId(1)).unwrap();
    assert_eq!(note.log().len(), ops.len());
    assert_eq!(note.pending_len(), 0);
}
