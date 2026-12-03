//! Live captions wiring, on the host, with the Android shell's exact calls:
//! microphone (nb-audio, here its synthetic recorder) → `AudioController::subscribe_pcm` (what
//! `dowze_note_android::audio::attach_tap` does) → `TranscribeController::set_live_tap` →
//! `TranscribeCommand::StartLive` → `tick` → `view().live`. The recognizer is a stand-in that
//! returns one word per second of audio it receives (no whisper model needed), so the test
//! proves that PCM reaches the live session through the tap and comes back as caption text.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use nb_app::audio::{AudioCommand, AudioController};
use nb_app::store::NoteStore;
use nb_app::transcribe::nb_transcribe::recognizer::{RecognizeRequest, Recognizer, Recognition};
use nb_app::transcribe::nb_transcribe::transcript::{Segment, Word};
use nb_app::transcribe::{TranscribeCommand, TranscribeController, TranscribeReply};
use nb_app::{EditorController, LibraryController};

/// Samples of audio seen by the stand-in recognizer.
static HEARD: AtomicUsize = AtomicUsize::new(0);

struct OneWordPerSecond;

impl Recognizer for OneWordPerSecond {
    fn model_id(&self) -> &str {
        "tiny-q5_1"
    }
    fn engine(&self) -> &str {
        "essai"
    }
    fn recognize(&mut self, req: &RecognizeRequest<'_>, _p: &mut dyn FnMut(f32)) -> nb_app::transcribe::nb_transcribe::Result<Recognition> {
        HEARD.fetch_max(req.pcm.len(), Ordering::Relaxed);
        let secs = req.pcm.len() as u64 / 16_000;
        let words: Vec<Word> = (0..secs).map(|i| Word { text: format!("mot{i}"), start_ms: req.offset_ms + i * 1000, end_ms: req.offset_ms + i * 1000 + 700, p: 0.9 }).collect();
        Ok(Recognition { language: "fr".into(), segments: Segment::from_words(words, true).into_iter().collect() })
    }
    fn detect_language(&mut self, _pcm: &[f32]) -> nb_app::transcribe::nb_transcribe::Result<(String, f32)> {
        Ok(("fr".into(), 0.99))
    }
}

#[test]
fn live_captions_are_fed_by_the_audio_tap() {
    let server = nb_app::store::memory_server();
    let store = server.client();
    let mut lib = LibraryController::new(server.client()).unwrap();
    let id = lib.create_note(None).unwrap();
    let uuid = nb_app::types::uuid_of(&id).unwrap();
    let site = NoteStore::allocate_site(&store);
    let note = NoteStore::open_note(&store, uuid, site).unwrap();
    let mut ed = EditorController::new(note, nb_app::toolbox::Toolbox::new(&nb_ink::InkConstants::default()), lib.prefs.default_paper, lib.prefs.default_page_size);
    ed.flush(&store);

    // Microphone: nb-audio's synthetic recorder (a voice-like signal), as in the app's WAV test.
    let mut audio = AudioController::synthetic();
    let mut t: i64 = 1_000_000;
    audio.apply(AudioCommand::Record, t, Some(&mut ed), &store);
    audio.apply(AudioCommand::SkipCountdown, t, Some(&mut ed), &store);
    for _ in 0..5 {
        t += 100;
        audio.tick(t, &mut [&mut ed], &store);
    }
    assert!(audio.record(Some(uuid)).recording_state >= 2, "capture en cours");

    // Transcription: stand-in recognizer, model declared ready in a temporary cache.
    let dir = std::env::temp_dir().join(format!("dowze-note-live-check-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("whisper")).unwrap();
    let m = nb_app::transcribe::nb_transcribe::models::find("tiny-q5_1").unwrap();
    std::fs::File::create(dir.join("whisper").join(m.file)).unwrap().set_len(m.size).unwrap();
    std::fs::write(dir.join("whisper").join(format!("{}.sha256", m.file)), m.sha256).unwrap();
    let factory: nb_app::transcribe::nb_transcribe::service::RecognizerFactory = Arc::new(|_, _| Ok(Box::new(OneWordPerSecond) as Box<dyn Recognizer>));
    let mut tr = TranscribeController::with_factory(&store, &dir, factory).unwrap();
    assert!(matches!(tr.apply(TranscribeCommand::SetModel { id: "tiny-q5_1".into() }, &store, None, t), TranscribeReply::Ok));

    // The shell's path: tap from the audio service, then StartLive.
    let tap = audio.subscribe_pcm().expect("prise PCM de l'enregistrement");
    tr.set_live_tap(Some(tap));
    let r = tr.apply(TranscribeCommand::StartLive { stream_dir: String::new() }, &store, Some((uuid, ed.note.state())), t);
    assert!(matches!(r, TranscribeReply::Ok), "direct démarré sur la prise : {r:?}");

    // 12 s of capture, clocked like the app (audio every 50 ms, transcription every 250 ms).
    let mut search = std::mem::take(&mut lib.search);
    let mut caption = String::new();
    for i in 0..240 {
        t += 50;
        audio.tick(t, &mut [&mut ed], &store);
        if i % 5 == 0 {
            tr.tick(&store, &mut search, Some((uuid, ed.note.state())), t);
            if let Some(l) = tr.view(&store, Some((uuid, ed.note.state())), None).live {
                caption = format!("{} {}", l.stable, l.tail).trim().to_string();
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let heard = HEARD.load(Ordering::Relaxed);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(heard >= 16_000, "le direct a reçu l'audio de la prise ({heard} échantillons)");
    assert!(caption.contains("mot"), "sous-titre rendu par la vue : {caption:?}");
}
