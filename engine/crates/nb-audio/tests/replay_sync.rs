//! Relecture synchronisée sur des notes synthétiques : horloge audio par op, état visible à un
//! instant de lecture, tracé progressif, toucher → saut, montage (rogner/scinder) et frise.

use nb_audio::edit;
use nb_audio::replay::{ExactReplay, ReplayController, ReplayIndex, ReplayMode, Reveal};
use nb_audio::timeline::{RecordingInfo, Timeline};
use nb_model::entities::{InkProps, PlacementProps, RecordingProps};
use nb_model::ids::{EntityId, PageId, SiteId};
use nb_model::note::{Note, NoteHeader};
use nb_model::op::Payload;
use nb_model::path::{encode, PathElement, Segment};
use nb_model::values::{AssetMeta, Point, RecordingSegment};

const T0: i64 = 1_700_000_000_000;

fn stroke(note: &mut Note, page: PageId, at_clock: Option<i64>, wall: i64, duration: u32) -> EntityId {
    note.set_time(wall);
    note.set_audio_time(at_clock);
    let path = encode(&[
        PathElement { segment: Segment::MoveTo(Point::new(0.0, 0.0)), attrs: None },
        PathElement { segment: Segment::LineTo(Point::new(100.0, 0.0)), attrs: None },
    ]);
    let props = InkProps { path, audio_duration: Some(duration), ..InkProps::default() };
    note.commit(Payload::CreateInk { placement: PlacementProps { page, ..PlacementProps::default() }, props: Box::new(props) })
}

fn recording(note: &mut Note, start: i64, dur: i64, wall: i64, segments: Vec<RecordingSegment>) -> EntityId {
    note.set_time(wall);
    note.set_audio_time(None);
    note.commit(Payload::CreateRecording(Box::new(RecordingProps {
        asset: AssetMeta { file_name: "dowze-note-rec-x.ogg".into(), ..AssetMeta::default() },
        start_time: start,
        end_time: start + dur,
        name: String::new(),
        segments,
        z: None,
    })))
}

/// Note : un enregistrement de 60 s commencé à T0, avec une pause entre 20 s et (mur) 50 s.
/// Traits à 5 s, 15 s (pendant la capture), un trait pendant la pause (horloge figée à 20 s),
/// un trait à 40 s audio, et un trait écrit avant tout enregistrement (sans temps audio).
struct Fixture {
    note: Note,
    before: EntityId,
    a: EntityId,
    b: EntityId,
    paused: EntityId,
    c: EntityId,
    rec: EntityId,
}

fn fixture() -> Fixture {
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    note.set_time(T0 - 60_000);
    let page = note.append_page();
    let before = stroke(&mut note, page, None, T0 - 30_000, 300);
    let a = stroke(&mut note, page, Some(T0 + 5_000), T0 + 5_000, 800);
    let b = stroke(&mut note, page, Some(T0 + 15_000), T0 + 15_000, 400);
    let paused = stroke(&mut note, page, Some(T0 + 20_000), T0 + 35_000, 0);
    let c = stroke(&mut note, page, Some(T0 + 40_000), T0 + 70_000, 1000);
    let rec = recording(&mut note, T0, 60_000, T0 + 90_000, vec![RecordingSegment { start_ms: 0, end_ms: 20_000 }, RecordingSegment { start_ms: 20_000, end_ms: 60_000 }]);
    Fixture { note, before, a, b, paused, c, rec }
}

#[test]
fn visible_state_follows_playback_time() {
    let f = fixture();
    let mut rc = ReplayController::from_note(&f.note);
    assert_eq!(rc.timeline().total_ms(), 60_000);
    let frame = rc.update(10_000);
    assert_eq!(frame.clock, Some(T0 + 10_000));
    let idx = rc.index();
    assert_eq!(idx.timing(f.before).unwrap().reveal(T0 + 10_000), Reveal::Past);
    assert_eq!(idx.timing(f.a).unwrap().reveal(T0 + 10_000), Reveal::Past);
    assert_eq!(idx.timing(f.b).unwrap().reveal(T0 + 10_000), Reveal::Future);
    // Tracé progressif : à 15,2 s le trait b (400 ms) est à moitié dessiné.
    let frame = rc.update(15_200);
    assert_eq!(frame.drawing, vec![(f.b, 0.5)]);
    let st = rc.entity_state(f.b);
    assert!(st.highlighted && (st.reveal - 0.5).abs() < 1e-6);
    // Contenu futur atténué ou masqué.
    assert!((rc.entity_state(f.c).opacity - 0.25).abs() < 1e-6);
    rc.set_mode(ReplayMode::Hide);
    assert_eq!(rc.entity_state(f.c).opacity, 0.0);
    // Le trait écrit pendant la pause apparaît à l'instant de la pause (20 s).
    rc.update(19_999);
    assert_eq!(rc.entity_state(f.paused).opacity, 0.0);
    rc.update(20_000);
    assert_eq!(rc.entity_state(f.paused).opacity, 1.0);
    // Entre deux images, seules les entités concernées changent.
    rc.update(39_000);
    let fr = rc.update(40_500);
    assert_eq!(fr.changed, vec![f.c]);
    // Fin de relecture : tout redevient normal.
    rc.stop();
    assert_eq!(rc.entity_state(f.c).opacity, 1.0);
}

#[test]
fn tap_entity_seeks_to_creation_time() {
    let f = fixture();
    let rc = ReplayController::from_note(&f.note);
    assert_eq!(rc.seek_time_for_entity(f.a), Some(5_000));
    assert_eq!(rc.seek_time_for_entity(f.b), Some(15_000));
    assert_eq!(rc.seek_time_for_entity(f.paused), Some(20_000));
    assert_eq!(rc.seek_time_for_entity(f.c), Some(40_000));
    // Écrit hors de tout enregistrement : pas de saut.
    assert_eq!(rc.seek_time_for_entity(f.before), None);
    // Réciproque : l'horloge à ce temps de lecture est bien l'instant de création.
    for (id, t) in [(f.a, 5_000u64), (f.c, 40_000)] {
        assert_eq!(rc.timeline().clock_at(t), Some(rc.index().timing(id).unwrap().start));
    }
}

#[test]
fn text_chars_revealed_per_op() {
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    note.set_time(T0 - 1_000);
    let page = note.append_page();
    note.set_audio_time(Some(T0 + 1_000));
    let block = note.create_text_block(page, Point::new(10.0, 10.0));
    note.insert_text(block, 0, "Bon");
    note.set_audio_time(Some(T0 + 3_000));
    note.insert_text(block, 3, "jour");
    recording(&mut note, T0, 10_000, T0 + 20_000, vec![]);
    let idx = ReplayIndex::build(&note);
    let text = note.state().text(block).unwrap();
    let mask = idx.char_mask(text, T0 + 2_000);
    assert_eq!(mask, vec![true, true, true, false, false, false, false]);
    let rc = ReplayController::from_note(&note);
    let fourth = text.chars.nth(3).unwrap();
    assert_eq!(rc.seek_time_for_char(fourth), Some(3_000));
}

#[test]
fn exact_state_is_cached_between_ops() {
    let f = fixture();
    let mut ex = ExactReplay::new(&f.note);
    let n1 = ex.state_at(&f.note, T0 + 10_000).unwrap().live_entities().count();
    let n2 = ex.state_at(&f.note, T0 + 10_500).unwrap().live_entities().count();
    assert_eq!(n1, n2);
    // before + a (le reste n'existe pas encore ; l'enregistrement est créé à l'arrêt).
    assert_eq!(n1, 2);
    let n3 = ex.state_at(&f.note, T0 + 45_000).unwrap().live_entities().count();
    assert_eq!(n3, 5);
}

#[test]
fn trim_and_split_keep_ink_sync() {
    let mut f = fixture();
    let rec = RecordingInfo::list(f.note.state()).remove(0);
    assert_eq!(rec.id, f.rec);
    // Rogner : garder 10 s → 50 s de l'extrait.
    let op = edit::trim(&rec, 10_000, 50_000).unwrap();
    f.note.set_time(T0 + 100_000);
    f.note.commit(op);
    let tl = Timeline::from_state(f.note.state());
    assert_eq!(tl.total_ms(), 40_000);
    let rc = ReplayController::from_note(&f.note);
    // Trait à 15 s audio → 5 s de lecture ; trait à 5 s (coupé) → début.
    assert_eq!(rc.seek_time_for_entity(f.b), Some(5_000));
    assert_eq!(rc.seek_time_for_entity(f.a), Some(0));
    // Scinder à 20 s d'extrait : deux enregistrements, même asset, synchro intacte.
    let rec = RecordingInfo::list(f.note.state()).remove(0);
    f.note.commit_group(edit::split(&rec, 20_000, "Partie 2").unwrap());
    let list = RecordingInfo::list(f.note.state());
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].duration_ms() + list[1].duration_ms(), 40_000);
    assert_eq!(list[1].name, "Partie 2");
    let rc = ReplayController::from_note(&f.note);
    assert_eq!(rc.seek_time_for_entity(f.c), Some(30_000));
    // Fusionner les deux morceaux du même asset : ops directes, durée inchangée.
    match edit::plan_merge(&list, edit::looks_imported).unwrap() {
        edit::MergePlan::Segments(ops) => f.note.commit_group(ops),
        other => panic!("{other:?}"),
    };
    let list = RecordingInfo::list(f.note.state());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].duration_ms(), 40_000);
    // Renommer, supprimer.
    f.note.commit(edit::rename(list[0].id, "Cours 3"));
    assert_eq!(RecordingInfo::list(f.note.state())[0].name, "Cours 3");
    f.note.commit(edit::delete(&[list[0].id]));
    assert!(Timeline::from_state(f.note.state()).is_empty());
}

#[test]
fn merge_refuses_imported_audio() {
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    note.set_time(T0);
    let a = recording(&mut note, T0, 5_000, T0 + 5_000, vec![]);
    note.set_time(T0 + 10_000);
    let b = note.commit(Payload::CreateRecording(Box::new(RecordingProps {
        asset: AssetMeta { file_name: "memo vocal.m4a".into(), ..AssetMeta::default() },
        start_time: T0 + 10_000,
        end_time: T0 + 20_000,
        ..RecordingProps::default()
    })));
    let list = RecordingInfo::list(note.state());
    assert_eq!(list.iter().map(|r| r.id).collect::<Vec<_>>(), vec![a, b]);
    assert!(edit::plan_merge(&list, edit::looks_imported).is_err());
}
