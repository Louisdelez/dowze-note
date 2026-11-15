//! Décodage en flux avec saut (symphonia + symphonia-opus, 100 % Rust) : Ogg/Opus, WebM/Opus,
//! MP4/M4A (AAC), MP3, WAV, FLAC, Vorbis. La lecture interne est **mono 48 kHz** (voix).

use std::sync::OnceLock;

use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::codecs::registry::CodecRegistry;
use symphonia::core::common::Tier;
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::{Time, TimeBase, Timestamp};

use crate::error::{AudioError, Result};
use crate::pcm::{downmix_into, samples_to_ms, SAMPLE_RATE};
use crate::resample::Resampler;

/// Pré-roulage avant un saut (ms).
pub const PREROLL_MS: i64 = 80;

fn codecs() -> &'static CodecRegistry {
    static REG: OnceLock<CodecRegistry> = OnceLock::new();
    REG.get_or_init(|| {
        let mut r = CodecRegistry::new();
        symphonia::default::register_enabled_codecs(&mut r);
        r.register_audio_decoder_at_tier::<symphonia_opus::OpusDecoder>(Tier::Fallback);
        r
    })
}

/// Indice de format pour la sonde (extension ou type MIME).
#[derive(Clone, Debug, Default)]
pub struct FormatHint {
    /// Extension sans point (`ogg`, `m4a`…).
    pub extension: Option<String>,
    /// Type MIME.
    pub mime: Option<String>,
}

impl FormatHint {
    /// Indice tiré d'un type MIME (`audio/webm;codecs=opus` → `webm`).
    pub fn from_mime(mime: &str) -> Self {
        let base = mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
        let ext = match base.as_str() {
            "audio/ogg" | "audio/opus" => Some("ogg"),
            "audio/webm" | "video/webm" => Some("webm"),
            "audio/mp4" | "audio/x-m4a" | "audio/m4a" | "video/mp4" => Some("m4a"),
            "audio/mpeg" | "audio/mp3" => Some("mp3"),
            "audio/wav" | "audio/x-wav" | "audio/wave" => Some("wav"),
            "audio/flac" => Some("flac"),
            _ => None,
        };
        FormatHint { extension: ext.map(String::from), mime: Some(base) }
    }
}

/// Lecteur en flux d'un fichier audio : PCM **mono 48 kHz**, saut à la milliseconde.
pub struct AudioReader {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    time_base: Option<TimeBase>,
    /// Délai d'encodeur (trames source) annoncé par la piste.
    delay: u64,
    src_rate: u32,
    channels: usize,
    duration_ms: Option<u64>,
    resampler: Resampler,
    scratch: Vec<f32>,
    mono: Vec<f32>,
    /// Échantillons 48 kHz prêts (non encore lus) et position du premier.
    ready: Vec<f32>,
    ready_head: usize,
    /// Position (échantillons 48 kHz) du prochain échantillon rendu par [`AudioReader::read`].
    position: u64,
    /// Horodatage (base de la piste, supposée en trames) en deçà duquel les trames décodées sont
    /// jetées : délai d'encodeur, puis cible du dernier saut.
    min_ts: i64,
    eof: bool,
}

impl std::fmt::Debug for AudioReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioReader")
            .field("src_rate", &self.src_rate)
            .field("channels", &self.channels)
            .field("duration_ms", &self.duration_ms)
            .field("position", &self.position)
            .finish()
    }
}

impl AudioReader {
    /// Ouvre un fichier.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_file(path: &std::path::Path) -> Result<Self> {
        let file = std::fs::File::open(path)?;
        let hint = FormatHint { extension: path.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()), mime: None };
        Self::open_source(Box::new(file), &hint)
    }

    /// Ouvre des octets en mémoire (asset, morceaux IndexedDB réassemblés…).
    pub fn open_bytes(bytes: Vec<u8>, hint: &FormatHint) -> Result<Self> {
        Self::open_source(Box::new(std::io::Cursor::new(bytes)), hint)
    }

    /// Ouvre une source quelconque.
    pub fn open_source(src: Box<dyn MediaSource>, hint: &FormatHint) -> Result<Self> {
        let mss = MediaSourceStream::new(src, Default::default());
        let mut h = Hint::new();
        if let Some(e) = &hint.extension {
            h.with_extension(e);
        }
        if let Some(m) = &hint.mime {
            h.mime_type(m);
        }
        let format = symphonia::default::get_probe()
            .probe(&h, mss, FormatOptions::default(), MetadataOptions::default())
            .map_err(|e| AudioError::UnsupportedFormat(e.to_string()))?;
        let track = format.default_track(TrackType::Audio).ok_or_else(|| AudioError::UnsupportedFormat("aucune piste audio".into()))?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(|| AudioError::UnsupportedFormat("paramètres audio absents".into()))?
            .clone();
        let track_id = track.id;
        let time_base = track.time_base;
        let delay = track.delay.unwrap_or(0) as u64;
        let src_rate = params.sample_rate.unwrap_or(SAMPLE_RATE);
        let channels = params.channels.as_ref().map(|c| c.count()).unwrap_or(1).max(1);
        let duration_ms = match (track.num_frames, track.duration, time_base) {
            (Some(n), _, _) => Some(n * 1000 / src_rate as u64),
            (None, Some(d), Some(tb)) => tb.calc_duration(d).map(|t| t.as_millis().max(0) as u64),
            _ => None,
        };
        let decoder = codecs()
            .make_audio_decoder(&params, &AudioDecoderOptions::default())
            .map_err(|e| AudioError::UnsupportedFormat(e.to_string()))?;
        Ok(AudioReader {
            format,
            decoder,
            track_id,
            time_base,
            delay,
            src_rate,
            channels,
            duration_ms,
            resampler: Resampler::new(src_rate, SAMPLE_RATE),
            scratch: Vec::new(),
            mono: Vec::new(),
            ready: Vec::new(),
            ready_head: 0,
            position: 0,
            min_ts: delay as i64,
            eof: false,
        })
    }

    /// Fréquence source.
    pub fn source_rate(&self) -> u32 {
        self.src_rate
    }

    /// Canaux source.
    pub fn source_channels(&self) -> usize {
        self.channels
    }

    /// Durée annoncée par le conteneur (ms), si connue.
    pub fn duration_ms(&self) -> Option<u64> {
        self.duration_ms
    }

    /// Position courante (échantillons 48 kHz).
    pub fn position(&self) -> u64 {
        self.position
    }

    /// Fin du flux atteinte et tampon vide.
    pub fn is_eof(&self) -> bool {
        self.eof && self.ready_head >= self.ready.len()
    }

    /// Lit jusqu'à `max` échantillons mono 48 kHz dans `out` ; renvoie le nombre lu (0 = fin).
    pub fn read(&mut self, out: &mut Vec<f32>, max: usize) -> Result<usize> {
        let mut got = 0;
        while got < max {
            if self.ready_head >= self.ready.len() {
                self.ready.clear();
                self.ready_head = 0;
                if self.eof || !self.fill()? {
                    break;
                }
                continue;
            }
            let n = (max - got).min(self.ready.len() - self.ready_head);
            out.extend_from_slice(&self.ready[self.ready_head..self.ready_head + n]);
            self.ready_head += n;
            got += n;
        }
        self.position += got as u64;
        Ok(got)
    }

    /// Décode le paquet suivant vers `ready`. `false` en fin de flux.
    fn fill(&mut self) -> Result<bool> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(p)) => p,
                Ok(None) => return self.finish_stream(),
                // Fichier tronqué (récupération après plantage) : fin propre.
                Err(SymError::IoError(_)) => return self.finish_stream(),
                Err(e) => return Err(e.into()),
            };
            if packet.track_id != self.track_id {
                continue;
            }
            let (mut trim_start, trim_end) = (packet.trim_start.get() as usize, packet.trim_end.get() as usize);
            // Délai d'encodeur (Ogg Opus : `pre-skip`, AAC : amorce) : les trames dont
            // l'horodatage précède `delay` ne sont pas présentées (horodatage négatif compris).
            // Après un saut, `min_ts` est l'horodatage demandé : même mécanisme.
            let pts = packet.pts.get();
            if pts < self.min_ts {
                trim_start = trim_start.max(usize::try_from(self.min_ts - pts).unwrap_or(usize::MAX));
            }
            let buf = match self.decoder.decode(&packet) {
                Ok(b) => b,
                Err(SymError::DecodeError(_)) => continue, // paquet abîmé : on l'ignore
                Err(e) => return Err(e.into()),
            };
            let frames = buf.frames();
            let ch = buf.spec().channels().count().max(1);
            buf.copy_to_vec_interleaved(&mut self.scratch);
            let start = trim_start.min(frames);
            let end = frames.saturating_sub(trim_end).max(start);
            let slice = &self.scratch[start * ch..end * ch];
            if slice.is_empty() {
                continue;
            }
            self.mono.clear();
            downmix_into(slice, ch, &mut self.mono);
            self.resampler.process(&self.mono, &mut self.ready);
            if !self.ready.is_empty() {
                return Ok(true);
            }
        }
    }

    fn finish_stream(&mut self) -> Result<bool> {
        self.eof = true;
        self.resampler.flush(&mut self.ready);
        Ok(!self.ready.is_empty())
    }

    /// Saute à `ms` (précis à l'échantillon près pour Ogg, WebM, WAV, MP4).
    pub fn seek_ms(&mut self, ms: u64) -> Result<()> {
        let time = Time::try_from_secs_f64(ms as f64 / 1000.0).ok_or_else(|| AudioError::InvalidArgument("instant hors bornes".into()))?;
        self.ready.clear();
        self.ready_head = 0;
        self.resampler.reset();
        self.eof = false;
        // Horodatage cible dans la base de la piste, décalé du délai d'encodeur.
        let target = match self.time_base {
            Some(tb) => tb.calc_timestamp(time).map(|t| t.get()).unwrap_or(0),
            None => (ms * self.src_rate as u64 / 1000) as i64,
        };
        // Pré-roulage de 80 ms (RFC 7845 §4.6) : le décodeur se recale avant la cible.
        let target = target + self.delay as i64;
        let preroll = (self.src_rate as i64 * PREROLL_MS) / 1000;
        let to = SeekTo::Timestamp { ts: Timestamp::new((target - preroll).max(0)), track_id: self.track_id };
        match self.format.seek(SeekMode::Accurate, to) {
            Ok(to) => {
                self.decoder.reset();
                let _ = to;
                self.min_ts = target;
                self.position = crate::pcm::ms_to_samples(ms);
                Ok(())
            }
            Err(SymError::SeekError(_)) | Err(SymError::IoError(_)) => {
                // Au-delà de la fin : position en fin de flux.
                self.eof = true;
                self.position = crate::pcm::ms_to_samples(ms);
                Ok(())
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Décode tout le fichier (mono 48 kHz). Réservé aux courts fichiers et aux tests.
    pub fn read_all(&mut self) -> Result<Vec<f32>> {
        let mut out = Vec::new();
        while self.read(&mut out, 48_000)? > 0 {}
        Ok(out)
    }

    /// Position courante (ms).
    pub fn position_ms(&self) -> u64 {
        samples_to_ms(self.position)
    }
}

/// Raccourci : décode un fichier entier en mono 48 kHz.
#[cfg(not(target_arch = "wasm32"))]
pub fn decode_file(path: &std::path::Path) -> Result<Vec<f32>> {
    AudioReader::open_file(path)?.read_all()
}

/// Horodatage symphonia → u64 (aide pour les tests d'intégration).
pub fn ts_to_u64(ts: Timestamp) -> u64 {
    ts.get().max(0) as u64
}
