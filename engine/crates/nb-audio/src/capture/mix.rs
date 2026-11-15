//! Mixage micro + son système pour les réunions (Desktop, phase 5).
//!
//! **Pourquoi un mixage et pas deux pistes.** `CreateRecording` porte **un** asset audio
//! (`format-ntb.md` §6.12) et l'app de référence enregistre « le micro, éventuellement mixé avec
//! le son de l'appareil » dans un seul flux (`persistance.md` §8.1). Transcription, relecture et
//! export ne connaissent qu'un flux. On mixe donc en mono, avec un gain par source.
//!
//! **Une horloge.** Le micro est l'horloge maîtresse (c'est lui qui fait avancer le minuteur et
//! l'horloge audio de la note) ; en « son système seul », c'est le son système. L'autre source
//! (« esclave ») passe par un rééchantillonneur **adaptatif** et une file tampon visée à
//! [`MixConfig::target_latency_ms`] : un régulateur PI corrige la dérive entre les deux
//! périphériques (quartz différents, typiquement ±10–300 ppm) en ajustant finement le rapport
//! de conversion, pour que la file ne se vide ni ne déborde.
//!
//! **Écho.** Sans casque, le micro capte aussi les participants distants sortis des
//! haut-parleurs (en double, décalés). Gestion simple : quand le son système est actif, le micro
//! est atténué de [`MixConfig::duck_db`] (attaque 10 ms, relâchement 300 ms). Avec un casque,
//! mettre `duck_db = 0`.

use crate::dsp::soft_limit;
use crate::meter::LevelMeter;
use crate::pcm::{db_to_gain, downmix_into, SAMPLE_RATE};
use crate::resample::Resampler;

/// Sources à enregistrer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SourceSelection {
    /// Micro seul (iPad, iPhone, Web, Android ; défaut).
    #[default]
    Microphone,
    /// Son de l'ordinateur seul.
    System,
    /// Micro + son de l'ordinateur (capture de réunion, Desktop).
    Both,
}

impl SourceSelection {
    /// Le micro est capté.
    pub fn wants_mic(self) -> bool {
        self != SourceSelection::System
    }

    /// Le son système est capté.
    pub fn wants_system(self) -> bool {
        self != SourceSelection::Microphone
    }
}

/// Réglages du mixage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixConfig {
    /// Gain du micro (dB).
    pub mic_gain_db: f32,
    /// Gain du son système (dB).
    pub system_gain_db: f32,
    /// Atténuation du micro quand le son système est actif (dB ; 0 = coupé).
    pub duck_db: f32,
    /// Niveau du son système au-delà duquel il est « actif » (dBFS).
    pub duck_threshold_dbfs: f32,
    /// File visée pour la source esclave (absorbe la gigue des deux périphériques).
    pub target_latency_ms: u32,
    /// Au-delà, l'excédent est jeté (périphérique bloqué puis reparti).
    pub max_latency_ms: u32,
}

impl Default for MixConfig {
    fn default() -> Self {
        MixConfig { mic_gain_db: 0.0, system_gain_db: 0.0, duck_db: 6.0, duck_threshold_dbfs: -45.0, target_latency_ms: 60, max_latency_ms: 500 }
    }
}

/// Mesures du mixage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MixStats {
    /// Correction de dérive appliquée à la source esclave (ppm, + = esclave plus rapide).
    pub drift_ppm: f64,
    /// File de la source esclave (ms).
    pub slave_latency_ms: f64,
    /// Échantillons manquants comblés par du silence (esclave en retard).
    pub underrun_samples: u64,
    /// Échantillons jetés (esclave en avance au-delà de `max_latency_ms`).
    pub dropped_samples: u64,
    /// La source esclave est calée (file amorcée).
    pub locked: bool,
}

struct Input {
    adaptive: bool,
    rate: u32,
    rs: Resampler,
    mono: Vec<f32>,
    fifo: Vec<f32>,
    head: usize,
    meter: LevelMeter,
    received: u64,
}

impl Input {
    /// `adaptive` : source esclave (rapport ajustable) ; la source maîtresse est convertie
    /// telle quelle (copie directe à 48 kHz).
    fn new(adaptive: bool) -> Self {
        Input { adaptive, rate: SAMPLE_RATE, rs: Self::resampler(adaptive, SAMPLE_RATE), mono: Vec::new(), fifo: Vec::new(), head: 0, meter: LevelMeter::new(SAMPLE_RATE), received: 0 }
    }

    fn resampler(adaptive: bool, rate: u32) -> Resampler {
        if adaptive {
            Resampler::adaptive(rate, SAMPLE_RATE)
        } else {
            Resampler::new(rate, SAMPLE_RATE)
        }
    }

    fn push(&mut self, interleaved: &[f32], channels: usize, rate: u32) {
        if rate != self.rate && rate > 0 {
            self.rate = rate;
            self.rs = Self::resampler(self.adaptive, rate);
            self.meter = LevelMeter::new(rate);
        }
        self.mono.clear();
        downmix_into(interleaved, channels.max(1), &mut self.mono);
        self.meter.process(&self.mono);
        self.received += self.mono.len() as u64;
        self.compact();
        self.rs.process(&self.mono, &mut self.fifo);
    }

    fn len(&self) -> usize {
        self.fifo.len() - self.head
    }

    fn compact(&mut self) {
        if self.head > 0 && (self.head > 48_000 || self.head == self.fifo.len()) {
            self.fifo.drain(..self.head);
            self.head = 0;
        }
    }

    fn skip(&mut self, n: usize) {
        self.head += n.min(self.len());
    }
}

/// Mixeur micro + son système.
pub struct MeetingMixer {
    sel: SourceSelection,
    cfg: MixConfig,
    mic: Input,
    sys: Input,
    locked: bool,
    err_filtered: f64,
    integ: f64,
    trim: f64,
    duck_env: f32,
    duck_gain: f32,
    stats: MixStats,
}

impl std::fmt::Debug for MeetingMixer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MeetingMixer").field("sel", &self.sel).field("stats", &self.stats).finish()
    }
}

// Régulateur de dérive (voir le module) : e en échantillons, filtré sur ~1 s.
const KP: f64 = 6e-6;
const KI: f64 = 1.5e-6;
const ERR_TAU_S: f64 = 1.0;
/// Correction maximale (±2 000 ppm : bien au-delà de la dérive de deux quartz).
const MAX_TRIM: f64 = 0.002;

impl MeetingMixer {
    /// Mixeur pour `sel`.
    pub fn new(sel: SourceSelection, cfg: MixConfig) -> Self {
        MeetingMixer {
            sel,
            cfg,
            mic: Input::new(false),
            sys: Input::new(sel == SourceSelection::Both),
            locked: false,
            err_filtered: 0.0,
            integ: 0.0,
            trim: 0.0,
            duck_env: 0.0,
            duck_gain: 1.0,
            stats: MixStats::default(),
        }
    }

    /// Sources.
    pub fn selection(&self) -> SourceSelection {
        self.sel
    }

    /// Réglages.
    pub fn set_config(&mut self, cfg: MixConfig) {
        self.cfg = cfg;
    }

    /// Ajoute du PCM du micro (entrelacé, toute fréquence).
    pub fn push_mic(&mut self, interleaved: &[f32], channels: usize, rate: u32) {
        if self.sel.wants_mic() {
            self.mic.push(interleaved, channels, rate);
        }
    }

    /// Ajoute du PCM du son système (entrelacé, toute fréquence).
    pub fn push_system(&mut self, interleaved: &[f32], channels: usize, rate: u32) {
        if self.sel.wants_system() {
            self.sys.push(interleaved, channels, rate);
        }
    }

    /// Niveau du micro (vumètre 0..1).
    pub fn mic_level(&self) -> f32 {
        self.mic.meter.level()
    }

    /// Niveau du son système (vumètre 0..1).
    pub fn system_level(&self) -> f32 {
        self.sys.meter.level()
    }

    /// Échantillons (à leur fréquence d'origine) reçus du son système.
    pub fn system_received(&self) -> u64 {
        self.sys.received
    }

    /// Mesures.
    pub fn stats(&self) -> MixStats {
        self.stats
    }

    /// Produit le mixage mono 48 kHz disponible (au rythme de la source maîtresse).
    pub fn mix(&mut self, out: &mut Vec<f32>) {
        let gm = db_to_gain(self.cfg.mic_gain_db);
        let gs = db_to_gain(self.cfg.system_gain_db);
        match self.sel {
            SourceSelection::Microphone => {
                let m = &mut self.mic;
                out.extend(m.fifo[m.head..].iter().map(|x| soft_limit(x * gm)));
                m.head = m.fifo.len();
                m.compact();
            }
            SourceSelection::System => {
                let s = &mut self.sys;
                out.extend(s.fifo[s.head..].iter().map(|x| soft_limit(x * gs)));
                s.head = s.fifo.len();
                s.compact();
            }
            SourceSelection::Both => self.mix_both(out, gm, gs),
        }
    }

    fn mix_both(&mut self, out: &mut Vec<f32>, gm: f32, gs: f32) {
        let target = (self.cfg.target_latency_ms as usize) * 48;
        let max = (self.cfg.max_latency_ms as usize) * 48;
        let n = self.mic.len();
        if n == 0 {
            return;
        }
        // Amorçage : la file esclave doit atteindre sa cible avant d'être consommée.
        if !self.locked && self.sys.len() >= target {
            let extra = self.sys.len() - target;
            self.sys.skip(extra);
            self.locked = true;
            // La correction acquise (intégrale) est gardée ; l'erreur repart de zéro.
            self.err_filtered = 0.0;
        }
        let duck_target = db_to_gain(-self.cfg.duck_db.max(0.0));
        let threshold = 10f32.powf(self.cfg.duck_threshold_dbfs / 20.0);
        let (att, rel) = (1.0 - (-1.0f32 / (0.010 * 48_000.0)).exp(), 1.0 - (-1.0f32 / (0.300 * 48_000.0)).exp());
        let avail = if self.locked { self.sys.len() } else { 0 };
        if self.locked && avail < n {
            self.stats.underrun_samples += (n - avail) as u64;
        }
        out.reserve(n);
        for i in 0..n {
            let m = self.mic.fifo[self.mic.head + i];
            let s = if i < avail { self.sys.fifo[self.sys.head + i] } else { 0.0 };
            let a = s.abs();
            self.duck_env += (a - self.duck_env) * if a > self.duck_env { att } else { rel };
            let want = if self.duck_env > threshold { duck_target } else { 1.0 };
            self.duck_gain += (want - self.duck_gain) * if want < self.duck_gain { att } else { rel };
            out.push(soft_limit(m * gm * self.duck_gain + s * gs));
        }
        self.mic.skip(n);
        self.mic.compact();
        if self.locked && avail < n {
            // Le son système s'est tu (WASAPI ne livre rien quand rien ne joue) ou a pris du
            // retard : on vide, on garde la correction acquise et on réamorce la file.
            self.sys.skip(avail);
            self.sys.compact();
            self.locked = false;
        } else if self.locked {
            self.sys.skip(n);
            // Régulation de dérive sur la file esclave.
            let dt = n as f64 / SAMPLE_RATE as f64;
            // File mesurée avant consommation (à l'équilibre : exactement la cible, quelle que
            // soit la taille des blocs).
            let e = avail as f64 - target as f64;
            let a = (dt / ERR_TAU_S).min(1.0);
            self.err_filtered += (e - self.err_filtered) * a;
            // Anti-emballement : on n'intègre que l'écart d'une dérive normale, pas celui d'un
            // trou (source qui se tait, rafale après un blocage).
            if self.err_filtered.abs() < target as f64 / 2.0 {
                self.integ = (self.integ + self.err_filtered * dt).clamp(-MAX_TRIM / KI, MAX_TRIM / KI);
            }
            self.trim = (KP * self.err_filtered + KI * self.integ).clamp(-MAX_TRIM, MAX_TRIM);
            self.sys.rs.set_trim(self.trim);
            if self.sys.len() > max {
                let drop = self.sys.len() - target;
                self.sys.skip(drop);
                self.stats.dropped_samples += drop as u64;
            }
            self.sys.compact();
        }
        self.stats.drift_ppm = self.trim * 1e6;
        self.stats.slave_latency_ms = self.sys.len() as f64 / 48.0;
        self.stats.locked = self.locked;
    }

    /// Niveau crête du son système reçu (dBFS), pour détecter une capture muette.
    pub fn system_peak_dbfs(&self) -> f32 {
        self.sys.meter.peak_dbfs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm::sine;

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    #[test]
    fn single_sources_pass_through() {
        let mut m = MeetingMixer::new(SourceSelection::Microphone, MixConfig::default());
        m.push_mic(&sine(440.0, 0.3, 44_100, 4_410), 1, 44_100);
        m.push_system(&[0.9; 1000], 1, 48_000);
        let mut out = Vec::new();
        m.mix(&mut out);
        assert!((out.len() as i64 - 4_800).abs() < 40);
        assert!(m.system_level() == 0.0 && m.mic_level() > 0.5);
        let mut s = MeetingMixer::new(SourceSelection::System, MixConfig::default());
        s.push_system(&vec![0.25; 2 * 960], 2, 48_000);
        let mut out = Vec::new();
        s.mix(&mut out);
        assert!(out.len() >= 900 && out[100..].iter().all(|x| (x - 0.25).abs() < 1e-3));
    }

    #[test]
    fn both_sources_are_summed_with_ducking() {
        let cfg = MixConfig { duck_db: 12.0, ..MixConfig::default() };
        let mut m = MeetingMixer::new(SourceSelection::Both, cfg);
        let mut out = Vec::new();
        // 2 s de micro seul (son système silencieux mais présent), puis 2 s avec le son système.
        let mic = sine(300.0, 0.2, 48_000, 96_000);
        for c in mic.chunks(480) {
            m.push_system(&[0.0; 480], 1, 48_000);
            m.push_mic(c, 1, 48_000);
            m.mix(&mut out);
        }
        let quiet = rms(&out[48_000..96_000]);
        let sys = sine(1000.0, 0.3, 48_000, 96_000);
        for (c, s) in mic.chunks(480).zip(sys.chunks(480)) {
            m.push_system(s, 1, 48_000);
            m.push_mic(c, 1, 48_000);
            m.mix(&mut out);
        }
        assert_eq!(out.len(), 192_000);
        assert!((quiet - 0.141).abs() < 0.01, "{quiet}");
        // Mélange : énergie du son système + micro atténué de 12 dB.
        let mixed = rms(&out[150_000..190_000]);
        let expected = (0.212f32.powi(2) + (0.141 * 0.251f32).powi(2)).sqrt();
        assert!((mixed - expected).abs() < 0.02, "{mixed} attendu {expected}");
        assert!(m.stats().locked && m.stats().underrun_samples == 0);
    }

    /// Son système qui se tait (rien ne joue : WASAPI ne livre rien) puis reprend.
    #[test]
    fn system_gap_then_resume_relocks() {
        let mut m = MeetingMixer::new(SourceSelection::Both, MixConfig { duck_db: 0.0, ..MixConfig::default() });
        let mut out = Vec::new();
        for step in 0..1_000 {
            m.push_mic(&[0.1; 480], 1, 48_000);
            if !(300..500).contains(&step) {
                m.push_system(&[0.05; 480], 1, 48_000);
            }
            m.mix(&mut out);
        }
        let st = m.stats();
        assert_eq!(out.len(), 1_000 * 480);
        assert!(st.locked, "{st:?}");
        assert!(st.drift_ppm.abs() < 500.0, "pas d'emballement : {} ppm", st.drift_ppm);
        // File mesurée après consommation : cible (60 ms) moins un bloc (10 ms).
        assert!((st.slave_latency_ms - 50.0).abs() < 15.0, "{st:?}");
    }

    /// Dérive : le son système avance de 200 ppm et arrive par paquets irréguliers.
    #[test]
    fn drift_is_tracked_and_latency_bounded() {
        let mut m = MeetingMixer::new(SourceSelection::Both, MixConfig { duck_db: 0.0, ..MixConfig::default() });
        let mut out = Vec::new();
        let drift = 200e-6;
        let mut sys_due = 0.0f64;
        let mut sys_sent = 0usize;
        let mut lat = Vec::new();
        for step in 0..(120 * 100) {
            m.push_mic(&[0.1; 480], 1, 48_000);
            sys_due += 480.0 * (1.0 + drift);
            // Gigue : le son système arrive par blocs de 1 024, parfois en retard de 20 ms.
            while sys_sent as f64 + 1024.0 <= sys_due - if step % 7 == 0 { 960.0 } else { 0.0 } {
                m.push_system(&[0.05; 1024], 1, 48_000);
                sys_sent += 1024;
            }
            m.mix(&mut out);
            if step > 60 * 100 {
                lat.push(m.stats().slave_latency_ms);
            }
        }
        let st = m.stats();
        assert_eq!(out.len(), 120 * 48_000, "l'horloge du micro fixe la durée");
        assert!((st.drift_ppm - 200.0).abs() < 60.0, "dérive estimée {} ppm", st.drift_ppm);
        let (lo, hi) = lat.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
        assert!(lo > 20.0 && hi < 100.0, "file {lo:.1}..{hi:.1} ms");
        assert_eq!(st.dropped_samples, 0);
        assert!(st.underrun_samples < 48_000, "{}", st.underrun_samples);
    }
}
