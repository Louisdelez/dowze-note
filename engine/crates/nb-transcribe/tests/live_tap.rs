//! Direct par la prise PCM de `nb-audio` : latence comparée au suivi du fichier Ogg, session de
//! bout en bout avec un moteur factice, secours par l'Ogg quand des blocs sont jetés.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use nb_audio::pcm::synthetic_voice_range;
use nb_audio::session::RecordingSession;
use nb_audio::store::FileStreamStore;
use nb_audio::tap::DEFAULT_TAP_CAPACITY;
use nb_transcribe::live::{LiveEvent, LiveOptions, LiveSession, LiveSource};
use nb_transcribe::pcm::OggTail;
use nb_transcribe::recognizer::{RecognizeRequest, Recognition, Recognizer};
use nb_transcribe::tapfeed::TapFeed;
use nb_transcribe::{Segment, Word};

const T0: i64 = 1_700_000_000_000;

/// Capture simulée au rythme réel : blocs de 10 ms poussés dans une session qui écrit l'Ogg.
/// `captured` = durée capturée (ms), mise à jour après chaque bloc ; `log` reçoit (position du
/// fichier en ms, instant de capture en µs depuis `epoch`).
fn realtime_capture(store: FileStreamStore, id: &str, secs: u64, tap_capacity: usize, captured: Arc<AtomicU64>) -> (std::thread::JoinHandle<()>, nb_audio::tap::PcmTapReader) {
    realtime_capture_logged(store, id, secs, tap_capacity, captured, None)
}

type CaptureLog = Arc<std::sync::Mutex<Vec<(u64, u64)>>>;

fn realtime_capture_logged(store: FileStreamStore, id: &str, secs: u64, tap_capacity: usize, captured: Arc<AtomicU64>, log: Option<(Instant, CaptureLog)>) -> (std::thread::JoinHandle<()>, nb_audio::tap::PcmTapReader) {
    let mut s = RecordingSession::start(store.create(id).unwrap(), id, "n", T0, 48_000).unwrap();
    let reader = s.subscribe_pcm(tap_capacity);
    let h = std::thread::spawn(move || {
        let start = Instant::now();
        for i in 0..(secs * 100) as usize {
            let due = Duration::from_millis(i as u64 * 10);
            if let Some(w) = due.checked_sub(start.elapsed()) {
                std::thread::sleep(w);
            }
            s.push(&synthetic_voice_range(48_000, i * 480, 480, 0.4), 1, T0 + i as i64 * 10).unwrap();
            captured.store((i as u64 + 1) * 10, Ordering::Release);
            if let Some((epoch, log)) = &log {
                log.lock().unwrap().push(((i as u64 + 1) * 10, epoch.elapsed().as_micros() as u64));
            }
        }
        let _ = s.stop(T0 + secs as i64 * 1000);
    });
    (h, reader)
}

#[test]
fn tap_latency_versus_ogg_follow() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStreamStore::new(dir.path()).unwrap();
    let captured = Arc::new(AtomicU64::new(0));
    let epoch = Instant::now();
    let log: CaptureLog = Arc::default();
    let (h, reader) = realtime_capture_logged(store.clone(), "lat", 5, DEFAULT_TAP_CAPACITY, captured, Some((epoch, log.clone())));
    let path = store.audio_path("lat");
    let us = || epoch.elapsed().as_micros() as u64;
    let mut feed = TapFeed::new(reader, None);
    let mut ogg = OggTail::new(&path);
    // (instant du poll en µs, position du fichier disponible en ms)
    let (mut tap_pos, mut ogg_pos) = (Vec::new(), Vec::new());
    let mut out = Vec::new();
    let mut ogg16 = 0u64;
    let mut last_ogg_poll = 0;
    while !h.is_finished() {
        // Cadences des deux chemins dans `LiveSession` : 20 ms (prise), 200 ms (fichier Ogg).
        out.clear();
        feed.poll(us() / 1000, &mut out);
        tap_pos.push((us(), feed.position_ms()));
        if us() >= last_ogg_poll + 200_000 {
            last_ogg_poll = us();
            ogg16 += ogg.poll().unwrap().len() as u64;
            ogg_pos.push((us(), ogg16 / 16));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    h.join().unwrap();
    let log = log.lock().unwrap().clone();
    // Latence d'un instant x du fichier : premier poll où il est disponible − sa capture.
    let latency = |polls: &[(u64, u64)]| -> (f64, u64) {
        let mut lat = Vec::new();
        for &(pos, cap) in log.iter().filter(|(pos, _)| pos % 50 == 0 && *pos >= 100) {
            if let Some(&(t, _)) = polls.iter().find(|&&(_, p)| p >= pos) {
                lat.push(t.saturating_sub(cap) / 1000);
            }
        }
        (lat.iter().sum::<u64>() as f64 / lat.len().max(1) as f64, lat.into_iter().max().unwrap_or(0))
    };
    let (tap_avg, tap_max) = latency(&tap_pos);
    let (ogg_avg, ogg_max) = latency(&ogg_pos);
    eprintln!("latence capture → audio disponible pour le direct : prise PCM moyenne {tap_avg:.0} ms, max {tap_max} ms ; suivi Ogg moyenne {ogg_avg:.0} ms, max {ogg_max} ms");
    assert!(tap_max < ogg_max, "prise {tap_max} ms, Ogg {ogg_max} ms");
    assert!(tap_avg * 3.0 < ogg_avg, "prise {tap_avg} ms, Ogg {ogg_avg} ms");
    assert_eq!(feed.stats().dropped_blocks, 0);
}

#[test]
fn dropped_blocks_are_filled_from_ogg() {
    // Prise minuscule (50 ms) lue lentement : des blocs sont jetés, l'Ogg comble les trous.
    let dir = tempfile::tempdir().unwrap();
    let store = FileStreamStore::new(dir.path()).unwrap();
    let captured = Arc::new(AtomicU64::new(0));
    let (h, reader) = realtime_capture(store.clone(), "drop", 3, 2_400, captured);
    let mut feed = TapFeed::new(reader, Some(OggTail::new(store.audio_path("drop"))));
    let t0 = Instant::now();
    let mut out = Vec::new();
    while !h.is_finished() {
        feed.poll(t0.elapsed().as_millis() as u64, &mut out);
        std::thread::sleep(Duration::from_millis(150));
    }
    h.join().unwrap();
    // Après l'arrêt, la dernière page Ogg est écrite : on vide tout.
    for _ in 0..5 {
        feed.poll(t0.elapsed().as_millis() as u64 + 10_000, &mut out);
    }
    let st = feed.stats();
    eprintln!("{st:?}, livré {} ms", out.len() / 16);
    assert!(st.dropped_blocks > 0);
    assert!(st.ogg_ms > 500, "{st:?}");
    // Aligné sur le fichier : 3 s livrées, sans décalage cumulé.
    assert!((out.len() as i64 - 48_000).abs() <= 960, "{}", out.len());
    assert!(feed.is_finished());
}

/// Moteur factice : un mot par seconde d'audio de la fenêtre.
struct Counting;

impl Recognizer for Counting {
    fn model_id(&self) -> &str {
        "fake"
    }
    fn engine(&self) -> &str {
        "fake"
    }
    fn recognize(&mut self, req: &RecognizeRequest<'_>, _: &mut dyn FnMut(f32)) -> nb_transcribe::Result<Recognition> {
        let secs = req.pcm.len() / 16_000;
        let words: Vec<Word> = (0..secs as u64)
            .map(|i| Word { text: format!(" mot{}", (req.offset_ms / 1000) + i), start_ms: req.offset_ms + i * 1000, end_ms: req.offset_ms + i * 1000 + 800, p: 0.9 })
            .collect();
        let segments = if words.is_empty() {
            Vec::new()
        } else {
            vec![Segment { start_ms: words[0].start_ms, end_ms: words.last().unwrap().end_ms, text: words.iter().map(|w| w.text.as_str()).collect(), words, speaker: None }]
        };
        Ok(Recognition { language: "fr".into(), segments })
    }
    fn detect_language(&mut self, _: &[f32]) -> nb_transcribe::Result<(String, f32)> {
        Ok(("fr".into(), 1.0))
    }
}

#[test]
fn live_session_reads_the_tap() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStreamStore::new(dir.path()).unwrap();
    let captured = Arc::new(AtomicU64::new(0));
    let (h, reader) = realtime_capture(store.clone(), "live", 4, DEFAULT_TAP_CAPACITY, captured);
    let session = LiveSession::start(Box::new(Counting), LiveOptions::default(), LiveSource::Tap { reader, fallback: Some(store.audio_path("live")) });
    h.join().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    session.finish("abc", T0 + 10_000);
    let stop = Arc::new(AtomicBool::new(false));
    let mut stats = None;
    let mut transcript = None;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline && !stop.load(Ordering::Relaxed) {
        match session.wait(Duration::from_millis(500)) {
            Some(LiveEvent::Stats(s)) => stats = Some(s),
            Some(LiveEvent::Finished(r)) => {
                transcript = Some(r.unwrap());
                stop.store(true, Ordering::Relaxed);
            }
            _ => {}
        }
    }
    let t = transcript.expect("fin du direct");
    let words: usize = t.segments.iter().map(|s| s.words.len()).sum();
    assert!(words >= 3, "{t:?}");
    let s = stats.expect("mesures");
    assert!(s.tap_ms >= 2_000 && s.tap_dropped_blocks == 0, "{s:?}");
}
