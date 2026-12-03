//! Session d'enregistrement : PCM du micro → vumètre et avertissements → 48 kHz mono → Opus →
//! Ogg écrit seconde par seconde dans un flux durable, avec pauses (prises = segments) et
//! horloge audio pour horodater les ops (`audio_time`).
//!
//! Persistance (`persistance.md` §8) : un flux = des octets audio ajoutés au fil de l'eau +
//! une fiche [`StreamMeta`] (identifiant, note, heure de début, type MIME, durée, prises,
//! dernière mise à jour). Sur natif, [`crate::store::FileStreamStore`] ; sur le Web, la coquille
//! range les morceaux et la fiche dans IndexedDB (`audioStream`, `audioSegment`).
//!
//! Validation (§8.2) : à l'arrêt, un flux de **3 000 ms ou moins** est jeté ; sinon il devient
//! un asset (SHA-512) et une op `CreateRecording` ([`FinishedRecording::create_payload`]).
//! Au démarrage, les flux non validés dont la dernière mise à jour date de plus de **30 s**
//! sont réparés et validés de la même façon ([`crate::store`]).

use std::io;

use nb_model::entities::RecordingProps;
use nb_model::ids::AssetHash;
use nb_model::op::Payload;
use nb_model::values::{AssetMeta, RecordingSegment};
use sha2::{Digest, Sha512};

use crate::error::{AudioError, Result};
use crate::meter::{InputMonitor, InputWarning, LevelMeter};
use crate::ogg::{OggOpusWriter, MIME_OGG_OPUS};
use crate::opus::{OpusEncoder, OpusPacket};
use crate::pcm::{downmix_into, samples_to_ms, SAMPLE_RATE};
use crate::resample::Resampler;
use crate::tap::{pcm_tap, PcmTap, PcmTapReader, TapSet};
use crate::timeline::compact_segments;

/// Flux de cette durée ou moins : jetés à la validation.
pub const MIN_COMMIT_MS: u64 = 3_000;
/// Flux abandonnés depuis plus longtemps : récupérés au démarrage.
pub const STALE_STREAM_MS: i64 = 30_000;
/// Synchronisation disque toutes les N pages (≈ N secondes).
pub const FSYNC_EVERY_PAGES: u64 = 10;
/// Conseil iPad : recommencer un enregistrement au-delà d'une heure.
pub const LONG_RECORDING_TIP_MS: u64 = 3_600_000;
/// Préfixe des noms de fichier des enregistrements Dowze Note (sert à reconnaître l'audio importé).
pub const FILE_PREFIX: &str = "dowze-note-rec-";
/// Interpolation maximale de l'horloge audio entre deux blocs reçus.
const CLOCK_INTERPOLATION_MAX_MS: i64 = 100;

/// Fiche d'un flux en cours d'écriture.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct StreamMeta {
    /// Identifiant (UUID hexadécimal fourni par l'hôte).
    pub id: String,
    /// Note (identifiant textuel de l'hôte).
    pub note_id: String,
    /// Début sur l'horloge audio (ms Unix).
    pub start_time: i64,
    /// Type MIME de l'audio.
    pub mime: String,
    /// Prises (pauses/reprises), ms du fichier.
    pub takes: Vec<RecordingSegment>,
    /// Durée durable (ms).
    pub total_ms: u64,
    /// Dernière mise à jour (ms Unix).
    pub last_update: i64,
    /// Arrêt propre écrit.
    pub closed: bool,
}

impl StreamMeta {
    /// Sérialisation texte, une clé par ligne (tolérante aux lignes inconnues).
    pub fn to_text(&self) -> String {
        let mut s = String::from("dowze-note-audio-stream 1\n");
        s += &format!("id {}\nnote {}\nstart {}\nmime {}\ntotal {}\nupdate {}\nclosed {}\n", self.id, self.note_id, self.start_time, self.mime, self.total_ms, self.last_update, self.closed as u8);
        for t in &self.takes {
            s += &format!("take {} {}\n", t.start_ms, t.end_ms);
        }
        s
    }

    /// Lecture de [`StreamMeta::to_text`].
    pub fn from_text(text: &str) -> Option<StreamMeta> {
        let mut lines = text.lines();
        if !lines.next()?.starts_with("dowze-note-audio-stream") {
            return None;
        }
        let mut m = StreamMeta::default();
        for l in lines {
            let (k, v) = l.split_once(' ').unwrap_or((l, ""));
            match k {
                "id" => m.id = v.to_string(),
                "note" => m.note_id = v.to_string(),
                "start" => m.start_time = v.parse().ok()?,
                "mime" => m.mime = v.to_string(),
                "total" => m.total_ms = v.parse().unwrap_or(0),
                "update" => m.last_update = v.parse().unwrap_or(0),
                "closed" => m.closed = v == "1",
                "take" => {
                    let (a, b) = v.split_once(' ')?;
                    m.takes.push(RecordingSegment { start_ms: a.parse().ok()?, end_ms: b.parse().ok()? });
                }
                _ => {}
            }
        }
        (!m.id.is_empty()).then_some(m)
    }
}

/// Stockage durable d'un flux.
pub trait StreamStorage: Send {
    /// Ajoute des octets audio (une page Ogg ≈ 1 s).
    fn append_audio(&mut self, bytes: &[u8]) -> io::Result<()>;
    /// Synchronise sur disque (coupure de courant).
    fn sync(&mut self) -> io::Result<()>;
    /// Remplace la fiche (écriture atomique).
    fn write_meta(&mut self, meta: &StreamMeta) -> io::Result<()>;
}

/// Stockage en mémoire : morceaux à vider par l'hôte (IndexedDB sur le Web, tests).
#[derive(Clone, Debug, Default)]
pub struct MemoryStream {
    /// Morceaux non encore récupérés par [`MemoryStream::take_chunks`].
    pub chunks: Vec<Vec<u8>>,
    /// Tous les octets écrits.
    pub all: Vec<u8>,
    /// Dernière fiche.
    pub meta: Option<StreamMeta>,
}

impl MemoryStream {
    /// Récupère les morceaux en attente (la coquille Web les écrit par paquets de 10).
    pub fn take_chunks(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.chunks)
    }
}

impl StreamStorage for MemoryStream {
    fn append_audio(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.chunks.push(bytes.to_vec());
        self.all.extend_from_slice(bytes);
        Ok(())
    }

    fn sync(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn write_meta(&mut self, meta: &StreamMeta) -> io::Result<()> {
        self.meta = Some(meta.clone());
        Ok(())
    }
}

impl<T: StreamStorage + ?Sized> StreamStorage for Box<T> {
    fn append_audio(&mut self, bytes: &[u8]) -> io::Result<()> {
        (**self).append_audio(bytes)
    }
    fn sync(&mut self) -> io::Result<()> {
        (**self).sync()
    }
    fn write_meta(&mut self, meta: &StreamMeta) -> io::Result<()> {
        (**self).write_meta(meta)
    }
}

/// Adaptateur `Write` : une page Ogg (écrite puis vidée) = un morceau durable.
struct PageSink<S: StreamStorage> {
    storage: S,
    buf: Vec<u8>,
}

impl<S: StreamStorage> io::Write for PageSink<S> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if !self.buf.is_empty() {
            self.storage.append_audio(&self.buf)?;
            self.buf.clear();
        }
        Ok(())
    }
}

/// État d'une session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionState {
    /// Capture en cours.
    Recording,
    /// En pause (l'audio reçu est ignoré, le vumètre continue).
    Paused,
    /// Terminée.
    Stopped,
}

/// Enregistrement terminé, prêt à devenir un asset et une op.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinishedRecording {
    /// Fiche finale (prises bornées à la durée).
    pub meta: StreamMeta,
    /// Durée (ms).
    pub duration_ms: u64,
    /// Issu d'une récupération après plantage.
    pub recovered: bool,
}

impl FinishedRecording {
    /// À jeter (≤ 3 s) plutôt qu'à valider.
    pub fn should_discard(&self) -> bool {
        self.duration_ms <= MIN_COMMIT_MS
    }

    /// Segmentation à écrire (vide si une seule prise couvre tout).
    pub fn segments(&self) -> Vec<RecordingSegment> {
        let takes: Vec<RecordingSegment> = self
            .meta
            .takes
            .iter()
            .map(|t| RecordingSegment { start_ms: t.start_ms.min(self.duration_ms), end_ms: t.end_ms.min(self.duration_ms) })
            .filter(|t| t.end_ms > t.start_ms)
            .collect();
        compact_segments(&takes, self.duration_ms)
    }

    /// Nom de fichier de l'asset.
    pub fn file_name(&self) -> String {
        format!("{FILE_PREFIX}{}.ogg", self.meta.id)
    }

    /// Op `CreateRecording` (à valider **sans entrée d'annulation**, `persistance.md` §8.2).
    pub fn create_payload(&self, asset: AssetMeta, name: &str) -> Payload {
        Payload::CreateRecording(Box::new(RecordingProps {
            asset,
            start_time: self.meta.start_time,
            end_time: self.meta.start_time + self.duration_ms as i64,
            name: name.to_string(),
            segments: self.segments(),
            z: None,
        }))
    }
}

/// Métadonnées d'asset (SHA-512) d'octets audio.
pub fn asset_meta(bytes: &[u8], file_name: &str, mime: &str) -> AssetMeta {
    let digest: [u8; 64] = Sha512::digest(bytes).into();
    AssetMeta { hash: AssetHash::from_bytes(&digest), file_name: file_name.to_string(), mime_type: mime.to_string(), file_size: bytes.len() as u64 }
}

/// Session d'enregistrement.
pub struct RecordingSession<S: StreamStorage> {
    meta: StreamMeta,
    writer: Option<OggOpusWriter<PageSink<S>>>,
    encoder: OpusEncoder,
    resampler: Resampler,
    in_rate: u32,
    meter: LevelMeter,
    monitor: InputMonitor,
    warnings: Vec<InputWarning>,
    state: SessionState,
    take_start: u64,
    mono: Vec<f32>,
    pcm48: Vec<f32>,
    packets: Vec<OpusPacket>,
    pages_since_sync: u64,
    last_push_ms: i64,
    error: Option<String>,
    taps: TapSet,
}

impl<S: StreamStorage> std::fmt::Debug for RecordingSession<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecordingSession").field("meta", &self.meta).field("state", &self.state).finish()
    }
}

impl<S: StreamStorage> RecordingSession<S> {
    /// Ouvre un flux et écrit les en-têtes. `start_time` = horloge audio au démarrage (ms Unix).
    pub fn start(storage: S, id: &str, note_id: &str, start_time: i64, in_rate: u32) -> Result<Self> {
        let encoder = OpusEncoder::new()?;
        let start = start_time.to_string();
        let sink = PageSink { storage, buf: Vec::new() };
        let writer = OggOpusWriter::new(sink, stream_serial(id), encoder.pre_skip(), &[("ENCODER", "Dowze Note"), ("DOWZE_NOTE_START", &start)])?;
        let meta = StreamMeta {
            id: id.to_string(),
            note_id: note_id.to_string(),
            start_time,
            mime: MIME_OGG_OPUS.to_string(),
            takes: Vec::new(),
            total_ms: 0,
            last_update: start_time,
            closed: false,
        };
        let mut s = RecordingSession {
            meta,
            writer: Some(writer),
            encoder,
            resampler: Resampler::new(in_rate, SAMPLE_RATE),
            in_rate,
            meter: LevelMeter::new(SAMPLE_RATE),
            monitor: InputMonitor::new(SAMPLE_RATE),
            warnings: Vec::new(),
            state: SessionState::Recording,
            take_start: 0,
            mono: Vec::new(),
            pcm48: Vec::new(),
            packets: Vec::new(),
            pages_since_sync: 0,
            last_push_ms: start_time,
            error: None,
            taps: TapSet::default(),
        };
        s.write_meta()?;
        Ok(s)
    }

    /// Stockage (pour vider les morceaux en mémoire).
    pub fn storage_mut(&mut self) -> &mut S {
        // L'écrivain existe tant que la session n'est pas arrêtée (`stop` consomme la session).
        &mut self.writer.as_mut().expect("session active").sink_mut().storage
    }

    /// Abonne une prise PCM en direct (mono 48 kHz, blocs horodatés ; voir [`crate::tap`]).
    /// `capacity` en échantillons (allocation ici, jamais pendant la capture).
    pub fn subscribe_pcm(&mut self, capacity: usize) -> PcmTapReader {
        let (tap, reader) = pcm_tap(capacity);
        self.taps.add(tap);
        reader
    }

    /// Ajoute une prise créée ailleurs (fil de contrôle).
    pub fn attach_tap(&mut self, tap: PcmTap) {
        self.taps.add(tap);
    }

    /// Instant hôte du dernier bloc enregistré.
    pub fn last_push_ms(&self) -> i64 {
        self.last_push_ms
    }

    /// Fiche courante.
    pub fn meta(&self) -> &StreamMeta {
        &self.meta
    }

    /// État.
    pub fn state(&self) -> SessionState {
        self.state
    }

    /// Fréquence d'entrée.
    pub fn input_rate(&self) -> u32 {
        self.in_rate
    }

    /// Changement de périphérique ou de format d'entrée en cours de route.
    pub fn set_input_rate(&mut self, rate: u32) {
        if rate != self.in_rate {
            self.in_rate = rate;
            self.resampler = Resampler::new(rate, SAMPLE_RATE);
        }
    }

    /// Durée enregistrée (ms) : temps du minuteur.
    pub fn elapsed_ms(&self) -> u64 {
        samples_to_ms(self.encoder.samples_in())
    }

    /// Vumètre.
    pub fn meter(&self) -> &LevelMeter {
        &self.meter
    }

    /// Avertissements levés depuis le dernier appel.
    pub fn take_warnings(&mut self) -> Vec<InputWarning> {
        std::mem::take(&mut self.warnings)
    }

    /// Dernière erreur d'écriture (disque plein…).
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Horloge audio de la note à l'instant hôte `now_ms` : début + durée enregistrée (figée en
    /// pause), interpolée depuis le dernier bloc reçu. À passer à `Note::set_audio_time`.
    pub fn audio_clock(&self, now_ms: i64) -> i64 {
        let base = self.meta.start_time + self.elapsed_ms() as i64;
        if self.state == SessionState::Recording {
            base + (now_ms - self.last_push_ms).clamp(0, CLOCK_INTERPOLATION_MAX_MS)
        } else {
            base
        }
    }

    /// Ajoute du PCM entrelacé (`channels` canaux, fréquence d'entrée) reçu à `now_ms`.
    pub fn push(&mut self, interleaved: &[f32], channels: usize, now_ms: i64) -> Result<()> {
        if self.state == SessionState::Stopped {
            return Ok(());
        }
        self.mono.clear();
        downmix_into(interleaved, channels, &mut self.mono);
        self.pcm48.clear();
        self.resampler.process(&self.mono, &mut self.pcm48);
        self.meter.process(&self.pcm48);
        if self.state == SessionState::Paused {
            return Ok(());
        }
        self.last_push_ms = now_ms;
        self.monitor.process(&self.pcm48, &mut self.warnings);
        if !self.taps.is_empty() {
            let pos = self.encoder.samples_in();
            let clock = self.meta.start_time + (pos / crate::pcm::SAMPLES_PER_MS) as i64;
            self.taps.publish(pos, clock, &self.pcm48);
        }
        self.encoder.push(&self.pcm48, &mut self.packets)?;
        self.write_packets(now_ms)
    }

    fn write_packets(&mut self, now_ms: i64) -> Result<()> {
        let Some(w) = self.writer.as_mut() else { return Ok(()) };
        let mut pages = 0;
        for p in self.packets.drain(..) {
            if w.push(p)? {
                pages += 1;
            }
        }
        if pages > 0 {
            self.pages_since_sync += pages;
            if self.pages_since_sync >= FSYNC_EVERY_PAGES {
                self.pages_since_sync = 0;
                if let Err(e) = w.sink_mut().storage.sync() {
                    self.error = Some(e.to_string());
                }
            }
            self.meta.total_ms = samples_to_ms(w.durable_samples());
            self.meta.last_update = now_ms;
            self.write_meta()?;
        }
        Ok(())
    }

    fn current_takes(&self) -> Vec<RecordingSegment> {
        let mut t = self.meta.takes.clone();
        let end = self.elapsed_ms();
        if self.state == SessionState::Recording && end > self.take_start {
            t.push(RecordingSegment { start_ms: self.take_start, end_ms: end });
        }
        t
    }

    fn write_meta(&mut self) -> Result<()> {
        let mut m = self.meta.clone();
        m.takes = self.current_takes();
        if let Some(w) = self.writer.as_mut() {
            w.sink_mut().storage.write_meta(&m).map_err(AudioError::Io)?;
        }
        Ok(())
    }

    /// Pause : la prise courante devient un segment.
    pub fn pause(&mut self, now_ms: i64) -> Result<()> {
        if self.state != SessionState::Recording {
            return Ok(());
        }
        let end = self.elapsed_ms();
        if end > self.take_start {
            self.meta.takes.push(RecordingSegment { start_ms: self.take_start, end_ms: end });
        }
        self.state = SessionState::Paused;
        self.meta.last_update = now_ms;
        self.write_meta()
    }

    /// Reprise : nouvelle prise à la position courante du fichier.
    pub fn resume(&mut self, now_ms: i64) -> Result<()> {
        if self.state != SessionState::Paused {
            return Ok(());
        }
        self.take_start = self.elapsed_ms();
        self.state = SessionState::Recording;
        self.last_push_ms = now_ms;
        self.meta.last_update = now_ms;
        self.write_meta()
    }

    /// Arrêt : vide l'encodeur, écrit la page de fin, synchronise et ferme la fiche.
    pub fn stop(mut self, now_ms: i64) -> Result<(FinishedRecording, S)> {
        if self.state == SessionState::Recording {
            self.pause(now_ms)?;
        }
        self.state = SessionState::Stopped;
        self.taps.close();
        self.encoder.finish(&mut self.packets)?;
        let mut w = self.writer.take().ok_or_else(|| AudioError::InvalidArgument("session déjà arrêtée".into()))?;
        for p in self.packets.drain(..) {
            w.push(p)?;
        }
        let total = self.encoder.samples_in();
        let mut sink = w.finish(total)?;
        sink.storage.sync()?;
        let duration_ms = samples_to_ms(total);
        self.meta.total_ms = duration_ms;
        self.meta.last_update = now_ms;
        self.meta.closed = true;
        sink.storage.write_meta(&self.meta)?;
        Ok((FinishedRecording { meta: self.meta.clone(), duration_ms, recovered: false }, sink.storage))
    }
}

/// Numéro de série Ogg dérivé de l'identifiant du flux (FNV-1a).
pub fn stream_serial(id: &str) -> u32 {
    id.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// Répare les octets d'un flux interrompu et produit l'enregistrement à valider.
pub fn recover_stream(meta: &StreamMeta, bytes: &mut Vec<u8>) -> Result<FinishedRecording> {
    let r = crate::ogg::recover(bytes)?;
    let duration_ms = r.duration_ms();
    let mut m = meta.clone();
    m.total_ms = duration_ms;
    m.closed = true;
    // Prises bornées à l'audio réellement durable (la fiche peut être en avance d'une page),
    // puis la dernière prise prolongée jusqu'à la fin récupérée.
    m.takes = m
        .takes
        .iter()
        .map(|t| RecordingSegment { start_ms: t.start_ms.min(duration_ms), end_ms: t.end_ms.min(duration_ms) })
        .filter(|t| t.end_ms > t.start_ms)
        .collect();
    let covered = m.takes.last().map(|t| t.end_ms).unwrap_or(0);
    if covered < duration_ms {
        m.takes.push(RecordingSegment { start_ms: covered, end_ms: duration_ms });
    }
    Ok(FinishedRecording { meta: m, duration_ms, recovered: true })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm::synthetic_voice;

    #[test]
    fn meta_text_round_trip() {
        let m = StreamMeta {
            id: "abc".into(),
            note_id: "n1".into(),
            start_time: 1_700_000_000_000,
            mime: MIME_OGG_OPUS.into(),
            takes: vec![RecordingSegment { start_ms: 0, end_ms: 1500 }, RecordingSegment { start_ms: 1500, end_ms: 4000 }],
            total_ms: 4000,
            last_update: 1_700_000_004_000,
            closed: true,
        };
        assert_eq!(StreamMeta::from_text(&m.to_text()), Some(m.clone()));
        // Dernière ligne tronquée (écriture interrompue) : ignorée.
        let t = m.to_text();
        assert!(StreamMeta::from_text(&t[..t.len() - 3]).is_some());
    }

    #[test]
    fn pause_resume_timeline_math() {
        let t0 = 1_000_000;
        let mut s = RecordingSession::start(MemoryStream::default(), "s1", "n1", t0, 48_000).unwrap();
        let sec = synthetic_voice(48_000, 48_000, 0.4);
        s.push(&sec, 1, t0 + 1000).unwrap();
        s.push(&sec, 1, t0 + 2000).unwrap();
        assert_eq!(s.elapsed_ms(), 2000);
        assert_eq!(s.audio_clock(t0 + 2050), t0 + 2050);
        s.pause(t0 + 2000).unwrap();
        // Pendant la pause : l'audio est ignoré et l'horloge figée.
        s.push(&sec, 1, t0 + 3000).unwrap();
        assert_eq!(s.elapsed_ms(), 2000);
        assert_eq!(s.audio_clock(t0 + 9000), t0 + 2000);
        s.resume(t0 + 10_000).unwrap();
        s.push(&sec, 1, t0 + 11_000).unwrap();
        s.push(&sec, 1, t0 + 12_000).unwrap();
        // Interpolation bornée à 100 ms.
        assert_eq!(s.audio_clock(t0 + 20_000), t0 + 4000 + 100);
        let (fin, store) = s.stop(t0 + 12_000).unwrap();
        assert_eq!(fin.duration_ms, 4000);
        assert_eq!(fin.meta.takes, vec![RecordingSegment { start_ms: 0, end_ms: 2000 }, RecordingSegment { start_ms: 2000, end_ms: 4000 }]);
        assert_eq!(fin.segments().len(), 2);
        assert!(fin.meta.closed);
        assert_eq!(crate::ogg::duration_samples(&store.all), Some(4000 * 48));
        let asset = asset_meta(&store.all, &fin.file_name(), &fin.meta.mime);
        match fin.create_payload(asset, "Cours") {
            Payload::CreateRecording(p) => {
                assert_eq!((p.start_time, p.end_time), (t0, t0 + 4000));
                assert_eq!(p.asset.file_name, "dowze-note-rec-s1.ogg");
            }
            _ => unreachable!(),
        }
        assert!(!fin.should_discard());
    }

    #[test]
    fn short_recordings_are_discarded() {
        let mut s = RecordingSession::start(MemoryStream::default(), "s2", "n", 0, 48_000).unwrap();
        s.push(&vec![0.1; 48_000 * 3], 1, 3000).unwrap();
        let (fin, _) = s.stop(3000).unwrap();
        assert!(fin.should_discard());
        assert!(fin.segments().is_empty());
    }
}
