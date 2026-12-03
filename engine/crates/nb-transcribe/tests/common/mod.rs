//! Outils des tests de bout en bout : audio de test (voix de synthèse macOS `say`), modèles
//! téléchargés dans le dossier ignoré par git `models/`.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use nb_transcribe::download::ModelCache;
use nb_transcribe::models;

pub const FR_TEXT: &str = "Bonjour à tous. Aujourd'hui, nous allons étudier la photosynthèse. Les plantes utilisent la lumière du soleil pour transformer le dioxyde de carbone et l'eau en glucose. Cette réaction libère de l'oxygène dans l'atmosphère. Elle se déroule principalement dans les feuilles, à l'intérieur de petits organites appelés chloroplastes. La chlorophylle, un pigment vert, absorbe surtout la lumière rouge et la lumière bleue. Pour le prochain cours, lisez le chapitre trois et préparez les exercices de la page quarante-deux. N'oubliez pas que l'examen aura lieu le douze décembre. Si vous avez des questions, écrivez-moi avant vendredi.";

pub const EN_TEXT: &str = "Good morning everyone. Today we will talk about the history of the printing press. Around fourteen fifty, Johannes Gutenberg combined movable metal type with an oil based ink and a wooden press. Books became cheaper and faster to produce, and ideas spread across Europe within a few decades. Literacy rates slowly increased, and scientists could share their results with colleagues in distant cities. For next week, please read the second chapter and write a short summary of the main arguments. Remember that the midterm exam is on the fourth of November. If anything is unclear, send me an email before Friday.";

pub fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn testdata() -> PathBuf {
    let d = crate_dir().join("testdata");
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// WAV 16 kHz mono par `say` (macOS), mis en cache dans `testdata/`. `None` si `say` manque.
pub fn say_wav(name: &str, voice: &str, text: &str) -> Option<PathBuf> {
    let path = testdata().join(format!("{name}.wav"));
    if path.exists() {
        return Some(path);
    }
    let tmp = testdata().join(format!("{name}.tmp.wav"));
    let ok = std::process::Command::new("say").args(["-v", voice, "-o"]).arg(&tmp).arg("--data-format=LEI16@16000").arg(text).status().ok()?.success();
    if !ok {
        return None;
    }
    std::fs::rename(&tmp, &path).ok()?;
    Some(path)
}

/// PCM 16 kHz d'un WAV.
pub fn read_wav_16k(path: &Path) -> Vec<f32> {
    use nb_transcribe::pcm::AudioSource;
    let mut a = nb_transcribe::pcm::EncodedAudio::open_file(path).unwrap();
    let d = a.duration_ms();
    a.read_16k(0, d).unwrap()
}

/// Ogg/Opus de Dowze Note (encodeur `nb-audio`, 64 kbit/s, 48 kHz) à partir d'un PCM 16 kHz.
pub fn encode_ogg(pcm16k: &[f32]) -> Vec<u8> {
    use nb_audio::ogg::OggOpusWriter;
    use nb_audio::opus::OpusEncoder;
    let pcm48 = nb_audio::resample::Resampler::convert(pcm16k, 16_000, 48_000);
    let mut enc = OpusEncoder::new().unwrap();
    let mut w = OggOpusWriter::new(Vec::new(), 99, enc.pre_skip(), &[]).unwrap();
    let mut packets = Vec::new();
    for c in pcm48.chunks(4800) {
        enc.push(c, &mut packets).unwrap();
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

/// SHA-512 hexadécimal (clé d'une transcription).
pub fn sha512_hex(bytes: &[u8]) -> String {
    nb_ntb::archive::sha512(bytes).to_string().to_ascii_lowercase()
}

/// Modèle de test : téléchargé au besoin dans `models/` (vérifié par SHA-256).
pub fn model(id: &str) -> PathBuf {
    let cache = ModelCache::new(crate_dir().join("models")).unwrap();
    let m = models::find(id).unwrap();
    let mut last = 0u64;
    cache
        .ensure(
            m,
            &mut |p| {
                if p.received - last > 20_000_000 || p.verified {
                    last = p.received;
                    eprintln!("modèle {id} : {} / {} Mo{}", p.received / 1_000_000, p.total / 1_000_000, if p.verified { " (vérifié)" } else { "" });
                }
            },
            &AtomicBool::new(false),
        )
        .unwrap()
}

/// Temps CPU du processus (ms, tous fils confondus).
pub fn cpu_ms() -> u64 {
    // SAFETY : `getrusage` remplit la structure fournie.
    unsafe {
        let mut u: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut u);
        let t = |v: libc::timeval| v.tv_sec as u64 * 1000 + v.tv_usec as u64 / 1000;
        t(u.ru_utime) + t(u.ru_stime)
    }
}

/// Charge moyenne sur 1 min et nombre de cœurs logiques (les mesures de temps réel n'ont de
/// sens que sur une machine peu chargée).
pub fn load() -> (f64, usize) {
    let mut l = [0f64; 3];
    // SAFETY : tableau de 3 doubles.
    unsafe { libc::getloadavg(l.as_mut_ptr(), 3) };
    (l[0], std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1))
}
