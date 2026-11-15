//! Téléchargement contre un petit serveur HTTP local : progression, reprise par `Range`,
//! empreinte fausse rejetée, annulation.
#![cfg(feature = "download")]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use nb_transcribe::download::{hash_reader, ModelCache, ModelStatus};
use nb_transcribe::models::ModelInfo;
use nb_transcribe::TranscribeError;

/// Sert `body` ; honore `Range: bytes=N-` ; coupe la connexion après `cut` octets si demandé.
fn serve(body: Vec<u8>, cut: Option<usize>) -> (String, Arc<AtomicUsize>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/m.bin", l.local_addr().unwrap());
    let ranges = Arc::new(AtomicUsize::new(0));
    let r2 = ranges.clone();
    std::thread::spawn(move || {
        for (i, s) in l.incoming().enumerate() {
            let Ok(mut s) = s else { continue };
            let mut rd = BufReader::new(s.try_clone().unwrap());
            let mut from = 0usize;
            loop {
                let mut line = String::new();
                if rd.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("range: bytes=") {
                    from = v.trim().trim_end_matches('-').parse().unwrap_or(0);
                    r2.fetch_add(1, Ordering::Relaxed);
                }
            }
            let rest = &body[from..];
            let head = if from > 0 {
                format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{}/{}\r\nConnection: close\r\n\r\n", rest.len(), body.len() - 1, body.len())
            } else {
                format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", rest.len())
            };
            let _ = s.write_all(head.as_bytes());
            let n = if i == 0 { cut.unwrap_or(rest.len()).min(rest.len()) } else { rest.len() };
            let _ = s.write_all(&rest[..n]);
            let _ = s.flush();
        }
    });
    (url, ranges)
}

fn fake_model(body: &[u8], sha: &str) -> ModelInfo {
    ModelInfo { id: "fake", file: "ggml-fake.bin", size: body.len() as u64, sha256: Box::leak(sha.to_string().into_boxed_str()), multilingual: true, tier: 1 }
}

fn body() -> Vec<u8> {
    (0..3_000_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect()
}

#[test]
fn resumes_after_broken_connection_and_verifies() {
    let b = body();
    let sha = hash_reader(&b[..]).unwrap();
    let (url, ranges) = serve(b.clone(), Some(1_000_000));
    let dir = tempfile::tempdir().unwrap();
    let cache = ModelCache::new(dir.path()).unwrap();
    let m = fake_model(&b, &sha);
    let no = AtomicBool::new(false);
    // Première tentative : connexion coupée à 1 Mo.
    let e = cache.fetch(&url, &m, &mut |_| {}, &no).unwrap_err();
    assert!(matches!(e, TranscribeError::Network(_)), "{e:?}");
    assert_eq!(cache.status(&m), ModelStatus::Partial(1_000_000));
    // Seconde : reprise à 1 Mo.
    let mut seen = Vec::new();
    let p = cache.fetch(&url, &m, &mut |p| seen.push(p), &no).unwrap();
    assert_eq!(ranges.load(Ordering::Relaxed), 1);
    assert_eq!(seen.first().unwrap().received, 1_000_000);
    assert!(seen.last().unwrap().verified);
    assert!(seen.windows(2).all(|w| w[0].received <= w[1].received));
    assert_eq!(std::fs::read(p).unwrap(), b);
    assert_eq!(cache.status(&m), ModelStatus::Ready);
}

#[test]
fn rejects_wrong_hash_and_honours_cancel() {
    let b = body();
    let (url, _) = serve(b.clone(), None);
    let dir = tempfile::tempdir().unwrap();
    let cache = ModelCache::new(dir.path()).unwrap();
    let m = fake_model(&b, &"0".repeat(64));
    let e = cache.fetch(&url, &m, &mut |_| {}, &AtomicBool::new(false)).unwrap_err();
    assert!(matches!(e, TranscribeError::HashMismatch { .. }));
    assert_eq!(cache.status(&m), ModelStatus::Absent, "fichier corrompu supprimé");

    let sha = hash_reader(&b[..]).unwrap();
    let m = fake_model(&b, &sha);
    let cancel = AtomicBool::new(false);
    let e = cache.fetch(&url, &m, &mut |p| {
        if p.received > 0 {
            cancel.store(true, Ordering::Relaxed);
        }
    }, &cancel);
    assert_eq!(e.unwrap_err(), TranscribeError::Cancelled);
    assert!(matches!(cache.status(&m), ModelStatus::Partial(_)));
    let mut bytes = Vec::new();
    std::fs::File::open(dir.path().join("ggml-fake.bin.part")).unwrap().read_to_end(&mut bytes).unwrap();
    assert_eq!(&b[..bytes.len()], &bytes[..]);
}
