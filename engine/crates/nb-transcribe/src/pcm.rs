//! Audio vers PCM mono 16 kHz (format d'entrée de whisper).
//!
//! * [`AudioSource`] : audio d'un enregistrement lu par fenêtres (la transcription après coup
//!   avance par morceaux et ne garde jamais tout le fichier décodé en mémoire : 1 h = 230 Mo en
//!   `f32` à 16 kHz) ;
//! * [`MemoryAudio`] : PCM déjà en mémoire (tests, direct) ;
//! * [`EncodedAudio`] : fichier encodé (Ogg/Opus de Dowze Note, WebM, M4A, MP3, WAV, FLAC) décodé par
//!   `nb-audio` (symphonia) puis rééchantillonné ;
//! * [`OggTail`] : lecture **incrémentale** d'un flux Ogg/Opus en cours d'écriture (le fichier
//!   `<id>.ogg` de `nb-audio`, une page par seconde) : décode les nouvelles pages complètes à
//!   16 kHz directement (ropus), sans relire le fichier.
//! * [`Resampler16k`] : conversion en flux de n'importe quelle fréquence / nombre de canaux.

use nb_audio::decode::{AudioReader, FormatHint};
use nb_audio::resample::Resampler;

use crate::error::{Result, TranscribeError};

/// Fréquence d'entrée de whisper.
pub const WHISPER_RATE: u32 = 16_000;
/// Échantillons par ms à 16 kHz.
pub const SAMPLES_PER_MS: u64 = 16;

/// ms → échantillons à 16 kHz.
pub fn ms_to_samples(ms: u64) -> usize {
    (ms * SAMPLES_PER_MS) as usize
}

/// Échantillons à 16 kHz → ms.
pub fn samples_to_ms(n: usize) -> u64 {
    n as u64 / SAMPLES_PER_MS
}

/// Audio lu par fenêtres, à 16 kHz mono.
pub trait AudioSource: Send {
    /// Durée totale (ms).
    fn duration_ms(&self) -> u64;
    /// `[start_ms, start_ms + len_ms)` à 16 kHz mono (plus court à la fin).
    fn read_16k(&mut self, start_ms: u64, len_ms: u64) -> Result<Vec<f32>>;
}

/// PCM 16 kHz en mémoire.
#[derive(Clone, Debug, Default)]
pub struct MemoryAudio {
    /// Échantillons mono 16 kHz.
    pub pcm: Vec<f32>,
}

impl MemoryAudio {
    /// Depuis un PCM mono à `rate` Hz.
    pub fn from_mono(pcm: &[f32], rate: u32) -> Self {
        MemoryAudio { pcm: if rate == WHISPER_RATE { pcm.to_vec() } else { Resampler::convert(pcm, rate, WHISPER_RATE) } }
    }
}

impl AudioSource for MemoryAudio {
    fn duration_ms(&self) -> u64 {
        samples_to_ms(self.pcm.len())
    }

    fn read_16k(&mut self, start_ms: u64, len_ms: u64) -> Result<Vec<f32>> {
        let a = ms_to_samples(start_ms).min(self.pcm.len());
        let b = ms_to_samples(start_ms + len_ms).min(self.pcm.len());
        Ok(self.pcm[a..b].to_vec())
    }
}

/// Fichier audio encodé, décodé à la demande par fenêtres (saut précis de `nb-audio`).
pub struct EncodedAudio {
    reader: AudioReader,
    duration_ms: u64,
}

impl std::fmt::Debug for EncodedAudio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncodedAudio").field("duration_ms", &self.duration_ms).finish()
    }
}

impl EncodedAudio {
    /// Ouvre des octets (asset) avec leur type MIME.
    pub fn open_bytes(bytes: Vec<u8>, mime: &str) -> Result<Self> {
        let mut reader = AudioReader::open_bytes(bytes.clone(), &FormatHint::from_mime(mime))?;
        let duration_ms = match reader.duration_ms() {
            Some(d) => d,
            None => {
                // Durée inconnue (flux sans index) : décoder une fois pour la mesurer.
                let n = reader.read_all()?.len() as u64;
                reader = AudioReader::open_bytes(bytes, &FormatHint::from_mime(mime))?;
                n / 48
            }
        };
        Ok(EncodedAudio { reader, duration_ms })
    }

    /// Ouvre un fichier (le type est deviné par l'extension).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_file(path: &std::path::Path) -> Result<Self> {
        let mut reader = AudioReader::open_file(path)?;
        let duration_ms = match reader.duration_ms() {
            Some(d) => d,
            None => {
                let n = reader.read_all()?.len() as u64;
                reader = AudioReader::open_file(path)?;
                n / 48
            }
        };
        Ok(EncodedAudio { reader, duration_ms })
    }
}

impl AudioSource for EncodedAudio {
    fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    fn read_16k(&mut self, start_ms: u64, len_ms: u64) -> Result<Vec<f32>> {
        self.reader.seek_ms(start_ms)?;
        let want = (len_ms * 48) as usize;
        let mut pcm48 = Vec::with_capacity(want);
        while pcm48.len() < want {
            let max = (want - pcm48.len()).min(48_000);
            if self.reader.read(&mut pcm48, max)? == 0 {
                break;
            }
        }
        Ok(Resampler::convert(&pcm48, 48_000, WHISPER_RATE))
    }
}

/// Conversion en flux vers 16 kHz mono (capture, quelle que soit la fréquence du micro).
#[derive(Debug)]
pub struct Resampler16k {
    inner: Resampler,
    mono: Vec<f32>,
}

impl Resampler16k {
    /// Depuis `rate` Hz.
    pub fn new(rate: u32) -> Self {
        Resampler16k { inner: Resampler::new(rate, WHISPER_RATE), mono: Vec::new() }
    }

    /// Fréquence d'entrée.
    pub fn in_rate(&self) -> u32 {
        self.inner.in_rate()
    }

    /// Convertit un bloc entrelacé ; ajoute le résultat à `out`.
    pub fn process(&mut self, interleaved: &[f32], channels: usize, out: &mut Vec<f32>) {
        self.mono.clear();
        nb_audio::pcm::downmix_into(interleaved, channels.max(1), &mut self.mono);
        if self.inner.is_identity() {
            out.extend_from_slice(&self.mono);
        } else {
            self.inner.process(&self.mono, out);
        }
    }
}

/// Lecteur incrémental d'un fichier Ogg/Opus qui grandit (capture en cours de `nb-audio`).
///
/// Seules les pages **complètes et valides** (CRC) sont consommées ; une page en cours
/// d'écriture est relue au prochain appel. Le décodage se fait directement à 16 kHz (Opus sait
/// produire 8/12/16/24/48 kHz), en retirant `pre-skip`.
pub struct OggTail {
    path: std::path::PathBuf,
    offset: u64,
    pending: Vec<u8>,
    partial: Vec<u8>,
    packets_seen: u64,
    decoder: Option<ropus::Decoder>,
    skip_left: usize,
    out_buf: Vec<f32>,
    decoded_samples: u64,
}

impl std::fmt::Debug for OggTail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OggTail").field("path", &self.path).field("offset", &self.offset).field("decoded_samples", &self.decoded_samples).finish()
    }
}

impl OggTail {
    /// Suit `path` depuis le début.
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        OggTail { path: path.into(), offset: 0, pending: Vec::new(), partial: Vec::new(), packets_seen: 0, decoder: None, skip_left: 0, out_buf: vec![0.0; 1920], decoded_samples: 0 }
    }

    /// Échantillons 16 kHz produits jusqu'ici.
    pub fn decoded_samples(&self) -> u64 {
        self.decoded_samples
    }

    /// Lit les octets ajoutés depuis le dernier appel et renvoie le PCM 16 kHz des nouvelles
    /// pages complètes (vide si rien de neuf).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll(&mut self) -> Result<Vec<f32>> {
        use std::io::{Read, Seek, SeekFrom};
        let mut f = match std::fs::File::open(&self.path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        f.seek(SeekFrom::Start(self.offset))?;
        let mut fresh = Vec::new();
        f.read_to_end(&mut fresh)?;
        self.offset += fresh.len() as u64;
        Ok(self.push_bytes(&fresh))
    }

    /// Ajoute des octets du flux (Web : morceaux `MemoryStream` ; tests) et décode les pages
    /// complètes.
    pub fn push_bytes(&mut self, bytes: &[u8]) -> Vec<f32> {
        let mut pending = std::mem::take(&mut self.pending);
        pending.extend_from_slice(bytes);
        let pages = nb_audio::ogg::scan_pages(&pending);
        let consumed = pages.last().map_or(0, |p| p.offset + p.len);
        let mut out = Vec::new();
        for p in &pages {
            let h = &pending[p.offset..p.offset + p.len];
            let nseg = h[26] as usize;
            let lacing = h[27..27 + nseg].to_vec();
            let mut pos = 27 + nseg;
            for l in lacing {
                self.partial.extend_from_slice(&h[pos..pos + l as usize]);
                pos += l as usize;
                if l < 255 {
                    let packet = std::mem::take(&mut self.partial);
                    self.packet(&packet, &mut out);
                }
            }
        }
        pending.drain(..consumed);
        self.pending = pending;
        out
    }

    fn packet(&mut self, packet: &[u8], out: &mut Vec<f32>) {
        self.packets_seen += 1;
        match self.packets_seen {
            1 => {
                let (_, pre_skip) = nb_audio::opus::parse_opus_head(packet).unwrap_or((1, 312));
                self.skip_left = (pre_skip as usize).div_ceil(3);
                self.decoder = ropus::Decoder::new(WHISPER_RATE, ropus::Channels::Mono).ok();
            }
            2 => {} // OpusTags
            _ => {
                let Some(dec) = self.decoder.as_mut() else { return };
                let Ok(n) = dec.decode_float(packet, &mut self.out_buf, ropus::DecodeMode::Normal) else { return };
                let skip = self.skip_left.min(n);
                self.skip_left -= skip;
                out.extend_from_slice(&self.out_buf[skip..n]);
                self.decoded_samples += (n - skip) as u64;
            }
        }
    }
}

/// Rejette une source vide (`no_speech` sans même lancer le moteur).
pub fn ensure_audio(src: &dyn AudioSource) -> Result<()> {
    if src.duration_ms() == 0 {
        return Err(TranscribeError::Audio("enregistrement vide".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_audio::ogg::OggOpusWriter;
    use nb_audio::opus::OpusEncoder;

    fn encode(pcm48: &[f32]) -> Vec<u8> {
        let mut enc = OpusEncoder::new().unwrap();
        let mut w = OggOpusWriter::new(Vec::new(), 7, enc.pre_skip(), &[]).unwrap();
        let mut packets = Vec::new();
        for c in pcm48.chunks(960) {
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

    #[test]
    fn ogg_tail_decodes_incrementally_like_full_decode() {
        let pcm48 = nb_audio::pcm::synthetic_voice(48_000, 48_000 * 3, 0.4);
        let bytes = encode(&pcm48);
        // Octets livrés par petits morceaux arbitraires (pages coupées).
        let mut tail = OggTail::new("/nonexistent");
        let mut got = Vec::new();
        for c in bytes.chunks(777) {
            got.extend(tail.push_bytes(c));
        }
        // 3 s à 16 kHz (à la dernière trame près : la fin est rognée par la granule, pas ici).
        assert!((got.len() as i64 - 48_000).abs() <= 320 + 104, "{}", got.len());
        let full = EncodedAudio::open_bytes(bytes, nb_audio::ogg::MIME_OGG_OPUS).unwrap().read_16k(0, 3000).unwrap();
        let n = full.len().min(got.len()) - 400;
        let (mut ab, mut aa, mut bb) = (0f64, 0f64, 0f64);
        for i in 200..n {
            ab += (full[i] * got[i]) as f64;
            aa += (full[i] * full[i]) as f64;
            bb += (got[i] * got[i]) as f64;
        }
        let corr = ab / (aa.sqrt() * bb.sqrt());
        assert!(corr > 0.8, "corrélation {corr}");
    }

    #[test]
    fn memory_audio_windows() {
        let mut m = MemoryAudio::from_mono(&vec![0.1; 48_000], 48_000);
        assert_eq!(m.duration_ms(), 1000);
        assert_eq!(m.read_16k(500, 1000).unwrap().len(), 8000);
    }
}
