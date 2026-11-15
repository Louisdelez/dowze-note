//! Moteur de lecture (sans E/S matérielle) : frise de plusieurs enregistrements, saut, ±N s,
//! vitesse 0,5–2× sans changement de hauteur, égaliseur et amplification de la voix, sortie à
//! la fréquence du périphérique.
//!
//! Le moteur est « tiré » : la sortie audio (cpal, WebAudio, test) appelle [`PlaybackEngine::render`].
//! Sur natif, [`crate::output`] le fait tourner dans un fil d'alimentation.

use std::collections::HashMap;

use nb_model::ids::EntityId;

use crate::decode::AudioReader;
use crate::dsp::{Equalizer, VoiceBoost};
use crate::error::Result;
use crate::pcm::{ms_to_samples, samples_to_ms, upmix, SAMPLES_PER_MS, SAMPLE_RATE};
use crate::resample::Resampler;
use crate::stretch::Wsola;
use crate::timeline::{RecordingInfo, Timeline};

/// Saut des boutons ±10 s (iPad, écran 26 §4.2 ; le cahier des charges du lot parlait de 15 s :
/// réglable par [`PlaybackEngine::skip`]).
pub const SKIP_BUTTON_MS: i64 = 10_000;
/// Flèches de la frise Web : ±5 s.
pub const SKIP_ARROW_MS: i64 = 5_000;
/// Page↑ / Page↓ de la frise Web : ±30 s.
pub const SKIP_PAGE_MS: i64 = 30_000;

/// Ouvre le lecteur d'un enregistrement (asset local, octets IndexedDB…).
pub trait AudioOpener: Send {
    /// Ouvre l'audio de `rec`.
    fn open(&mut self, rec: &RecordingInfo) -> Result<AudioReader>;
}

impl<F: FnMut(&RecordingInfo) -> Result<AudioReader> + Send> AudioOpener for F {
    fn open(&mut self, rec: &RecordingInfo) -> Result<AudioReader> {
        self(rec)
    }
}

/// Alimente l'étireur en PCM 48 kHz en suivant la frise.
struct Feeder {
    timeline: Timeline,
    opener: Box<dyn AudioOpener>,
    readers: HashMap<EntityId, AudioReader>,
    /// Position de lecture de la source (échantillons de frise).
    cursor: u64,
    last_error: Option<String>,
}

impl Feeder {
    fn total(&self) -> u64 {
        ms_to_samples(self.timeline.total_ms())
    }

    /// Ajoute au plus `max` échantillons à `buf` ; 0 en fin de frise.
    fn read(&mut self, buf: &mut Vec<f32>, max: usize) -> usize {
        let total = self.total();
        let mut got = 0;
        while got < max && self.cursor < total {
            let Some(loc) = self.timeline.locate(samples_to_ms(self.cursor)) else { break };
            let clip = self.timeline.clips[loc.clip];
            let clip_start = ms_to_samples(clip.timeline_start_ms);
            let clip_end = ms_to_samples(clip.timeline_end_ms());
            if self.cursor >= clip_end {
                // Arrondi à la milliseconde : passer au morceau suivant.
                self.cursor = clip_end.max(self.cursor);
                if loc.clip + 1 >= self.timeline.clips.len() {
                    break;
                }
                self.cursor = ms_to_samples(self.timeline.clips[loc.clip + 1].timeline_start_ms);
                continue;
            }
            let file_pos = ms_to_samples(clip.file_start_ms) + (self.cursor - clip_start);
            let want = ((max - got) as u64).min(clip_end - self.cursor) as usize;
            let n = self.read_recording(loc.recording, file_pos, buf, want);
            // Fichier plus court que ses métadonnées (ou illisible) : silence jusqu'à la fin du morceau.
            let n = if n == 0 {
                buf.resize(buf.len() + want, 0.0);
                want
            } else {
                n
            };
            self.cursor += n as u64;
            got += n;
        }
        got
    }

    fn read_recording(&mut self, rec: usize, file_pos: u64, buf: &mut Vec<f32>, want: usize) -> usize {
        let info = &self.timeline.recordings[rec];
        let id = info.id;
        if !self.readers.contains_key(&id) {
            match self.opener.open(info) {
                Ok(r) => {
                    // Au plus deux lecteurs ouverts (morceau courant et précédent).
                    if self.readers.len() >= 2 {
                        self.readers.clear();
                    }
                    self.readers.insert(id, r);
                }
                Err(e) => {
                    self.last_error = Some(e.to_string());
                    return 0;
                }
            }
        }
        let Some(r) = self.readers.get_mut(&id) else { return 0 };
        if r.position() != file_pos {
            // Saut à la milliseconde, puis on jette le reste pour être exact à l'échantillon.
            let ms = file_pos / SAMPLES_PER_MS;
            if let Err(e) = r.seek_ms(ms) {
                self.last_error = Some(e.to_string());
                return 0;
            }
            let mut skip = Vec::new();
            let extra = (file_pos - r.position()) as usize;
            if extra > 0 && r.read(&mut skip, extra).is_err() {
                return 0;
            }
        }
        match r.read(buf, want) {
            Ok(n) => n,
            Err(e) => {
                self.last_error = Some(e.to_string());
                0
            }
        }
    }
}

/// Moteur de lecture.
pub struct PlaybackEngine {
    feeder: Feeder,
    wsola: Wsola,
    eq: Equalizer,
    boost: VoiceBoost,
    out_rate: u32,
    out_rs: Resampler,
    fifo: Vec<f32>,
    fifo_head: usize,
    mono: Vec<f32>,
    block: Vec<f32>,
    playing: bool,
    ended: bool,
}

impl std::fmt::Debug for PlaybackEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlaybackEngine")
            .field("position_ms", &self.position_ms())
            .field("duration_ms", &self.duration_ms())
            .field("playing", &self.playing)
            .field("speed", &self.wsola.speed())
            .finish()
    }
}

impl PlaybackEngine {
    /// Moteur sur `timeline`, sortie à `out_rate` Hz.
    pub fn new(timeline: Timeline, opener: Box<dyn AudioOpener>, out_rate: u32) -> Self {
        PlaybackEngine {
            feeder: Feeder { timeline, opener, readers: HashMap::new(), cursor: 0, last_error: None },
            wsola: Wsola::new(0),
            eq: Equalizer::new(SAMPLE_RATE),
            boost: VoiceBoost::new(SAMPLE_RATE),
            out_rate,
            out_rs: Resampler::new(SAMPLE_RATE, out_rate),
            fifo: Vec::new(),
            fifo_head: 0,
            mono: Vec::new(),
            block: vec![0.0; 960],
            playing: false,
            ended: false,
        }
    }

    /// Frise.
    pub fn timeline(&self) -> &Timeline {
        &self.feeder.timeline
    }

    /// Remplace la frise (après rognage, suppression…) en gardant la position (bornée).
    pub fn set_timeline(&mut self, timeline: Timeline) {
        let pos = self.position_ms().min(timeline.total_ms());
        self.feeder.timeline = timeline;
        self.feeder.readers.clear();
        self.seek_ms(pos);
    }

    /// Fréquence de sortie.
    pub fn out_rate(&self) -> u32 {
        self.out_rate
    }

    /// Change la fréquence de sortie (nouveau périphérique).
    pub fn set_out_rate(&mut self, rate: u32) {
        self.out_rate = rate;
        self.out_rs = Resampler::new(SAMPLE_RATE, rate);
        self.fifo.clear();
        self.fifo_head = 0;
    }

    /// Durée totale (ms).
    pub fn duration_ms(&self) -> u64 {
        self.feeder.timeline.total_ms()
    }

    /// Position de lecture (ms) de l'échantillon qui sort maintenant (tampon de sortie déduit).
    pub fn position_ms(&self) -> u64 {
        let buffered_out = (self.fifo.len() - self.fifo_head) as f64 * SAMPLE_RATE as f64 / self.out_rate as f64;
        let pos = self.wsola.position() - buffered_out * self.wsola.speed() as f64;
        samples_to_ms(pos.max(0.0) as u64).min(self.duration_ms())
    }

    /// Dernière erreur de lecture d'un fichier (`errorPlayingRecording`).
    pub fn last_error(&self) -> Option<&str> {
        self.feeder.last_error.as_deref()
    }

    /// Lecture en cours.
    pub fn is_playing(&self) -> bool {
        self.playing
    }

    /// Fin de frise atteinte.
    pub fn is_ended(&self) -> bool {
        self.ended
    }

    /// Lance la lecture (repart du début si la fin était atteinte).
    pub fn play(&mut self) {
        if self.ended || self.position_ms() >= self.duration_ms() {
            self.seek_ms(0);
        }
        self.playing = !self.feeder.timeline.is_empty();
    }

    /// Met en pause.
    pub fn pause(&mut self) {
        self.playing = false;
    }

    /// Saute à `t_ms` (borné à la frise).
    pub fn seek_ms(&mut self, t_ms: u64) {
        let t = t_ms.min(self.duration_ms());
        let pos = ms_to_samples(t);
        self.feeder.cursor = pos;
        self.wsola.reset(pos);
        self.out_rs.reset();
        self.fifo.clear();
        self.fifo_head = 0;
        self.eq.reset();
        self.boost.reset();
        self.ended = false;
    }

    /// Saut relatif (±10 s, ±5 s, ±30 s…).
    pub fn skip(&mut self, delta_ms: i64) {
        let t = (self.position_ms() as i64 + delta_ms).max(0) as u64;
        self.seek_ms(t);
    }

    /// Lance un enregistrement depuis son début.
    pub fn play_recording(&mut self, id: EntityId) -> bool {
        let Some((start, _)) = self.feeder.timeline.index_of(id).and_then(|i| self.feeder.timeline.recording_span(i)) else {
            return false;
        };
        self.seek_ms(start);
        self.play();
        true
    }

    /// Vitesse (0,5–2×).
    pub fn set_speed(&mut self, speed: f32) {
        self.wsola.set_speed(speed);
    }

    /// Vitesse courante.
    pub fn speed(&self) -> f32 {
        self.wsola.speed()
    }

    /// Amplification de la voix (0..1).
    pub fn set_voice_boost(&mut self, amount: f32) {
        self.boost.set_amount(amount);
    }

    /// Égaliseur (dB par bande).
    pub fn set_eq(&mut self, gains: [f32; 5]) {
        self.eq.set_gains(gains);
    }

    /// Égaliseur courant.
    pub fn eq(&self) -> [f32; 5] {
        self.eq.gains()
    }

    /// Amplification courante.
    pub fn voice_boost(&self) -> f32 {
        self.boost.amount()
    }

    /// Remplit `out` (entrelacé, `channels` canaux, à `out_rate`). Silence en pause et après la
    /// fin. Renvoie le nombre de trames de vrai signal.
    pub fn render(&mut self, out: &mut [f32], channels: usize) -> usize {
        let channels = channels.max(1);
        let frames = out.len() / channels;
        if !self.playing {
            out.fill(0.0);
            return 0;
        }
        while self.fifo.len() - self.fifo_head < frames && !self.ended {
            let n = {
                let feeder = &mut self.feeder;
                self.wsola.render(&mut self.block, &mut |buf, max| feeder.read(buf, max))
            };
            if n == 0 {
                self.out_rs.flush(&mut self.fifo);
                self.ended = true;
                break;
            }
            let blk = &mut self.block[..n];
            self.eq.process(blk);
            self.boost.process(blk);
            self.mono.clear();
            self.out_rs.process(blk, &mut self.mono);
            if self.fifo_head > 0 && self.fifo_head == self.fifo.len() {
                self.fifo.clear();
                self.fifo_head = 0;
            }
            self.fifo.extend_from_slice(&self.mono);
        }
        let avail = (self.fifo.len() - self.fifo_head).min(frames);
        upmix(&self.fifo[self.fifo_head..self.fifo_head + avail], channels, &mut out[..avail * channels]);
        out[avail * channels..].fill(0.0);
        self.fifo_head += avail;
        if self.fifo_head > 48_000 {
            self.fifo.drain(..self.fifo_head);
            self.fifo_head = 0;
        }
        if self.ended && avail < frames {
            self.playing = false;
        }
        avail
    }
}
