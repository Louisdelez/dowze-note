//! `AudioService` de bout en bout avec le micro synthétique et un lecteur manuel.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use nb_audio::capture::{ActiveRecorder, CompletedRecording, InputDeviceInfo, RecorderEvent, RecorderFactory, RecorderStatus, StartRequest, SyntheticFactory};
use nb_audio::decode::{AudioReader, FormatHint};
use nb_audio::meter::InputWarning;
use nb_audio::platform::NoKeepAwake;
use nb_audio::service::{ManualPlayer, PlayerBackend};
use nb_audio::session::SessionState;
use nb_audio::timeline::RecordingInfo;
use nb_audio::{AudioError, AudioEvent, AudioService, Guard, GuardedAction, PlaybackPhase, RecordingPhase};
use nb_model::entities::{InkProps, PlacementProps};
use nb_model::ids::SiteId;
use nb_model::note::{Note, NoteHeader};
use nb_model::op::Payload;
use nb_model::path::{encode, PathElement, Segment};
use nb_model::values::Point;

const T0: i64 = 1_700_000_000_000;

fn service(factory: Box<dyn RecorderFactory>) -> AudioService {
    let n = Rc::new(Cell::new(0));
    AudioService::new(
        factory,
        Box::new(NoKeepAwake),
        Box::new(|e| Ok(Box::new(ManualPlayer(e)) as Box<dyn PlayerBackend>)),
        Box::new(move || {
            n.set(n.get() + 1);
            format!("stream-{}", n.get())
        }),
    )
}

/// Avance le temps par pas de 50 ms jusqu'à `until`.
fn run(s: &mut AudioService, from: i64, until: i64) {
    let mut t = from;
    while t < until {
        t += 50;
        s.tick(t);
    }
}

fn notices(ev: &[AudioEvent]) -> Vec<&'static str> {
    ev.iter().filter_map(|e| if let AudioEvent::Notice(n) = e { Some(n.key) } else { None }).collect()
}

#[test]
fn record_pause_stop_commit() {
    let mut s = service(Box::<SyntheticFactory>::default());
    // Premier enregistrement du tour guidé : décompte 3-2-1.
    let mut prefs = s.prefs().clone();
    prefs.countdown_next = true;
    s.set_prefs(prefs);
    s.start_recording("note-A", T0).unwrap();
    assert_eq!(s.phase(), &RecordingPhase::Countdown { note_id: "note-A".into(), remaining: 3 });
    s.tick(T0 + 1_100);
    assert_eq!(s.phase(), &RecordingPhase::Countdown { note_id: "note-A".into(), remaining: 2 });
    s.tick(T0 + 3_000);
    assert_eq!(s.phase(), &RecordingPhase::Recording { note_id: "note-A".into() });
    let t1 = T0 + 3_000;
    // Une seule capture dans l'app.
    assert!(matches!(s.start_recording("note-B", t1), Err(AudioError::AlreadyRecording)));
    assert_eq!(notices(&s.take_events()), vec!["recordingInProgressInAnotherNote"]);
    run(&mut s, t1, t1 + 2_000);
    // Horloge audio pour les ops de la note qui enregistre, rien pour les autres.
    let clock = s.audio_time("note-A", t1 + 2_000).unwrap();
    assert!((clock - (t1 + 2_000)).abs() <= 100, "{}", clock - t1);
    assert_eq!(s.audio_time("note-B", t1 + 2_000), None);
    s.pause_recording(t1 + 2_000).unwrap();
    run(&mut s, t1 + 2_000, t1 + 5_000);
    assert_eq!(s.audio_time("note-A", t1 + 5_000), Some(clock));
    s.resume_recording(t1 + 5_000).unwrap();
    run(&mut s, t1 + 5_000, t1 + 7_000);
    let vm = s.view_model(Some("note-B"));
    assert_eq!(vm.recording_elsewhere.as_deref(), Some("note-A"));
    assert!(!vm.can_record);
    assert!((3_900..=4_100).contains(&vm.elapsed_ms), "{}", vm.elapsed_ms);
    assert_eq!(vm.elapsed_text, "0:04");
    assert!(vm.level > 0.5 && vm.level_bars >= 2);
    // Pendant la capture : supprimer la note refusé, quitter → confirmation.
    assert_eq!(s.guard(&GuardedAction::DeleteNote("note-A".into())), Guard::Blocked("cannotDeleteNoteWhileRecording"));
    assert_eq!(s.guard(&GuardedAction::Quit), Guard::Confirm("desktopRecordingDiscardTitle"));
    assert_eq!(s.guard(&GuardedAction::ChangeNote), Guard::Allowed);

    s.stop_recording(t1 + 7_000).unwrap();
    let ev = s.take_events();
    let commit = ev.iter().find_map(|e| match e {
        AudioEvent::CommitRecording { note_id, stream_id, asset, bytes, payload, recovered } => Some((note_id.clone(), stream_id.clone(), asset.clone(), bytes.clone(), payload.clone(), *recovered)),
        _ => None,
    });
    let (note_id, stream_id, asset, bytes, payload, recovered) = commit.expect("CommitRecording");
    assert_eq!(note_id, "note-A");
    assert!(!recovered);
    assert_eq!(asset.file_size, bytes.len() as u64);
    match payload {
        Payload::CreateRecording(p) => {
            assert_eq!(p.start_time, t1);
            assert!((p.end_time - p.start_time - 4_000).abs() <= 100);
            assert_eq!(p.segments.len(), 2, "une pause → deux prises");
        }
        other => panic!("{other:?}"),
    }
    // Écriture en cours : réservation.
    assert!(matches!(s.phase(), RecordingPhase::Saving { .. }));
    assert_eq!(s.guard(&GuardedAction::ChangeNote), Guard::Blocked("errorNoteChangeWhileRecording"));
    assert_eq!(s.guard(&GuardedAction::Update), Guard::Blocked("desktopUpdateRecordingInProgressBody"));
    s.commit_settled(&stream_id).unwrap();
    assert_eq!(s.phase(), &RecordingPhase::Idle);
    assert_eq!(s.guard(&GuardedAction::ChangeNote), Guard::Allowed);
    // Le décompte n'a lieu qu'une fois.
    s.start_recording("note-B", T0 + 100_000).unwrap();
    assert!(matches!(s.phase(), RecordingPhase::Recording { .. }));
}

#[test]
fn short_recording_is_discarded() {
    let mut s = service(Box::<SyntheticFactory>::default());
    s.start_recording("n", T0).unwrap();
    run(&mut s, T0, T0 + 2_500);
    s.stop_recording(T0 + 2_500).unwrap();
    assert!(!s.take_events().iter().any(|e| matches!(e, AudioEvent::CommitRecording { .. })));
    assert_eq!(s.phase(), &RecordingPhase::Idle);
}

#[test]
fn silent_microphone_warns_no_audio() {
    let factory = SyntheticFactory { next_generator: Some(Box::new(|n| vec![0.0; n])), ..Default::default() };
    let mut s = service(Box::new(factory));
    s.start_recording("n", T0).unwrap();
    run(&mut s, T0, T0 + 6_000);
    let ev = s.take_events();
    assert!(notices(&ev).contains(&"recordingNoAudioTitle"), "{:?}", notices(&ev));
    let toast = ev.iter().find_map(|e| if let AudioEvent::Notice(n) = e { (n.key == "recordingNoAudioTitle").then_some(n.duration_ms) } else { None });
    assert_eq!(toast, Some(Some(20_000)));
}

#[test]
fn permission_denied_shows_error() {
    let factory = SyntheticFactory { deny_permission: true, ..Default::default() };
    let mut s = service(Box::new(factory));
    assert!(matches!(s.start_recording("n", T0), Err(AudioError::PermissionDenied)));
    assert_eq!(notices(&s.take_events()), vec!["errorRecordingNoPermissionsTitle"]);
    assert_eq!(s.phase(), &RecordingPhase::Idle);
}

/// Enregistreur factice qui signale 15 min de silence, ou la perte du micro.
struct Scripted {
    event: Option<RecorderEvent>,
    can_switch: bool,
}

impl ActiveRecorder for Scripted {
    fn status(&self) -> RecorderStatus {
        RecorderStatus { state: SessionState::Recording, elapsed_ms: 900_000, start_time: T0, last_push_ms: T0, ..RecorderStatus::stopped("Factice") }
    }
    fn pause(&mut self, _: i64) -> nb_audio::Result<()> {
        Ok(())
    }
    fn resume(&mut self, _: i64) -> nb_audio::Result<()> {
        Ok(())
    }
    fn poll(&mut self, _: i64) -> Vec<RecorderEvent> {
        self.event.take().into_iter().collect()
    }
    fn switch_input(&mut self, _: Option<&str>) -> nb_audio::Result<String> {
        if self.can_switch {
            Ok("Micro intégré".into())
        } else {
            Err(AudioError::NoInputDevice)
        }
    }
    fn stop(self: Box<Self>, now: i64) -> nb_audio::Result<CompletedRecording> {
        let mut s = nb_audio::session::RecordingSession::start(nb_audio::session::MemoryStream::default(), "scripted", "n", T0, 48_000)?;
        s.push(&nb_audio::pcm::synthetic_voice(48_000, 48_000 * 4, 0.3), 1, now)?;
        let (finished, store) = s.stop(now)?;
        Ok(CompletedRecording { finished, bytes: store.all })
    }
}

struct ScriptedFactory(Option<RecorderEvent>, bool);

impl RecorderFactory for ScriptedFactory {
    fn input_devices(&self) -> nb_audio::Result<Vec<InputDeviceInfo>> {
        Ok(Vec::new())
    }
    fn start(&mut self, _: &StartRequest) -> nb_audio::Result<Box<dyn ActiveRecorder>> {
        Ok(Box::new(Scripted { event: self.0.take(), can_switch: self.1 }))
    }
    fn recover(&mut self, _: i64) -> nb_audio::Result<Vec<CompletedRecording>> {
        Ok(Vec::new())
    }
    fn release(&mut self, _: &str) -> nb_audio::Result<()> {
        Ok(())
    }
}

#[test]
fn inactivity_and_device_loss_stop_or_switch() {
    let mut s = service(Box::new(ScriptedFactory(Some(RecorderEvent::Warning(InputWarning::InactivityTimeout)), false)));
    s.start_recording("n", T0).unwrap();
    s.tick(T0 + 50);
    let ev = s.take_events();
    assert!(notices(&ev).contains(&"recordingInactiveStopped"));
    assert!(ev.iter().any(|e| matches!(e, AudioEvent::CommitRecording { .. })));
    assert!(matches!(s.phase(), RecordingPhase::Saving { .. }));

    // Micro débranché avec un remplaçant : bascule et toast.
    let mut s = service(Box::new(ScriptedFactory(Some(RecorderEvent::DeviceLost), true)));
    s.start_recording("n", T0).unwrap();
    s.tick(T0 + 50);
    assert_eq!(notices(&s.take_events()), vec!["recordingInputSwitched"]);
    assert!(matches!(s.phase(), RecordingPhase::Recording { .. }));
    // Sans remplaçant : arrêt et sauvegarde.
    let mut s = service(Box::new(ScriptedFactory(Some(RecorderEvent::DeviceLost), false)));
    s.start_recording("n", T0).unwrap();
    s.tick(T0 + 50);
    assert!(notices(&s.take_events()).contains(&"errorRecordingMicUnavailable"));
    assert!(matches!(s.phase(), RecordingPhase::Saving { .. }));
}

#[test]
fn crashed_stream_is_recovered_at_startup() {
    // Flux interrompu : 5 s écrites, jamais arrêté.
    let mut sess = nb_audio::session::RecordingSession::start(nb_audio::session::MemoryStream::default(), "lost", "note-Z", T0, 48_000).unwrap();
    sess.push(&nb_audio::pcm::synthetic_voice(48_000, 48_000 * 5, 0.3), 1, T0 + 5_000).unwrap();
    let meta = sess.meta().clone();
    let bytes = sess.storage_mut().all.clone();
    let mut factory = SyntheticFactory::default();
    factory.crashed.insert("lost".into(), (meta, bytes));
    let mut s = service(Box::new(factory));
    assert_eq!(s.recover_streams(T0 + 60_000).unwrap(), 1);
    let ev = s.take_events();
    let rec = ev.iter().find_map(|e| match e {
        AudioEvent::CommitRecording { note_id, recovered, payload: Payload::CreateRecording(p), .. } => Some((note_id.clone(), *recovered, p.end_time - p.start_time)),
        _ => None,
    });
    let (note, recovered, dur) = rec.unwrap();
    assert_eq!(note, "note-Z");
    assert!(recovered);
    // Pages d'une seconde : au plus ~1 s perdue (la dernière page n'était pas écrite).
    assert!((3_900..=5_000).contains(&dur), "{dur}");
    // Une récupération ne réserve pas l'app.
    assert_eq!(s.phase(), &RecordingPhase::Idle);
}

#[test]
fn playback_and_tap_to_seek_in_note() {
    // 1. Enregistrer 5 s dans la note, avec un trait écrit à 2 s.
    let mut s = service(Box::<SyntheticFactory>::default());
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    note.set_time(T0 - 1_000);
    let page = note.append_page();
    s.start_recording("note", T0).unwrap();
    run(&mut s, T0, T0 + 2_000);
    note.set_time(T0 + 2_000);
    note.set_audio_time(s.audio_time("note", T0 + 2_000));
    let path = encode(&[
        PathElement { segment: Segment::MoveTo(Point::new(0.0, 0.0)), attrs: None },
        PathElement { segment: Segment::LineTo(Point::new(50.0, 0.0)), attrs: None },
    ]);
    let ink = note.commit(Payload::CreateInk { placement: PlacementProps { page, ..PlacementProps::default() }, props: Box::new(InkProps { path, audio_duration: Some(500), ..InkProps::default() }) });
    run(&mut s, T0 + 2_000, T0 + 5_000);
    s.stop_recording(T0 + 5_000).unwrap();
    let mut assets = HashMap::new();
    for e in s.take_events() {
        if let AudioEvent::CommitRecording { stream_id, asset, bytes, payload, .. } = e {
            assets.insert(asset.hash, bytes);
            note.set_audio_time(None);
            note.set_time(T0 + 5_000);
            note.commit(payload);
            s.commit_settled(&stream_id).unwrap();
        }
    }
    // 2. Ouvrir la note, lire, toucher le trait.
    let opener = move |r: &RecordingInfo| AudioReader::open_bytes(assets[&r.asset.hash].clone(), &FormatHint::from_mime(&r.asset.mime_type));
    s.open_note("note", &note, Box::new(opener)).unwrap();
    let vm = s.view_model(Some("note"));
    assert!(vm.can_play);
    assert!((4_900..=5_100).contains(&vm.duration_ms), "{}", vm.duration_ms);
    assert_eq!(vm.segments.len(), 1);
    assert_eq!(vm.recordings[0].name, "Enregistrement 1");
    assert!(s.tap_entity(ink).unwrap());
    let vm = s.view_model(Some("note"));
    assert!(matches!(vm.playback, PlaybackPhase::Playing { .. }));
    assert!((1_900..=2_100).contains(&vm.position_ms), "{}", vm.position_ms);
    // Relecture : à la position du trait, il est en cours de tracé.
    let frame = s.replay_frame().unwrap();
    assert!(frame.clock.is_some());
    assert!(s.replay().unwrap().entity_state(ink).highlighted);
    // Pause / vitesse / voix ; lecture d'un enregistrement de la liste (même entité : reprend).
    s.toggle_playback().unwrap();
    assert!(matches!(s.view_model(Some("note")).playback, PlaybackPhase::Paused { .. }));
    s.set_speed(1.5).unwrap();
    s.set_voice_boost(0.5).unwrap();
    let id = s.view_model(Some("note")).recordings[0].id;
    s.play_recording(id).unwrap();
    let vm = s.view_model(Some("note"));
    assert_eq!((vm.speed, vm.voice_boost), (1.5, 0.5));
    assert!((1_900..=2_100).contains(&vm.position_ms), "reprise : {}", vm.position_ms);
    assert!(vm.position_a11y.contains(" sur "));
    // Glisser le curseur : position affichée séparée jusqu'au relâchement.
    s.scrub(Some(4_000)).unwrap();
    assert_eq!(s.view_model(Some("note")).scrub_ms, Some(4_000));
    s.scrub(None).unwrap();
    assert_eq!(s.view_model(Some("note")).position_ms, 4_000);
    // Montage : renommer → op à publier.
    s.rename(id, "Cours").unwrap();
    assert!(s.take_events().iter().any(|e| matches!(e, AudioEvent::Commit(ops) if ops.len() == 1)));
}

#[test]
fn live_pcm_tap_follows_recording_clock() {
    let mut s = service(Box::<SyntheticFactory>::default());
    assert!(s.subscribe_pcm(48_000).is_err(), "rien à écouter hors capture");
    s.start_recording("n", T0).unwrap();
    let (stream, note) = s.recording_stream().unwrap();
    assert_eq!((stream.as_str(), note.as_str()), ("stream-1", "n"));
    let mut tap = s.subscribe_pcm(nb_audio::tap::DEFAULT_TAP_CAPACITY).unwrap();
    run(&mut s, T0, T0 + 1_000);
    // Disponible au fil de l'eau : pas besoin d'attendre la page Ogg d'une seconde.
    let mut pcm = Vec::new();
    let first = tap.drain(&mut pcm);
    assert!(!first.is_empty());
    assert_eq!(first[0].file_sample, 0);
    assert_eq!(first[0].clock_ms, T0);
    s.pause_recording(T0 + 1_000).unwrap();
    run(&mut s, T0 + 1_000, T0 + 3_000);
    s.resume_recording(T0 + 3_000).unwrap();
    run(&mut s, T0 + 3_000, T0 + 4_000);
    let more = tap.drain(&mut pcm);
    // Blocs contigus dans le fichier (la pause ne produit rien), horloge = début + position.
    let all: Vec<_> = first.iter().chain(&more).copied().collect();
    for w in all.windows(2) {
        assert_eq!(w[1].file_sample, w[0].end_sample());
    }
    for b in &all {
        assert_eq!(b.clock_ms, T0 + b.file_ms() as i64);
    }
    assert_eq!(pcm.len() as u64, all.last().unwrap().end_sample());
    assert!((pcm.len() as i64 - 96_000).abs() <= 960, "{}", pcm.len());
    assert_eq!(tap.dropped_blocks(), 0);
    s.stop_recording(T0 + 4_000).unwrap();
    assert!(tap.is_finished());
}

#[test]
fn slow_tap_reports_drops_without_blocking_capture() {
    let mut s = service(Box::<SyntheticFactory>::default());
    s.start_recording("n", T0).unwrap();
    let tap = s.subscribe_pcm(4_800).unwrap(); // 100 ms, jamais lu
    run(&mut s, T0, T0 + 4_000);
    assert!(tap.dropped_blocks() > 0 && tap.dropped_samples() > 150_000, "{tap:?}");
    let vm = s.view_model(Some("n"));
    assert!((3_900..=4_100).contains(&vm.elapsed_ms), "la capture continue : {}", vm.elapsed_ms);
}

#[test]
fn meeting_records_mic_and_system_audio() {
    use nb_audio::capture::{SourceSelection, SystemAudioPermission};
    // Son système à 48 kHz + 150 ppm (autre horloge), sinusoïde 1 kHz ; micro : voix synthétique.
    let mut t = 0usize;
    let factory = SyntheticFactory {
        system_generator: Some((48_007, Box::new(move |n| {
            let v = nb_audio::pcm::sine(1000.0, 0.3, 48_007, t + n)[t..].to_vec();
            t += n;
            v
        }))),
        system_permission: Some(SystemAudioPermission::NotDetermined),
        ..Default::default()
    };
    let mut s = service(Box::new(factory));
    let st = s.system_audio_status();
    assert_eq!(st.permission, SystemAudioPermission::NotDetermined);
    assert_eq!(s.request_system_audio_permission().permission, SystemAudioPermission::Granted);
    s.set_sources(SourceSelection::Both);
    s.start_recording("n", T0).unwrap();
    let mut tap = s.subscribe_pcm(nb_audio::tap::DEFAULT_TAP_CAPACITY).unwrap();
    run(&mut s, T0, T0 + 5_000);
    let vm = s.view_model(Some("n"));
    assert_eq!(vm.sources, SourceSelection::Both);
    assert!(vm.mic_level > 0.3, "{}", vm.mic_level);
    assert!(vm.system_level.unwrap() > 0.5, "{:?}", vm.system_level);
    let mix = vm.mix_stats.unwrap();
    assert!(mix.locked, "{mix:?}");
    // La durée suit le micro (horloge maîtresse), pas le son système.
    assert!((4_900..=5_100).contains(&vm.elapsed_ms), "{}", vm.elapsed_ms);
    // La prise PCM reçoit le mélange : la sinusoïde du son système y est.
    let mut pcm = Vec::new();
    tap.drain(&mut pcm);
    let tail = &pcm[pcm.len() - 48_000..];
    let zc = tail.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    assert!(zc > 600, "le 1 kHz du son système domine : {zc} passages par zéro");
    s.stop_recording(T0 + 5_000).unwrap();
    assert!(s.take_events().iter().any(|e| matches!(e, AudioEvent::CommitRecording { .. })));
}

#[test]
fn denied_system_audio_falls_back_to_mic() {
    use nb_audio::capture::{SourceSelection, SystemAudioPermission};
    let factory = SyntheticFactory {
        system_generator: Some((48_000, Box::new(|n| vec![0.2; n]))),
        system_permission: Some(SystemAudioPermission::Denied),
        ..Default::default()
    };
    let mut s = service(Box::new(factory));
    s.set_sources(SourceSelection::Both);
    s.start_recording("n", T0).unwrap();
    run(&mut s, T0, T0 + 500);
    assert!(notices(&s.take_events()).contains(&"errorRecordingNoSystemAudioTitle"));
    let vm = s.view_model(Some("n"));
    assert_eq!(vm.sources, SourceSelection::Microphone, "le micro continue seul");
    assert!(vm.system_level.is_none());
    s.stop_recording(T0 + 500).unwrap();
    // « Son système seul » sans permission : refusé.
    s.set_sources(SourceSelection::System);
    s.take_events();
    assert!(s.start_recording("n", T0 + 10_000).is_err());
    // Plateforme sans son système (iPad, Web) : état « indisponible ».
    let plain = service(Box::<SyntheticFactory>::default());
    assert_eq!(plain.system_audio_status().permission, SystemAudioPermission::Unsupported);
}
