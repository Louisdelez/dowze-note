//! Matériel réel (ignoré par défaut) : `cargo test -p nb-audio --test real_device -- --ignored --nocapture`.
//! Enregistre 3 s depuis le micro par défaut. Sans permission, macOS livre du silence : le test
//! le signale (avertissement « aucun son ») sans échouer.

use nb_audio::capture::cpal_backend::{now_ms, CpalFactory};
use nb_audio::capture::{RecorderFactory, StartRequest};
use nb_audio::decode::{AudioReader, FormatHint};

#[test]
#[ignore = "micro réel"]
fn record_three_seconds_from_default_mic() {
    let dir = tempfile::tempdir().unwrap();
    let mut f = CpalFactory::new(dir.path()).unwrap();
    let devices = f.input_devices().unwrap_or_default();
    eprintln!("micros : {:?}", devices.iter().map(|d| (&d.name, d.is_default)).collect::<Vec<_>>());
    let t0 = now_ms();
    let mut rec = match f.start(&StartRequest::mic("real", "n", t0, None)) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("capture impossible : {e}");
            return;
        }
    };
    let mut events = Vec::new();
    let mut peak = 0f32;
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        events.extend(rec.poll(now_ms()));
        peak = peak.max(rec.status().level);
    }
    let status = rec.status();
    eprintln!("micro « {} », {} ms, niveau max {peak:.2}, événements {events:?}", status.device, status.elapsed_ms);
    let done = rec.stop(now_ms()).unwrap();
    eprintln!("fichier : {} octets, {} ms", done.bytes.len(), done.finished.duration_ms);
    assert!(done.finished.duration_ms >= 2_500, "{} ms", done.finished.duration_ms);
    let pcm = AudioReader::open_bytes(done.bytes, &FormatHint::from_mime("audio/ogg")).unwrap().read_all().unwrap();
    let rms = (pcm.iter().map(|s| s * s).sum::<f32>() / pcm.len().max(1) as f32).sqrt();
    eprintln!("décodé : {} échantillons, RMS {rms:.5}{}", pcm.len(), if rms < 1e-6 { " (silence : permission micro refusée ?)" } else { "" });
}

/// Son système réel : `afplay` joue une sinusoïde pendant la capture.
#[test]
#[ignore = "son système réel (permission « audio du système » ou « enregistrement de l'écran »)"]
fn capture_system_audio_with_afplay() {
    use nb_audio::capture::system::platform_system_audio;
    use std::sync::{Arc, Mutex};
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("tone.wav");
    std::fs::write(&wav, nb_audio::container::wav_bytes(&nb_audio::pcm::sine(880.0, 0.5, 48_000, 48_000 * 5), 48_000)).unwrap();
    eprintln!("état avant : {:?}", platform_system_audio().status());
    #[cfg(target_os = "macos")]
    eprintln!("enregistrement de l'écran (ScreenCaptureKit) : {:?}", nb_audio::capture::system::macos_screen_recording_permission());
    let got = Arc::new(Mutex::new((0usize, 0f32, 0u32, 0u16)));
    let g = got.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    // Démarrage sur un fil à part : une invite de permission peut bloquer.
    std::thread::spawn(move || {
        let mut cap = platform_system_audio();
        let r = cap.start(Box::new(move |d, ch, rate| {
            if let Ok(mut s) = g.try_lock() {
                s.0 += d.len() / ch.max(1) as usize;
                s.1 = d.iter().fold(s.1, |m, x| m.max(x.abs()));
                s.2 = rate;
                s.3 = ch;
            }
        }));
        let status = cap.status();
        match r {
            Ok(mut stream) => {
                let mut player = std::process::Command::new("afplay").arg(&wav).spawn().ok();
                std::thread::sleep(std::time::Duration::from_secs(4));
                stream.stop();
                if let Some(p) = player.as_mut() {
                    let _ = p.kill();
                }
                let _ = tx.send(Ok(status));
            }
            Err(e) => {
                let _ = tx.send(Err((e.to_string(), status)));
            }
        }
    });
    match rx.recv_timeout(std::time::Duration::from_secs(25)) {
        Ok(Ok(status)) => {
            let s = *got.lock().unwrap();
            eprintln!("capturé : {} trames à {} Hz, {} canaux, crête {:.3} ; état {:?}", s.0, s.2, s.3, s.1, status);
            if s.1 < 1e-4 {
                eprintln!("silence : permission « audio du système » probablement refusée (Réglages → Confidentialité → Enregistrement de l'écran et audio du système)");
            }
        }
        Ok(Err((e, status))) => eprintln!("démarrage impossible : {e} ; état {status:?}"),
        Err(_) => eprintln!("aucune réponse en 25 s : invite de permission en attente ?"),
    }
}
