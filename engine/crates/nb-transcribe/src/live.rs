//! Transcription en direct : fenêtre glissante sur la capture, préfixe stable + queue révisable.
//!
//! Principe (« accord local », comme whisper_streaming) :
//!
//! 1. l'audio reçu s'accumule dans une fenêtre qui commence à la fin du dernier texte validé ;
//! 2. toutes les `step_ms` d'audio nouveau, la fenêtre entière est reconnue ;
//! 3. les mots sur lesquels **deux passes successives s'accordent** (plus long préfixe commun,
//!    comparé sans casse ni ponctuation) sont **validés** : ils ne changeront plus ;
//! 4. le reste de la dernière passe est la **queue provisoire**, remplacée à chaque passe
//!    (effet « mots qui apparaissent », écran 27) ;
//! 5. les mots validés forment des segments, fermés sur une fin de phrase, un silence de plus de
//!    1,5 s ou au bout de 15 s ;
//! 6. la fenêtre est raccourcie à la fin du dernier segment fermé (ou du dernier mot validé si
//!    elle dépasse `max_window_ms`) ; le texte validé hors fenêtre sert de contexte (`prompt`).
//!
//! À l'arrêt ([`LiveTranscriber::finish`]), une dernière passe valide tout ce qui reste : le
//! résultat converge vers la transcription après coup (mesuré dans les tests).
//!
//! [`LiveSession`] (natif) fait tourner ce cœur sur un fil dédié, alimenté par le PCM de la
//! capture ou par le fichier Ogg en cours d'écriture ([`crate::pcm::OggTail`]), et publie des
//! [`LiveEvent`].

use std::sync::atomic::AtomicBool;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::Ordering;
use std::sync::Arc;

use crate::error::{Result, TranscribeError};
use crate::pcm::{ms_to_samples, samples_to_ms};
use crate::recognizer::{norm_word, RecognizeRequest, Recognizer};
use crate::transcript::{Completeness, Producer, Segment, Transcript, Word};

/// Réglages.
#[derive(Clone, Debug, PartialEq)]
pub struct LiveOptions {
    /// Audio nouveau minimal entre deux passes (ms).
    pub step_ms: u64,
    /// Fenêtre maximale passée au moteur (ms, < 30 s pour whisper).
    pub max_window_ms: u64,
    /// Au-delà, la fenêtre est coupée à la fin du dernier segment fermé (ms).
    pub trim_ms: u64,
    /// Langue imposée (`None` = détection sur les premières secondes).
    pub language: Option<String>,
    /// Caractères de contexte.
    pub prompt_chars: usize,
    /// Silence qui ferme un segment (ms).
    pub segment_gap_ms: u64,
    /// Longueur maximale d'un segment (ms).
    pub segment_max_ms: u64,
}

impl Default for LiveOptions {
    fn default() -> Self {
        LiveOptions { step_ms: 2_000, max_window_ms: 24_000, trim_ms: 12_000, language: None, prompt_chars: 200, segment_gap_ms: 1_500, segment_max_ms: 15_000 }
    }
}

/// Mise à jour pour l'interface.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveUpdate {
    /// Segments fermés depuis la dernière mise à jour (définitifs, à ajouter).
    pub closed: Vec<Segment>,
    /// Mots validés du segment en cours (définitifs ; le segment peut encore grandir).
    pub open: Vec<Word>,
    /// Queue provisoire (révisable : remplace la précédente).
    pub tail: Vec<Word>,
    /// Langue.
    pub language: String,
    /// Fin de l'audio reçu (ms).
    pub received_ms: u64,
}

/// Mesures du direct.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveStats {
    /// Passes effectuées.
    pub passes: u32,
    /// Temps de calcul cumulé (ms).
    pub compute_ms: u64,
    /// Passe la plus longue (ms).
    pub max_pass_ms: u64,
    /// Audio reçu (ms).
    pub audio_ms: u64,
    /// Fenêtre moyenne (ms).
    pub mean_window_ms: u64,
    /// Retard maximal observé entre l'audio reçu et l'audio couvert par une passe (ms).
    pub max_lag_ms: u64,
    /// Source prise PCM : audio venu de la prise (ms).
    pub tap_ms: u64,
    /// Source prise PCM : audio repris de l'Ogg (trous, secours) (ms).
    pub ogg_fallback_ms: u64,
    /// Source prise PCM : silence inséré faute d'audio (ms).
    pub silence_ms: u64,
    /// Source prise PCM : blocs jetés par la prise (abonné en retard).
    pub tap_dropped_blocks: u64,
}

impl LiveStats {
    /// Facteur temps réel (calcul / audio) : < 1 = tient le temps réel.
    pub fn rtf(&self) -> f64 {
        if self.audio_ms == 0 {
            0.0
        } else {
            self.compute_ms as f64 / self.audio_ms as f64
        }
    }
}

/// Cœur du direct (sans fil d'exécution).
pub struct LiveTranscriber {
    rec: Box<dyn Recognizer>,
    opts: LiveOptions,
    buf: Vec<f32>,
    buf_start_ms: u64,
    received: u64,
    at_last_pass: u64,
    committed: Vec<Word>,
    /// Premier mot validé encore dans la fenêtre.
    window_from: usize,
    open_from: usize,
    closed: Vec<Segment>,
    emitted_closed: usize,
    prev_hyp: Vec<Word>,
    tail: Vec<Word>,
    language: Option<String>,
    language_detected: bool,
    stats: LiveStats,
    window_sum: u64,
}

impl std::fmt::Debug for LiveTranscriber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveTranscriber").field("model", &self.rec.model_id()).field("received", &self.received).field("committed", &self.committed.len()).finish()
    }
}

impl LiveTranscriber {
    /// Nouveau direct.
    pub fn new(rec: Box<dyn Recognizer>, opts: LiveOptions) -> Self {
        let language = opts.language.as_deref().and_then(crate::lang::parse_setting).map(String::from);
        LiveTranscriber {
            rec,
            opts,
            buf: Vec::new(),
            buf_start_ms: 0,
            received: 0,
            at_last_pass: 0,
            committed: Vec::new(),
            window_from: 0,
            open_from: 0,
            closed: Vec::new(),
            emitted_closed: 0,
            prev_hyp: Vec::new(),
            tail: Vec::new(),
            language,
            language_detected: false,
            stats: LiveStats::default(),
            window_sum: 0,
        }
    }

    /// Ajoute du PCM mono 16 kHz.
    pub fn push(&mut self, pcm: &[f32]) {
        self.buf.extend_from_slice(pcm);
        self.received += pcm.len() as u64;
        self.stats.audio_ms = samples_to_ms(self.received as usize);
    }

    /// Provenance de l'audio (entrée par la prise PCM, [`crate::tapfeed`]).
    pub fn note_input(&mut self, tap_ms: u64, ogg_ms: u64, silence_ms: u64, dropped_blocks: u64) {
        self.stats.tap_ms = tap_ms;
        self.stats.ogg_fallback_ms = ogg_ms;
        self.stats.silence_ms = silence_ms;
        self.stats.tap_dropped_blocks = dropped_blocks;
    }

    /// Audio reçu (ms).
    pub fn received_ms(&self) -> u64 {
        samples_to_ms(self.received as usize)
    }

    /// Assez d'audio nouveau pour une passe.
    pub fn ready(&self) -> bool {
        self.received - self.at_last_pass >= ms_to_samples(self.opts.step_ms) as u64
    }

    /// Mesures.
    pub fn stats(&self) -> &LiveStats {
        &self.stats
    }

    /// Langue retenue.
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    fn spaced(&self) -> bool {
        !self.language.as_deref().is_some_and(crate::lang::is_unspaced)
    }

    fn prompt(&self) -> String {
        // Texte validé avant la fenêtre.
        let before: Vec<&str> = self.committed.iter().filter(|w| w.end_ms <= self.buf_start_ms).map(|w| w.text.as_str()).collect();
        let s = before.join(if self.spaced() { " " } else { "" });
        let chars: Vec<char> = s.chars().collect();
        chars[chars.len().saturating_sub(self.opts.prompt_chars)..].iter().collect()
    }

    fn run(&mut self, cancel: &Arc<AtomicBool>) -> Result<Vec<Word>> {
        if self.language.is_none() {
            if self.buf.len() < ms_to_samples(3_000) {
                return Ok(Vec::new());
            }
            let (code, _) = self.rec.detect_language(&self.buf)?;
            self.language = Some(code);
            self.language_detected = true;
        }
        let prompt = self.prompt();
        let req = RecognizeRequest { pcm: &self.buf, offset_ms: self.buf_start_ms, language: self.language.as_deref(), prompt: &prompt, cancel: Some(cancel.clone()), live: true };
        let t0 = web_time_now();
        let r = self.rec.recognize(&req, &mut |_| {})?;
        let took = web_time_now().saturating_sub(t0);
        let window = samples_to_ms(self.buf.len());
        self.stats.passes += 1;
        self.stats.compute_ms += took;
        self.stats.max_pass_ms = self.stats.max_pass_ms.max(took);
        self.window_sum += window;
        self.stats.mean_window_ms = self.window_sum / self.stats.passes as u64;
        let covered = self.buf_start_ms + window;
        self.stats.max_lag_ms = self.stats.max_lag_ms.max(self.received_ms().saturating_sub(covered) + took);
        self.at_last_pass = self.received;
        // Mots nouveaux : la fenêtre commence au premier mot validé encore dedans
        // (`window_from`) ; l'hypothèse redit d'abord ces mots. On les aligne **sur le texte**
        // (les temps des jetons de whisper.cpp varient de plusieurs centaines de ms d'une passe
        // à l'autre : un filtre par le temps perdait des mots).
        let words: Vec<Word> = r.segments.into_iter().flat_map(|s| s.words).collect();
        let skip = align_skip(&self.committed[self.window_from.min(self.committed.len())..], &words);
        let words = words[skip..].to_vec();
        Ok(words)
    }

    /// Lance une passe si assez d'audio est arrivé ; renvoie la mise à jour.
    pub fn step(&mut self, cancel: &Arc<AtomicBool>) -> Result<Option<LiveUpdate>> {
        if !self.ready() {
            return Ok(None);
        }
        let hyp = self.run(cancel)?;
        let k = hyp.iter().zip(&self.prev_hyp).take_while(|(a, b)| norm_word(&a.text) == norm_word(&b.text) && !norm_word(&a.text).is_empty()).count();
        self.commit(&hyp[..k]);
        self.tail = hyp[k..].to_vec();
        self.prev_hyp = self.tail.clone();
        self.close_segments(false);
        self.trim(hyp.is_empty());
        Ok(Some(self.update()))
    }

    fn commit(&mut self, words: &[Word]) {
        let mut prev = self.committed.last().map_or(0, |w| w.end_ms);
        for w in words {
            let mut w = w.clone();
            w.start_ms = w.start_ms.max(prev);
            w.end_ms = w.end_ms.max(w.start_ms);
            prev = w.end_ms;
            self.committed.push(w);
        }
    }

    fn close_segments(&mut self, all: bool) {
        let spaced = self.spaced();
        let mut i = self.open_from;
        while i < self.committed.len() {
            let w = &self.committed[i];
            let seg_start = self.committed[self.open_from].start_ms;
            let ends_sentence = w.text.ends_with(['.', '?', '!', '…', '。', '？', '！']);
            let gap = self.committed.get(i + 1).map(|n| n.start_ms.saturating_sub(w.end_ms) >= self.opts.segment_gap_ms).unwrap_or(false);
            let too_long = w.end_ms.saturating_sub(seg_start) >= self.opts.segment_max_ms;
            if ends_sentence || gap || too_long || (all && i + 1 == self.committed.len()) {
                if let Some(s) = Segment::from_words(self.committed[self.open_from..=i].to_vec(), spaced) {
                    self.closed.push(s);
                }
                self.open_from = i + 1;
            }
            i += 1;
        }
    }

    fn trim(&mut self, silent: bool) {
        let window = samples_to_ms(self.buf.len());
        let mut cut_at = None;
        if window > self.opts.trim_ms {
            if let Some(s) = self.closed.last().filter(|s| s.end_ms > self.buf_start_ms) {
                // Au milieu du silence qui suit le segment (sans entamer le mot suivant).
                let next = self.committed.get(self.open_from).map_or(s.end_ms, |w| w.start_ms);
                cut_at = Some(s.end_ms.min(next.saturating_sub(100)).max(s.end_ms.saturating_sub(200)).max(self.buf_start_ms));
            }
        }
        if cut_at.is_none() && window > self.opts.max_window_ms {
            cut_at = match self.committed.last().filter(|w| w.end_ms > self.buf_start_ms) {
                Some(w) => Some(w.end_ms),
                None => Some(self.buf_start_ms + window - self.opts.max_window_ms / 2),
            };
        }
        if cut_at.is_none() && silent && window > 8_000 {
            // Long silence : ne garder que les 3 dernières secondes.
            cut_at = Some(self.buf_start_ms + window - 3_000);
        }
        if let Some(c) = cut_at {
            let n = ms_to_samples(c.saturating_sub(self.buf_start_ms)).min(self.buf.len());
            self.buf.drain(..n);
            self.buf_start_ms += samples_to_ms(n);
            self.prev_hyp.retain(|w| w.start_ms >= self.buf_start_ms);
            let start = self.buf_start_ms;
            self.window_from = self.committed.iter().position(|w| w.end_ms > start + 50).unwrap_or(self.committed.len());
        }
    }

    fn update(&mut self) -> LiveUpdate {
        let closed = self.closed[self.emitted_closed..].to_vec();
        self.emitted_closed = self.closed.len();
        LiveUpdate { closed, open: self.committed[self.open_from..].to_vec(), tail: self.tail.clone(), language: self.language.clone().unwrap_or_default(), received_ms: self.received_ms() }
    }

    fn producer(&self) -> Producer {
        Producer { engine: self.rec.engine().to_string(), model: self.rec.model_id().to_string() }
    }

    /// Transcription à l'instant (segments fermés + segment ouvert), partielle.
    pub fn snapshot(&self, audio_sha512: &str, now_ms: i64) -> Transcript {
        let mut t = Transcript::new(audio_sha512, self.producer(), now_ms);
        t.language = self.language.clone().unwrap_or_default();
        t.language_detected = self.language_detected;
        t.duration_ms = self.received_ms();
        t.segments = self.closed.clone();
        t.segments.extend(Segment::from_words(self.committed[self.open_from..].to_vec(), self.spaced()));
        t.normalize();
        t
    }

    /// Arrêt : dernière passe sur la fenêtre restante, tout est validé.
    pub fn finish(mut self, audio_sha512: &str, now_ms: i64, cancel: &Arc<AtomicBool>) -> Result<(Transcript, LiveUpdate)> {
        if !self.buf.is_empty() {
            self.at_last_pass = 0; // forcer la passe
            if self.language.is_none() && self.buf.len() >= ms_to_samples(500) {
                let (code, _) = self.rec.detect_language(&self.buf)?;
                self.language = Some(code);
                self.language_detected = true;
            }
            if self.language.is_some() {
                let hyp = self.run(cancel)?;
                self.commit(&hyp);
            }
        }
        self.tail.clear();
        self.close_segments(true);
        let up = self.update();
        let mut t = self.snapshot(audio_sha512, now_ms);
        t.completeness = Completeness::Complete;
        Ok((t, up))
    }
}

/// Nombre de mots en tête de `hyp` qui redisent `done` (mots déjà validés de la fenêtre).
/// Alignement glouton tolérant : un mot inséré, omis ou mal reconnu ne décale pas la suite.
fn align_skip(done: &[Word], hyp: &[Word]) -> usize {
    if done.is_empty() {
        return 0;
    }
    let eq = |a: &Word, b: &Word| norm_word(&a.text) == norm_word(&b.text);
    let (mut i, mut j) = (0usize, 0usize);
    while i < done.len() && j < hyp.len() {
        if eq(&done[i], &hyp[j]) {
            i += 1;
            j += 1;
        } else if let Some(d) = (1..=2).find(|d| j + d < hyp.len() && eq(&done[i], &hyp[j + d])) {
            j += d + 1;
            i += 1;
        } else if let Some(d) = (1..=2).find(|d| i + d < done.len() && eq(&done[i + d], &hyp[j])) {
            i += d + 1;
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    // Ne jamais sauter au-delà de la fin des mots validés (en temps, avec une large marge).
    let last_end = done.last().map_or(0, |w| w.end_ms);
    let by_time = hyp.iter().position(|w| w.start_ms > last_end + 1_500).unwrap_or(hyp.len());
    j.min(by_time)
}

fn web_time_now() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::OnceLock;
        static T0: OnceLock<std::time::Instant> = OnceLock::new();
        T0.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
    }
    #[cfg(target_arch = "wasm32")]
    {
        0
    }
}

/// Événement d'une session en direct.
#[derive(Clone, Debug, PartialEq)]
pub enum LiveEvent {
    /// Nouvelle passe.
    Update(LiveUpdate),
    /// Mesures (après chaque passe).
    Stats(LiveStats),
    /// Fin : transcription complète (arrêt) ou partielle (annulation, erreur).
    Finished(std::result::Result<Transcript, TranscribeError>),
}

/// Source audio du direct.
#[derive(Debug)]
pub enum LiveSource {
    /// PCM poussé par l'hôte ([`LiveSession::push_pcm`]).
    Push,
    /// Fichier Ogg/Opus en cours d'écriture par `nb-audio` (`<flux>/<id>.ogg`), relu toutes les
    /// 200 ms.
    #[cfg(not(target_arch = "wasm32"))]
    OggFile(std::path::PathBuf),
    /// Prise PCM en direct de `nb-audio` (`AudioService::subscribe_pcm`) : blocs 48 kHz
    /// horodatés ≈ 10 ms après la capture, au lieu d'une page Ogg par seconde. `fallback` = le
    /// fichier `<flux>.ogg` : il comble les blocs jetés et prend le relais si la prise se tait
    /// ([`crate::tapfeed`]).
    Tap {
        /// Prise.
        reader: nb_audio::tap::PcmTapReader,
        /// Fichier Ogg du même flux (secours).
        fallback: Option<std::path::PathBuf>,
    },
}

#[cfg(not(target_arch = "wasm32"))]
enum Msg {
    Pcm(Vec<f32>, u32, usize),
    Finish(String, i64),
}

/// Direct sur un fil dédié (natif).
#[cfg(not(target_arch = "wasm32"))]
pub struct LiveSession {
    tx: std::sync::mpsc::Sender<Msg>,
    events: std::sync::mpsc::Receiver<LiveEvent>,
    cancel: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl std::fmt::Debug for LiveSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveSession").finish_non_exhaustive()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl LiveSession {
    /// Démarre.
    pub fn start(rec: Box<dyn Recognizer>, opts: LiveOptions, source: LiveSource) -> Self {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        let (tx, rx) = channel::<Msg>();
        let (etx, events) = channel::<LiveEvent>();
        let cancel = Arc::new(AtomicBool::new(false));
        let c2 = cancel.clone();
        let handle = std::thread::Builder::new()
            .name("nb-transcribe-live".into())
            .spawn(move || {
                let mut lt = LiveTranscriber::new(rec, opts);
                let mut resamplers: Vec<crate::pcm::Resampler16k> = Vec::new();
                let (mut tail, mut feed) = match source {
                    LiveSource::OggFile(p) => (Some(crate::pcm::OggTail::new(p)), None),
                    LiveSource::Tap { reader, fallback } => (None, Some(crate::tapfeed::TapFeed::new(reader, fallback.map(crate::pcm::OggTail::new)))),
                    LiveSource::Push => (None, None),
                };
                let mut fed = Vec::new();
                let mut finish: Option<(String, i64)> = None;
                loop {
                    if c2.load(Ordering::Relaxed) {
                        let _ = etx.send(LiveEvent::Finished(Err(TranscribeError::Cancelled)));
                        return;
                    }
                    // Tout ce qui est arrivé (rattrapage si une passe a pris du temps).
                    let wait_ms = if feed.is_some() {
                        20
                    } else if tail.is_some() {
                        200
                    } else {
                        50
                    };
                    let first = rx.recv_timeout(std::time::Duration::from_millis(wait_ms));
                    let mut msgs = Vec::new();
                    match first {
                        Ok(m) => msgs.push(m),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => {
                            if finish.is_none() {
                                finish = Some((String::new(), 0));
                            }
                        }
                    }
                    msgs.extend(rx.try_iter());
                    for m in msgs {
                        match m {
                            Msg::Pcm(pcm, rate, ch) => {
                                if resamplers.first().is_none_or(|r| r.in_rate() != rate) {
                                    resamplers = vec![crate::pcm::Resampler16k::new(rate)];
                                }
                                let mut out = Vec::with_capacity(pcm.len() / 3 + 16);
                                resamplers[0].process(&pcm, ch, &mut out);
                                lt.push(&out);
                            }
                            Msg::Finish(h, now) => finish = Some((h, now)),
                        }
                    }
                    if let Some(t) = tail.as_mut() {
                        match t.poll() {
                            Ok(pcm) => lt.push(&pcm),
                            Err(e) => {
                                let _ = etx.send(LiveEvent::Finished(Err(e)));
                                return;
                            }
                        }
                    }
                    if let Some(f) = feed.as_mut() {
                        fed.clear();
                        f.poll(web_time_now(), &mut fed);
                        lt.push(&fed);
                        let st = f.stats();
                        lt.note_input(st.tap_ms, st.ogg_ms, st.silence_ms, st.dropped_blocks);
                    }
                    if let Some((hash, now)) = finish.take() {
                        let r = lt.finish(&hash, now, &c2).map(|(t, up)| {
                            let _ = etx.send(LiveEvent::Update(up));
                            t
                        });
                        let _ = etx.send(LiveEvent::Finished(r));
                        return;
                    }
                    match lt.step(&c2) {
                        Ok(Some(up)) => {
                            let _ = etx.send(LiveEvent::Update(up));
                            let _ = etx.send(LiveEvent::Stats(lt.stats().clone()));
                        }
                        Ok(None) => {}
                        Err(e) => {
                            let _ = etx.send(LiveEvent::Finished(Err(e)));
                            return;
                        }
                    }
                }
            })
            .ok();
        LiveSession { tx, events, cancel, handle }
    }

    /// PCM de la capture (entrelacé, toute fréquence).
    pub fn push_pcm(&self, interleaved: &[f32], rate: u32, channels: usize) {
        let _ = self.tx.send(Msg::Pcm(interleaved.to_vec(), rate, channels));
    }

    /// Arrêt de l'enregistrement : dernière passe, puis `Finished(Ok(transcription))`.
    pub fn finish(&self, audio_sha512: &str, now_ms: i64) {
        let _ = self.tx.send(Msg::Finish(audio_sha512.to_string(), now_ms));
    }

    /// Abandon immédiat (`Finished(Err(Cancelled))`).
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Événements arrivés.
    pub fn poll(&self) -> Vec<LiveEvent> {
        self.events.try_iter().collect()
    }

    /// Attend un événement (tests, fermeture).
    pub fn wait(&self, timeout: std::time::Duration) -> Option<LiveEvent> {
        self.events.recv_timeout(timeout).ok()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for LiveSession {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// État d'affichage du direct (appliquer les [`LiveUpdate`] reçues).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveView {
    /// Segments définitifs.
    pub segments: Vec<Segment>,
    /// Mots validés du segment en cours.
    pub open: Vec<Word>,
    /// Queue provisoire.
    pub tail: Vec<Word>,
    /// Langue.
    pub language: String,
    /// `complete` / `incomplete` (spec : un flux déclaré incomplet ne redevient jamais complet).
    pub incomplete: bool,
}

impl LiveView {
    /// Applique une mise à jour.
    pub fn apply(&mut self, up: &LiveUpdate) {
        self.segments.extend(up.closed.iter().cloned());
        self.open = up.open.clone();
        self.tail = up.tail.clone();
        if !up.language.is_empty() {
            self.language = up.language.clone();
        }
    }

    /// Texte stable (segments + mots validés), paragraphes séparés d'une ligne vide.
    pub fn stable_text(&self) -> String {
        let mut parts: Vec<String> = self.segments.iter().map(|s| s.text.clone()).collect();
        if !self.open.is_empty() {
            parts.push(self.open.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" "));
        }
        parts.join("\n\n")
    }

    /// Texte provisoire.
    pub fn tail_text(&self) -> String {
        self.tail.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::batch::tests::{script_text, ScriptRecognizer};

    #[test]
    fn stable_prefix_converges_to_script() {
        let text = script_text(120);
        let rec = ScriptRecognizer::new(&text, 300, 150);
        let dur = rec.script.last().unwrap().end_ms + 600;
        let mut lt = LiveTranscriber::new(Box::new(rec), LiveOptions { language: Some("fr".into()), ..Default::default() });
        let cancel = Arc::new(AtomicBool::new(false));
        let mut view = LiveView::default();
        let mut stable_len = 0;
        let pcm = vec![0.0f32; (dur * 16) as usize];
        for chunk in pcm.chunks(1600) {
            lt.push(chunk);
            if let Some(up) = lt.step(&cancel).unwrap() {
                view.apply(&up);
                // Le texte stable ne fait que grandir (jamais révisé).
                let s = view.stable_text().replace("\n\n", " ");
                assert!(s.len() >= stable_len);
                stable_len = s.len();
            }
            // La fenêtre ne dépasse jamais la limite + un pas.
            assert!(samples_to_ms(lt.buf.len()) <= lt.opts.max_window_ms + lt.opts.step_ms + 100);
        }
        assert!(!view.segments.is_empty(), "des segments se ferment en cours de route");
        let (t, _) = lt.finish("ab", 0, &cancel).unwrap();
        t.check().unwrap();
        let got: Vec<String> = t.segments.iter().flat_map(|s| s.words.iter().map(|w| w.text.clone())).collect();
        assert_eq!(got.join(" "), text);
    }
}
