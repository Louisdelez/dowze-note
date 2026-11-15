//! Lecture (frise de plusieurs enregistrements, vitesse, sauts), récupération après plantage sur
//! disque, fusion avec nouvel audio et export.

use std::collections::HashMap;
use std::io::Write;

use nb_audio::decode::{AudioReader, FormatHint};
use nb_audio::edit::{self, ExportFormat, MergePlan};
use nb_audio::ogg::MIME_OGG_OPUS;
use nb_audio::pcm::{sine, synthetic_voice_range};
use nb_audio::player::{AudioOpener, PlaybackEngine};
use nb_audio::session::{asset_meta, MemoryStream, RecordingSession, StreamStorage};
use nb_audio::store::FileStreamStore;
use nb_audio::timeline::{kept_segments, RecordingInfo, Timeline};
use nb_model::ids::{EntityId, SiteId};
use nb_model::values::RecordingSegment;

const T0: i64 = 1_700_000_000_000;

/// Enregistre `secs` secondes d'une sinusoïde à `freq` et rend (octets, fiche d'enregistrement).
fn make_recording(id: u32, freq: f32, start: i64, secs: usize, kept: Vec<RecordingSegment>) -> (Vec<u8>, RecordingInfo) {
    let mut s = RecordingSession::start(MemoryStream::default(), &format!("r{id}"), "n", start, 48_000).unwrap();
    let pcm = sine(freq, 0.4, 48_000, 48_000 * secs);
    for (i, c) in pcm.chunks(4_800).enumerate() {
        s.push(c, 1, start + i as i64 * 100).unwrap();
    }
    let (fin, store) = s.stop(start + secs as i64 * 1000).unwrap();
    let asset = asset_meta(&store.all, &fin.file_name(), MIME_OGG_OPUS);
    let dur = fin.duration_ms;
    let info = RecordingInfo {
        id: EntityId::new(SiteId(1), id),
        asset,
        start_time: start,
        end_time: start + dur as i64,
        name: String::new(),
        kept: kept_segments(&kept, dur),
        order: id as i64,
    };
    (store.all, info)
}

fn opener(files: HashMap<EntityId, Vec<u8>>) -> Box<dyn AudioOpener> {
    Box::new(move |r: &RecordingInfo| AudioReader::open_bytes(files[&r.id].clone(), &FormatHint::from_mime(MIME_OGG_OPUS)))
}

fn zero_crossings(x: &[f32]) -> usize {
    x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count()
}

#[test]
fn timeline_playback_speed_and_seek() {
    // Enregistrement 1 : 4 s à 300 Hz, rogné à [1 s, 3 s] ; enregistrement 2 : 3 s à 600 Hz.
    let (b1, r1) = make_recording(1, 300.0, T0, 4, vec![RecordingSegment { start_ms: 1000, end_ms: 3000 }]);
    let (b2, r2) = make_recording(2, 600.0, T0 + 60_000, 3, vec![]);
    let files = HashMap::from([(r1.id, b1), (r2.id, b2)]);
    let tl = Timeline::new(vec![r1.clone(), r2.clone()]);
    assert_eq!(tl.total_ms(), 5_000);

    // Vitesse 1 à 44,1 kHz stéréo : 5 s de sortie, 300 Hz puis 600 Hz.
    let mut e = PlaybackEngine::new(tl.clone(), opener(files.clone()), 44_100);
    e.play();
    let mut out = Vec::new();
    let mut buf = vec![0f32; 2 * 441];
    while e.is_playing() {
        let n = e.render(&mut buf, 2);
        out.extend(buf[..n * 2].iter().step_by(2));
    }
    assert!((out.len() as i64 - 220_500).abs() < 2_000, "{} trames", out.len());
    assert!((zero_crossings(&out[4_410..48_510]) as i64 - 300).abs() <= 3);
    assert!((zero_crossings(&out[132_300..176_400]) as i64 - 600).abs() <= 6);
    assert!(e.is_ended());

    // Vitesse 2 : la durée de sortie est divisée par deux, la hauteur reste.
    let mut e = PlaybackEngine::new(tl.clone(), opener(files.clone()), 48_000);
    e.set_speed(2.0);
    e.play();
    let mut out = Vec::new();
    let mut buf = vec![0f32; 960];
    while e.is_playing() {
        let n = e.render(&mut buf, 1);
        out.extend_from_slice(&buf[..n]);
    }
    assert!((out.len() as i64 - 120_000).abs() < 3_000, "{} échantillons", out.len());
    assert!((zero_crossings(&out[4_800..28_800]) as i64 - 150).abs() <= 6, "{}", zero_crossings(&out[4_800..28_800]));

    // Saut, ±10 s, lecture d'un enregistrement de la liste.
    let mut e = PlaybackEngine::new(tl, opener(files), 48_000);
    e.seek_ms(2_500);
    assert_eq!(e.position_ms(), 2_500);
    e.play();
    let mut buf = vec![0f32; 4_800];
    e.render(&mut buf, 1);
    let p = e.position_ms();
    assert!((2_550..=2_650).contains(&p), "{p}");
    assert!((zero_crossings(&buf[480..]) as i64 - 54).abs() <= 3);
    e.skip(-10_000);
    assert_eq!(e.position_ms(), 0);
    e.skip(10_000);
    assert_eq!(e.position_ms(), 5_000);
    assert!(e.play_recording(r2.id));
    assert_eq!(e.position_ms(), 2_000);
}

#[test]
fn crash_on_disk_recovers_up_to_last_second() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStreamStore::new(dir.path()).unwrap();
    let mut s = RecordingSession::start(store.create("crash").unwrap(), "crash", "note-1", T0, 48_000).unwrap();
    // 5,5 s en blocs de 10 ms, avec une pause à 2 s.
    for i in 0..550usize {
        let now = T0 + i as i64 * 10;
        if i == 200 {
            s.pause(now).unwrap();
            s.resume(now).unwrap();
        }
        s.push(&synthetic_voice_range(48_000, i * 480, 480, 0.4), 1, now).unwrap();
    }
    // Plantage : pas d'arrêt ; le processus meurt. On simule en plus une page à moitié écrite.
    std::mem::forget(s);
    let path = store.audio_path("crash");
    std::fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(b"OggS\0\0garbage").unwrap();
    // Flux récent : laissé tel quel (une autre fenêtre l'écrit peut-être).
    assert!(store.ready_streams(T0 + 6_000, &[]).unwrap().is_empty());
    // Plus de 30 s après la dernière mise à jour : réparé et prêt à valider.
    let ready = store.ready_streams(T0 + 60_000, &[]).unwrap();
    assert_eq!(ready.len(), 1);
    let fin = &ready[0];
    assert!(fin.recovered);
    assert_eq!(fin.meta.note_id, "note-1");
    assert!(fin.duration_ms >= 4_900 && fin.duration_ms <= 5_500, "{} ms", fin.duration_ms);
    // Deux prises : [0, 2 s] puis la prise ouverte prolongée jusqu'à la fin récupérée.
    assert_eq!(fin.meta.takes.len(), 2);
    assert_eq!(fin.meta.takes[0], RecordingSegment { start_ms: 0, end_ms: 2_000 });
    assert_eq!(fin.meta.takes[1].end_ms, fin.duration_ms);
    let bytes = store.read_audio("crash").unwrap();
    let pcm = AudioReader::open_bytes(bytes, &FormatHint::from_mime(MIME_OGG_OPUS)).unwrap().read_all().unwrap();
    assert_eq!(pcm.len() as u64, fin.duration_ms * 48 + (pcm.len() as u64 % 48));
    store.remove("crash").unwrap();
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn file_storage_is_incremental() {
    // Chaque seconde touche le disque : la taille du fichier croît pendant la capture.
    let dir = tempfile::tempdir().unwrap();
    let store = FileStreamStore::new(dir.path()).unwrap();
    let mut s = RecordingSession::start(store.create("inc").unwrap(), "inc", "n", T0, 48_000).unwrap();
    let mut sizes = Vec::new();
    for sec in 0..4usize {
        s.push(&synthetic_voice_range(48_000, sec * 48_000, 48_000, 0.4), 1, T0 + sec as i64 * 1000).unwrap();
        sizes.push(std::fs::metadata(store.audio_path("inc")).unwrap().len());
    }
    assert!(sizes.windows(2).filter(|w| w[1] > w[0]).count() >= 2, "{sizes:?}");
    let meta = &store.list().unwrap()[0];
    assert!(!meta.closed && meta.total_ms >= 2_000);
    let (fin, mut file) = s.stop(T0 + 4_000).unwrap();
    file.sync().unwrap();
    assert_eq!(fin.duration_ms, 4_000);
    assert!(store.list().unwrap()[0].closed);
}

#[test]
fn merge_renders_new_asset_and_exports() {
    let (b1, r1) = make_recording(1, 300.0, T0, 2, vec![]);
    let (b2, r2) = make_recording(2, 500.0, T0 + 5_000, 2, vec![RecordingSegment { start_ms: 500, end_ms: 2000 }]);
    let files = HashMap::from([(r1.id, b1.clone()), (r2.id, b2)]);
    let plan = edit::plan_merge(&[r2.clone(), r1.clone()], edit::looks_imported).unwrap();
    let MergePlan::Render(sorted) = plan else { panic!("assets différents : rendu attendu") };
    assert_eq!(sorted[0].id, r1.id);
    let m = edit::render_merge(&sorted, "Fusion", |r| AudioReader::open_bytes(files[&r.id].clone(), &FormatHint::from_mime(MIME_OGG_OPUS))).unwrap();
    // Nouveau fichier : 7 s sur l'horloge (2 s, 3 s de silence, 2 s) ; segments conservés = 3,5 s.
    let mut rd = AudioReader::open_bytes(m.bytes.clone(), &FormatHint::from_mime(MIME_OGG_OPUS)).unwrap();
    assert_eq!(rd.read_all().unwrap().len(), 7 * 48_000);
    let merged = match &m.payloads[0] {
        nb_model::op::Payload::CreateRecording(p) => p.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!((merged.start_time, merged.end_time), (T0, T0 + 7_000));
    assert_eq!(merged.segments, vec![RecordingSegment { start_ms: 0, end_ms: 2_000 }, RecordingSegment { start_ms: 5_500, end_ms: 7_000 }]);
    // L'encre écrite à T0 + 6 s reste au même endroit de la lecture.
    let info = RecordingInfo::from_state(EntityId::new(SiteId(1), 9), &nb_model::entities::RecordingState::new(EntityId::new(SiteId(1), 9), (*merged).clone()), 0);
    let tl = Timeline::new(vec![info.clone()]);
    assert_eq!(tl.seek_time_for_clock(T0 + 6_000), Some(2_500));

    // Export de la partie conservée dans les trois formats ; relecture de chacun.
    for f in [ExportFormat::Wav, ExportFormat::Ogg, ExportFormat::M4a] {
        let mut rd = AudioReader::open_bytes(m.bytes.clone(), &FormatHint::from_mime(MIME_OGG_OPUS)).unwrap();
        let bytes = edit::export(&info, &mut rd, f).unwrap();
        let back = AudioReader::open_bytes(bytes, &FormatHint { extension: Some(f.extension().into()), mime: Some(f.mime().into()) }).and_then(|mut r| r.read_all());
        match (f, back) {
            (ExportFormat::M4a, Ok(pcm)) => {
                // symphonia 0.6.1 lit mal le pre-skip de `dOps` (boutisme) : tolérance large.
                assert!((pcm.len() as i64 - 168_000).abs() < 20_000, "m4a {}", pcm.len());
            }
            (ExportFormat::M4a, Err(e)) => panic!("m4a illisible : {e}"),
            (_, Ok(pcm)) => assert_eq!(pcm.len(), 168_000, "{f:?}"),
            (_, Err(e)) => panic!("{f:?} : {e}"),
        }
    }
}
