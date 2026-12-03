//! Bout en bout avec whisper.cpp et de la parole de synthèse (macOS `say`).
//!
//! Ces tests téléchargent les modèles `tiny` et `base` (≈ 230 Mo) dans `models/` (ignoré par
//! git) et génèrent l'audio dans `testdata/` : ils sont marqués `#[ignore]`.
//!
//! ```sh
//! CARGO_TARGET_DIR=target-transcribe cargo test -p nb-transcribe --release --test whisper_e2e -- --ignored --nocapture --test-threads=1
//! ```
#![cfg(feature = "whisper")]

mod common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::*;
use nb_transcribe::batch::{self, BatchOptions};
use nb_transcribe::live::{LiveEvent, LiveOptions, LiveSession, LiveSource, LiveTranscriber, LiveView};
use nb_transcribe::metrics::wer;
use nb_transcribe::pcm::{AudioSource, EncodedAudio, MemoryAudio};
use nb_transcribe::recognizer::Recognizer;
use nb_transcribe::service::{whisper_factory, AudioInput, JobPhase, JobRequest, ServiceEvent, TranscriptionService};
use nb_transcribe::whisper::{WhisperOptions, WhisperRecognizer};
use nb_transcribe::Transcript;

fn recognizer(id: &str) -> WhisperRecognizer {
    WhisperRecognizer::load(&model(id), id, WhisperOptions::default()).unwrap()
}

fn fixtures() -> Option<[(&'static str, &'static str, std::path::PathBuf); 2]> {
    Some([("fr", FR_TEXT, say_wav("fr", "Thomas", FR_TEXT)?), ("en", EN_TEXT, say_wav("en", "Samantha", EN_TEXT)?)])
}

/// (transcription, temps mural, temps CPU du processus en ms).
fn run_batch(rec: &mut dyn Recognizer, src: &mut dyn AudioSource, opts: &BatchOptions) -> (Transcript, Duration, u64) {
    let (t0, c0) = (Instant::now(), cpu_ms());
    let t = batch::transcribe(rec, src, "00", opts, None, 0, Arc::new(AtomicBool::new(false)), &mut |_| {}).unwrap();
    (t, t0.elapsed(), cpu_ms() - c0)
}

fn threads() -> f64 {
    WhisperOptions::default().threads as f64
}

fn check_times(t: &Transcript, duration_ms: u64) {
    t.check().unwrap();
    let mut prev = 0;
    for s in &t.segments {
        assert!(s.end_ms <= duration_ms + 50, "segment après la fin : {} > {duration_ms}", s.end_ms);
        for w in &s.words {
            assert!(w.start_ms >= prev, "mots non monotones : {} < {prev}", w.start_ms);
            prev = w.start_ms;
        }
    }
}

#[test]
#[ignore = "modèles whisper + say"]
fn batch_wer_language_and_timestamps() {
    let Some(fx) = fixtures() else { return eprintln!("SKIP : say indisponible") };
    for (model_id, max_wer_fr, max_wer_en) in [("tiny", 0.45, 0.30), ("base", 0.25, 0.15)] {
        let mut rec = recognizer(model_id);
        for (lang, text, wav) in &fx {
            let mut src = EncodedAudio::open_file(wav).unwrap();
            let dur = src.duration_ms();
            let (t, took, cpu) = run_batch(&mut rec, &mut src, &BatchOptions::default());
            let e = wer(text, &t.full_text());
            let (l, n) = load();
            eprintln!(
                "[batch] {model_id} {lang} : WER {:.1} %, langue détectée {} , {:.1} s d'audio en {:.2} s → RTF mural {:.3} (charge {l:.0} / {n} cœurs) ; CPU {:.1} s → RTF CPU/{} fils {:.3}\n  « {} »",
                e * 100.0,
                t.language,
                dur as f64 / 1000.0,
                took.as_secs_f64(),
                took.as_secs_f64() * 1000.0 / dur as f64,
                cpu as f64 / 1000.0,
                threads(),
                cpu as f64 / threads() / dur as f64,
                t.full_text().replace('\n', " ")
            );
            assert_eq!(&t.language, lang);
            assert!(t.language_detected);
            assert!(e <= if *lang == "fr" { max_wer_fr } else { max_wer_en }, "WER {model_id} {lang} = {e}");
            check_times(&t, dur);
            assert!(t.segments.iter().all(|s| !s.words.is_empty()));
        }
    }
}

#[test]
#[ignore = "modèles whisper + say"]
fn batch_from_dowze_note_opus_and_small_chunks_match_wav() {
    let Some(fx) = fixtures() else { return };
    let mut rec = recognizer("base");
    let (_, text, wav) = &fx[0];
    let pcm = read_wav_16k(wav);
    let ogg = encode_ogg(&pcm);
    let mut src = EncodedAudio::open_bytes(ogg, nb_audio::ogg::MIME_OGG_OPUS).unwrap();
    let (t_ogg, _, _) = run_batch(&mut rec, &mut src, &BatchOptions::default());
    // Petits morceaux (15 s) : la découpe ne doit pas dégrader le résultat.
    let mut mem = MemoryAudio { pcm };
    let opts = BatchOptions { chunk_ms: 15_000, guard_ms: 3_000, ..Default::default() };
    let (t_chunks, _, _) = run_batch(&mut rec, &mut mem, &opts);
    let (e1, e2) = (wer(text, &t_ogg.full_text()), wer(text, &t_chunks.full_text()));
    eprintln!("[opus] WER Ogg/Opus {:.1} % ; morceaux de 15 s {:.1} %", e1 * 100.0, e2 * 100.0);
    assert!(e1 <= 0.25 && e2 <= 0.25);
    check_times(&t_chunks, mem.duration_ms());
}

/// Direct simulé à la vitesse maximale : chaque passe est chronométrée ; le temps réel tient si
/// une passe prend moins que le pas (1 s d'audio).
#[test]
#[ignore = "modèles whisper + say"]
fn live_converges_to_batch_and_keeps_real_time() {
    let Some(fx) = fixtures() else { return };
    for (lang, text, wav) in &fx {
        let pcm = read_wav_16k(wav);
        let mut rec = recognizer("base");
        let (batch_t, _, _) = run_batch(&mut rec, &mut MemoryAudio { pcm: pcm.clone() }, &BatchOptions::default());
        let opts = LiveOptions::default();
        let step = opts.step_ms;
        let mut lt = LiveTranscriber::new(Box::new(rec), opts);
        let cancel = Arc::new(AtomicBool::new(false));
        let mut view = LiveView::default();
        let mut revisions = 0;
        let mut prev_stable = String::new();
        let c0 = cpu_ms();
        for chunk in pcm.chunks(1600) {
            lt.push(chunk);
            if let Some(up) = lt.step(&cancel).unwrap() {
                if !up.tail.is_empty() {
                    revisions += 1;
                }
                view.apply(&up);
                let s = view.stable_text();
                assert!(s.replace("\n\n", " ").starts_with(&prev_stable.replace("\n\n", " ")), "le texte stable a été réécrit");
                prev_stable = s;
            }
        }
        let stats = lt.stats().clone();
        let cpu_rtf = (cpu_ms() - c0) as f64 / threads() / stats.audio_ms.max(1) as f64;
        let (live_t, _) = lt.finish("00", 0, &cancel).unwrap();
        check_times(&live_t, pcm.len() as u64 / 16);
        let e_live = wer(text, &live_t.full_text());
        let e_batch = wer(text, &batch_t.full_text());
        let conv = wer(&batch_t.full_text(), &live_t.full_text());
        eprintln!(
            "[direct] base {lang} : {} passes, fenêtre moyenne {:.1} s, passe moyenne {} ms, max {} ms (pas {} ms), RTF {:.3} ; WER direct {:.1} %, après coup {:.1} %, écart direct/après coup {:.1} % ; {revisions} passes avec queue provisoire",
            stats.passes,
            stats.mean_window_ms as f64 / 1000.0,
            stats.compute_ms / stats.passes.max(1) as u64,
            stats.max_pass_ms,
            step,
            stats.rtf(),
            e_live * 100.0,
            e_batch * 100.0,
            conv * 100.0
        );
        let (l, n) = load();
        eprintln!("[direct] base {lang} : RTF CPU/{} fils {cpu_rtf:.3} (charge {l:.0} / {n} cœurs)", threads());
        eprintln!("  direct     « {} »\n  après coup « {} »", live_t.full_text().replace('\n', " "), batch_t.full_text().replace('\n', " "));
        assert!(conv <= 0.15, "le direct ne converge pas vers l'après coup ({conv})");
        assert!(e_live <= if *lang == "fr" { 0.3 } else { 0.2 });
        if l < n as f64 {
            assert!(stats.rtf() < 1.0, "pas temps réel : RTF {}", stats.rtf());
        } else {
            // Machine surchargée (autres compilations) : ggml attend en boucle active, le temps
            // CPU gonfle aussi. Mesure affichée, non vérifiée.
            eprintln!("[direct] machine surchargée : temps réel NON vérifié");
        }
    }
}

/// Direct réel : un fil écrit le fichier Ogg page par page **au rythme de l'horloge** (comme
/// la capture de nb-audio), la session le suit (`OggTail`) ; mesure du retard.
#[test]
#[ignore = "modèles whisper + say, ~50 s"]
fn live_session_tails_growing_ogg_in_real_time() {
    let Some(fx) = fixtures() else { return };
    let (_, text, wav) = &fx[1];
    let pcm = read_wav_16k(wav);
    let ogg = encode_ogg(&pcm);
    let pages = nb_audio::ogg::scan_pages(&ogg);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stream.ogg");
    std::fs::write(&path, b"").unwrap();
    let rec = recognizer("base");
    let session = LiveSession::start(Box::new(rec), LiveOptions::default(), LiveSource::OggFile(path.clone()));
    let started = Instant::now();
    let writer = {
        let path = path.clone();
        std::thread::spawn(move || {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
            let mut audio_ms = 0u64;
            for p in &pages {
                // Une page Ogg de nb-audio = 1 s ; les 2 pages d'en-tête n'ont pas d'audio.
                if p.granule > 0 {
                    audio_ms += 1000;
                    let due = Duration::from_millis(audio_ms);
                    if let Some(d) = due.checked_sub(started.elapsed()) {
                        std::thread::sleep(d);
                    }
                }
                f.write_all(&ogg[p.offset..p.offset + p.len]).unwrap();
                f.flush().unwrap();
            }
        })
    };
    let mut view = LiveView::default();
    let mut worst_lag = 0u64;
    let mut last_stats = None;
    loop {
        match session.wait(Duration::from_millis(500)) {
            Some(LiveEvent::Update(up)) => {
                // Retard = temps écoulé − fin de l'audio vu par la dernière passe.
                let lag = (started.elapsed().as_millis() as u64).saturating_sub(up.received_ms);
                worst_lag = worst_lag.max(lag);
                view.apply(&up);
            }
            Some(LiveEvent::Stats(s)) => last_stats = Some(s),
            Some(LiveEvent::Finished(_)) => panic!("fin inattendue"),
            None => {
                if writer.is_finished() {
                    break;
                }
            }
        }
    }
    session.finish("00", 0);
    let t = loop {
        match session.wait(Duration::from_secs(60)) {
            Some(LiveEvent::Finished(r)) => break r.unwrap(),
            Some(LiveEvent::Update(up)) => view.apply(&up),
            Some(_) => {}
            None => panic!("pas de fin"),
        }
    };
    let s = last_stats.unwrap();
    let e = wer(text, &t.full_text());
    eprintln!(
        "[direct réel] {:.1} s d'audio : {} passes, passe moyenne {} ms, max {} ms, retard max de l'affichage {} ms (pages d'1 s comprises), RTF {:.3}, WER {:.1} %",
        pcm.len() as f64 / 16_000.0,
        s.passes,
        s.compute_ms / s.passes.max(1) as u64,
        s.max_pass_ms,
        worst_lag,
        s.rtf(),
        e * 100.0
    );
    assert!(e <= 0.2);
    let (l, n) = load();
    eprintln!("[direct réel] charge {l:.0} / {n} cœurs");
    if l < n as f64 {
        assert!(worst_lag < 4_000, "retard {worst_lag} ms");
    }
}

fn service(dir: &std::path::Path) -> TranscriptionService {
    // Les modèles de test sont adoptés dans le cache du service (copie vérifiée par SHA-256).
    let s = TranscriptionService::new(dir, whisper_factory(WhisperOptions::default())).unwrap();
    let m = nb_transcribe::models::find("tiny").unwrap();
    if s.models().ready_path(m).is_none() {
        s.models().adopt(m, &model("tiny")).unwrap();
    }
    s
}

#[test]
#[ignore = "modèles whisper + say"]
fn service_cancel_mid_transcription() {
    let Some(fx) = fixtures() else { return };
    let dir = tempfile::tempdir().unwrap();
    let s = service(dir.path());
    s.set_batch_options(BatchOptions { chunk_ms: 10_000, guard_ms: 2_000, ..Default::default() });
    let bytes = std::fs::read(&fx[0].2).unwrap();
    let key = sha512_hex(&bytes);
    assert!(s.start(JobRequest { key: key.clone(), audio: AudioInput::Bytes { bytes, mime: "audio/wav".into() }, model: "tiny".into(), language: None, now_ms: 1 }));
    let mut cancelled_at = None;
    let t0 = Instant::now();
    loop {
        match s.wait(Duration::from_secs(60)).expect("événement") {
            ServiceEvent::Phase { phase: JobPhase::Transcribing(f), .. } if f > 0.0 && cancelled_at.is_none() => {
                s.cancel(&key);
                cancelled_at = Some(Instant::now());
            }
            ServiceEvent::Cancelled { key: k } => {
                assert_eq!(k, key);
                break;
            }
            ServiceEvent::Done { .. } => panic!("la tâche aurait dû être annulée"),
            ServiceEvent::Failed { error, .. } => panic!("{error}"),
            _ => {}
        }
    }
    let latency = cancelled_at.unwrap().elapsed();
    eprintln!("[annulation] délai entre la demande et l'arrêt : {} ms (tâche lancée depuis {} ms)", latency.as_millis(), t0.elapsed().as_millis());
    assert!(latency < Duration::from_secs(3));
    assert!(s.job_store().load(&key).is_none(), "pas de reprise après une annulation volontaire");
    assert!(!s.is_running(&key));
}

const CHILD_ENV: &str = "NB_TRANSCRIBE_CRASH_CHILD";

/// Processus enfant du test de plantage : lance une tâche puis tourne jusqu'à être tué.
#[test]
#[ignore = "lancé par service_recovers_after_crash"]
fn crash_child() {
    let Ok(dir) = std::env::var(CHILD_ENV) else { return };
    let dir = std::path::PathBuf::from(dir);
    let s = service(&dir);
    s.set_batch_options(BatchOptions { chunk_ms: 10_000, guard_ms: 2_000, ..Default::default() });
    let wav = say_wav("fr", "Thomas", FR_TEXT).unwrap();
    let bytes = std::fs::read(&wav).unwrap();
    s.start(JobRequest { key: sha512_hex(&bytes), audio: AudioInput::Bytes { bytes, mime: "audio/wav".into() }, model: "tiny".into(), language: None, now_ms: 1 });
    loop {
        let _ = s.wait(Duration::from_secs(1));
    }
}

#[test]
#[ignore = "modèles whisper + say"]
fn service_recovers_after_crash() {
    let Some(fx) = fixtures() else { return };
    let dir = tempfile::tempdir().unwrap();
    let _ = service(dir.path()); // adopte le modèle avant l'enfant
    let bytes = std::fs::read(&fx[0].2).unwrap();
    let key = sha512_hex(&bytes);
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "crash_child", "--ignored", "--nocapture"])
        .env(CHILD_ENV, dir.path())
        .spawn()
        .unwrap();
    // Attendre le premier point de reprise, puis tuer l'enfant (SIGKILL : plantage brutal).
    let store = nb_transcribe::jobs::JobStore::new(dir.path().join("transcribe-jobs")).unwrap();
    let t0 = Instant::now();
    let cp = loop {
        if let Some(c) = store.load(&key) {
            break c;
        }
        assert!(t0.elapsed() < Duration::from_secs(120), "pas de point de reprise");
        std::thread::sleep(Duration::from_millis(20));
    };
    child.kill().unwrap();
    let _ = child.wait();
    let cp = store.load(&key).unwrap_or(cp);
    assert!(cp.next_ms > 0 && cp.next_ms < 48_000, "reprise à {} ms", cp.next_ms);
    eprintln!("[plantage] enfant tué ; point de reprise à {} ms, {} segments déjà validés", cp.next_ms, cp.transcript.segments.len());

    // Redémarrage : la tâche est retrouvée et reprise là où elle s'était arrêtée.
    let s = service(dir.path());
    let resumed = s.resume_pending(|k| (k == key).then(|| (AudioInput::Bytes { bytes: bytes.clone(), mime: "audio/wav".into() }, None)), 2);
    assert_eq!(resumed, vec![key.clone()]);
    let mut first_progress = None;
    let t = loop {
        match s.wait(Duration::from_secs(120)).expect("événement") {
            ServiceEvent::Phase { phase: JobPhase::Transcribing(f), .. } if first_progress.is_none() => first_progress = Some(f),
            ServiceEvent::Done { transcript, .. } => break transcript,
            ServiceEvent::Failed { error, .. } => panic!("{error}"),
            _ => {}
        }
    };
    let f = first_progress.unwrap();
    assert!(f > 0.05, "la reprise a recommencé au début ({f})");
    let e = wer(FR_TEXT, &t.full_text());
    eprintln!("[plantage] reprise à {:.0} % ; WER final {:.1} %", f * 100.0, e * 100.0);
    assert!(e < 0.5);
    t.check().unwrap();
    assert!(store.load(&key).is_none(), "point de reprise effacé à la fin");
}

#[test]
#[ignore = "réseau"]
fn download_resumes_and_verifies() {
    // Petit modèle réel (32 Mo) : téléchargement interrompu puis repris.
    let dir = tempfile::tempdir().unwrap();
    let cache = nb_transcribe::download::ModelCache::new(dir.path()).unwrap();
    let m = nb_transcribe::models::find("tiny-q5_1").unwrap();
    let cancel = AtomicBool::new(false);
    let r = cache.ensure(m, &mut |p| {
        if p.received > 8_000_000 {
            cancel.store(true, Ordering::Relaxed);
        }
    }, &cancel);
    assert_eq!(r.unwrap_err(), nb_transcribe::TranscribeError::Cancelled);
    let part = match cache.status(m) {
        nb_transcribe::download::ModelStatus::Partial(n) => n,
        s => panic!("{s:?}"),
    };
    let mut first = None;
    let p = cache.ensure(m, &mut |p| {
        first.get_or_insert(p.received);
    }, &AtomicBool::new(false)).unwrap();
    assert_eq!(first, Some(part), "reprise depuis le fichier partiel");
    assert_eq!(std::fs::metadata(p).unwrap().len(), m.size);
    assert_eq!(cache.status(m), nb_transcribe::download::ModelStatus::Ready);
    assert!(cache.verify(m).unwrap());
}
