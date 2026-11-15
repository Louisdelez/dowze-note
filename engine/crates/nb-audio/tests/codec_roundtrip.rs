//! Aller-retour encodage Opus (ropus) → Ogg → décodage (symphonia-opus), saut précis,
//! récupération d'un fichier tronqué.

use nb_audio::decode::{AudioReader, FormatHint};
use nb_audio::ogg::{self, OggOpusWriter, MIME_OGG_OPUS};
use nb_audio::opus::OpusEncoder;
use nb_audio::pcm::{sine, synthetic_voice, SAMPLE_RATE};

fn encode(pcm: &[f32]) -> Vec<u8> {
    let mut enc = OpusEncoder::new().unwrap();
    let mut w = OggOpusWriter::new(Vec::new(), 42, enc.pre_skip(), &[("TITLE", "test")]).unwrap();
    let mut packets = Vec::new();
    for chunk in pcm.chunks(4410) {
        enc.push(chunk, &mut packets).unwrap();
        for p in packets.drain(..) {
            w.push(p).unwrap();
        }
    }
    enc.finish(&mut packets).unwrap();
    for p in packets.drain(..) {
        w.push(p).unwrap();
    }
    w.finish(enc.samples_in()).unwrap()
}

/// Corrélation normalisée maximale sur un petit décalage (le codec peut décaler d'un
/// échantillon ou deux selon les réglages).
fn best_correlation(a: &[f32], b: &[f32]) -> f32 {
    let mut best = -1.0f32;
    for lag in -8i64..=8 {
        let (mut ab, mut aa, mut bb) = (0f64, 0f64, 0f64);
        let end = a.len().min(b.len()) - 1300;
        for (i, &x) in a.iter().enumerate().take(end).skip(1300) {
            let j = i as i64 + lag;
            let (x, y) = (x as f64, b[j as usize] as f64);
            ab += x * y;
            aa += x * x;
            bb += y * y;
        }
        best = best.max((ab / (aa.sqrt() * bb.sqrt() + 1e-12)) as f32);
    }
    best
}

#[test]
fn encode_decode_round_trip() {
    let pcm = synthetic_voice(SAMPLE_RATE, SAMPLE_RATE as usize * 3, 0.5);
    let bytes = encode(&pcm);
    // ~64 kbit/s : 3 s ≈ 24 ko (VBR, en-têtes compris).
    assert!(bytes.len() > 8_000 && bytes.len() < 40_000, "{} octets", bytes.len());
    assert_eq!(ogg::duration_samples(&bytes), Some(pcm.len() as u64));
    let mut r = AudioReader::open_bytes(bytes, &FormatHint::from_mime(MIME_OGG_OPUS)).unwrap();
    assert_eq!(r.source_rate(), 48_000);
    let out = r.read_all().unwrap();
    // Longueur exacte grâce au pre-skip et à la granule de fin.
    assert_eq!(out.len(), pcm.len(), "décodé {} attendu {}", out.len(), pcm.len());
    let c = best_correlation(&pcm, &out);
    assert!(c > 0.9, "corrélation {c}");
}

#[test]
fn seek_is_sample_accurate() {
    // Rampe de fréquences : chaque position a une signature unique.
    let pcm: Vec<f32> = (0..SAMPLE_RATE as usize * 4)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            0.4 * (2.0 * std::f32::consts::PI * (200.0 + 50.0 * t) * t).sin()
        })
        .collect();
    let bytes = encode(&pcm);
    let mut r = AudioReader::open_bytes(bytes.clone(), &FormatHint::from_mime(MIME_OGG_OPUS)).unwrap();
    let full = r.read_all().unwrap();
    let mut r = AudioReader::open_bytes(bytes, &FormatHint::from_mime(MIME_OGG_OPUS)).unwrap();
    r.seek_ms(2_500).unwrap();
    assert_eq!(r.position(), 120_000);
    let mut part = Vec::new();
    r.read(&mut part, 4_800).unwrap();
    let reference = &full[120_000..124_800];
    let err = part.iter().zip(reference).map(|(a, b)| (a - b).abs()).fold(0f32, f32::max);
    assert!(err < 0.05, "écart après saut {err}");
}

#[test]
fn truncated_file_recovers_to_last_page() {
    let pcm = sine(330.0, 0.3, SAMPLE_RATE, SAMPLE_RATE as usize * 5);
    let mut bytes = encode(&pcm);
    // Plantage simulé : on coupe 37 % de la fin, au milieu d'une page.
    let cut = bytes.len() * 63 / 100;
    bytes.truncate(cut);
    let rec = ogg::recover(&mut bytes).unwrap();
    assert!(rec.eos_patched);
    assert!(rec.duration_ms() >= 2_000 && rec.duration_ms() <= 3_200, "{} ms", rec.duration_ms());
    let mut r = AudioReader::open_bytes(bytes, &FormatHint::from_mime(MIME_OGG_OPUS)).unwrap();
    let out = r.read_all().unwrap();
    assert_eq!(out.len() as u64, rec.samples);
}
