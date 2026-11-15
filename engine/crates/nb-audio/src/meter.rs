//! Analyse du niveau d'entrée : vumètre, avertissements « volume faible » / « aucun son » et
//! détection d'inactivité (arrêt automatique après 15 min sans son).
//!
//! Les durées sont comptées en échantillons (déterministe, testable sans horloge). Les blocs
//! d'analyse font 128 échantillons, comme le worklet observé (`persistance.md` §8.3).
//!
//! Seuils **provisoires** (non relevés sur l'app de référence, à régler sur le banc) :
//! [`LOW_VOLUME_DBFS`], [`ACTIVE_PEAK_DBFS`], [`NO_AUDIO_DETECT_MS`], [`LOW_VOLUME_WINDOW_MS`].

use crate::pcm::{to_dbfs, SAMPLE_RATE};

/// Taille d'un bloc d'analyse.
pub const BLOCK: usize = 128;
/// Bas de l'échelle du vumètre (dBFS).
pub const METER_FLOOR_DBFS: f32 = -60.0;
/// Retombée du vumètre (dB par seconde).
pub const METER_RELEASE_DB_PER_S: f32 = 24.0;
/// Moyenne quadratique sous laquelle l'entrée est jugée « de mauvaise qualité ».
pub const LOW_VOLUME_DBFS: f32 = -50.0;
/// Fenêtre d'évaluation du volume faible.
pub const LOW_VOLUME_WINDOW_MS: u64 = 10_000;
/// Silence numérique continu (blocs < 1e-6) avant l'alerte « aucun son ».
pub const NO_AUDIO_DETECT_MS: u64 = 5_000;
/// Durée d'affichage du toast « aucun son » (écran 26 §6).
pub const NO_AUDIO_TOAST_MS: u64 = 20_000;
/// Crête au-dessus de laquelle une seconde compte comme « avec du son » (inactivité).
pub const ACTIVE_PEAK_DBFS: f32 = -45.0;
/// Arrêt automatique après ce temps sans son (`recordingInactiveStopped`).
pub const INACTIVITY_STOP_MS: u64 = 15 * 60 * 1000;

/// Avertissement produit par [`InputMonitor`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputWarning {
    /// Entrée trop faible (`recordingLowVolumeWarningTitle`), une fois par enregistrement.
    LowVolume,
    /// Aucun son (micro coupé, silence numérique) : remplace le toast « volume faible ».
    NoAudio,
    /// Le son est revenu après [`InputWarning::NoAudio`] (la coquille ferme le toast).
    AudioRestored,
    /// 15 min sans son : la session doit s'arrêter et sauvegarder (`recordingInactiveStopped`).
    InactivityTimeout,
}

/// Vumètre : crête instantanée, retombée lente, niveau normalisé 0..1.
#[derive(Clone, Debug)]
pub struct LevelMeter {
    rate: u32,
    display_db: f32,
    peak_db: f32,
    rms_db: f32,
}

impl Default for LevelMeter {
    fn default() -> Self {
        Self::new(SAMPLE_RATE)
    }
}

impl LevelMeter {
    /// Vumètre pour un flux à `rate` Hz.
    pub fn new(rate: u32) -> Self {
        LevelMeter { rate, display_db: METER_FLOOR_DBFS, peak_db: -120.0, rms_db: -120.0 }
    }

    /// Analyse un tampon mono.
    pub fn process(&mut self, x: &[f32]) {
        if x.is_empty() {
            return;
        }
        let peak = x.iter().fold(0f32, |m, s| m.max(s.abs()));
        let rms = (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt();
        self.peak_db = to_dbfs(peak);
        self.rms_db = to_dbfs(rms);
        let fall = METER_RELEASE_DB_PER_S * x.len() as f32 / self.rate as f32;
        self.display_db = if self.peak_db >= self.display_db { self.peak_db } else { (self.display_db - fall).max(self.peak_db) };
        self.display_db = self.display_db.max(METER_FLOOR_DBFS);
    }

    /// Crête du dernier tampon (dBFS).
    pub fn peak_dbfs(&self) -> f32 {
        self.peak_db
    }

    /// Moyenne quadratique du dernier tampon (dBFS).
    pub fn rms_dbfs(&self) -> f32 {
        self.rms_db
    }

    /// Niveau affiché, 0 (≤ −60 dBFS) à 1 (0 dBFS).
    pub fn level(&self) -> f32 {
        ((self.display_db - METER_FLOOR_DBFS) / -METER_FLOOR_DBFS).clamp(0.0, 1.0)
    }

    /// Nombre de barres allumées sur `n` (affichage iPad « ▮▮▮▯ »).
    pub fn bars(&self, n: usize) -> usize {
        (self.level() * n as f32).round() as usize
    }
}

/// Surveillance de l'entrée pendant un enregistrement.
#[derive(Clone, Debug)]
pub struct InputMonitor {
    rate: u64,
    pending: Vec<f32>,
    /// Échantillons consécutifs de silence numérique.
    zero_run: u64,
    no_audio_raised: bool,
    low_volume_raised: bool,
    /// Énergie et nombre d'échantillons non nuls dans la fenêtre courante de volume faible.
    win_energy: f64,
    win_samples: u64,
    win_nonzero: bool,
    /// Crête de la seconde en cours et silence continu (inactivité).
    sec_peak: f32,
    sec_samples: u64,
    inactive_samples: u64,
    inactivity_raised: bool,
}

impl Default for InputMonitor {
    fn default() -> Self {
        Self::new(SAMPLE_RATE)
    }
}

impl InputMonitor {
    /// Nouveau moniteur pour un flux mono à `rate` Hz.
    pub fn new(rate: u32) -> Self {
        InputMonitor {
            rate: rate as u64,
            pending: Vec::with_capacity(BLOCK),
            zero_run: 0,
            no_audio_raised: false,
            low_volume_raised: false,
            win_energy: 0.0,
            win_samples: 0,
            win_nonzero: false,
            sec_peak: 0.0,
            sec_samples: 0,
            inactive_samples: 0,
            inactivity_raised: false,
        }
    }

    /// Temps continu sans son (ms), pour l'affichage de débogage et les tests.
    pub fn inactive_ms(&self) -> u64 {
        self.inactive_samples * 1000 / self.rate
    }

    /// Analyse un tampon mono ; ajoute les avertissements levés à `out`.
    pub fn process(&mut self, x: &[f32], out: &mut Vec<InputWarning>) {
        let mut rest = x;
        while !rest.is_empty() {
            let take = (BLOCK - self.pending.len()).min(rest.len());
            self.pending.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
            if self.pending.len() == BLOCK {
                let block = std::mem::take(&mut self.pending);
                self.block(&block, out);
                self.pending = block;
                self.pending.clear();
            }
        }
    }

    fn block(&mut self, b: &[f32], out: &mut Vec<InputWarning>) {
        let n = b.len() as u64;
        let peak = b.iter().fold(0f32, |m, s| m.max(s.abs()));
        // Silence numérique.
        if peak < 1e-6 {
            self.zero_run += n;
            if !self.no_audio_raised && self.zero_run * 1000 >= NO_AUDIO_DETECT_MS * self.rate {
                self.no_audio_raised = true;
                out.push(InputWarning::NoAudio);
            }
        } else {
            self.zero_run = 0;
            self.win_nonzero = true;
            if self.no_audio_raised {
                self.no_audio_raised = false;
                out.push(InputWarning::AudioRestored);
            }
        }
        // Volume faible : moyenne quadratique sur une fenêtre fixe, hors silence numérique
        // (déjà signalé par « aucun son », qui le remplace).
        self.win_energy += b.iter().map(|s| (*s as f64) * (*s as f64)).sum::<f64>();
        self.win_samples += n;
        if self.win_samples * 1000 >= LOW_VOLUME_WINDOW_MS * self.rate {
            let rms = (self.win_energy / self.win_samples as f64).sqrt() as f32;
            if !self.low_volume_raised && self.win_nonzero && !self.no_audio_raised && to_dbfs(rms) < LOW_VOLUME_DBFS {
                self.low_volume_raised = true;
                out.push(InputWarning::LowVolume);
            }
            self.win_energy = 0.0;
            self.win_samples = 0;
            self.win_nonzero = false;
        }
        // Inactivité : par secondes entières.
        self.sec_peak = self.sec_peak.max(peak);
        self.sec_samples += n;
        if self.sec_samples >= self.rate {
            if to_dbfs(self.sec_peak) >= ACTIVE_PEAK_DBFS {
                self.inactive_samples = 0;
                self.inactivity_raised = false;
            } else {
                self.inactive_samples += self.sec_samples;
                if !self.inactivity_raised && self.inactive_samples * 1000 >= INACTIVITY_STOP_MS * self.rate {
                    self.inactivity_raised = true;
                    out.push(InputWarning::InactivityTimeout);
                }
            }
            self.sec_peak = 0.0;
            self.sec_samples = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm::sine;

    #[test]
    fn meter_levels_and_release() {
        let mut m = LevelMeter::new(48_000);
        m.process(&sine(1000.0, 0.5, 48_000, 4800));
        assert!((m.peak_dbfs() + 6.02).abs() < 0.1);
        let loud = m.level();
        assert!(loud > 0.85 && loud < 0.95, "{loud}");
        // Retombée progressive : 0,1 s de silence → −2,4 dB environ.
        m.process(&[0.0; 4800]);
        assert!(m.level() < loud && m.level() > loud - 0.06, "{}", m.level());
        assert_eq!(m.bars(4), 3);
    }

    #[test]
    fn no_audio_then_restored() {
        let mut mon = InputMonitor::new(48_000);
        let mut w = Vec::new();
        mon.process(&vec![0.0; 48_000 * 6], &mut w);
        assert_eq!(w, vec![InputWarning::NoAudio]);
        w.clear();
        mon.process(&sine(300.0, 0.3, 48_000, 4800), &mut w);
        assert_eq!(w, vec![InputWarning::AudioRestored]);
    }

    #[test]
    fn low_volume_once() {
        let mut mon = InputMonitor::new(48_000);
        let mut w = Vec::new();
        // −60 dBFS environ : faible mais pas nul.
        mon.process(&sine(300.0, 0.0014, 48_000, 48_000 * 25), &mut w);
        assert_eq!(w, vec![InputWarning::LowVolume]);
        let mut w2 = Vec::new();
        mon.process(&sine(300.0, 0.3, 48_000, 48_000 * 11), &mut w2);
        assert!(w2.is_empty());
    }

    #[test]
    fn inactivity_after_fifteen_minutes() {
        let rate = 8_000; // fréquence réduite pour garder le test rapide
        let mut mon = InputMonitor::new(rate);
        let mut w = Vec::new();
        let quiet = sine(200.0, 0.001, rate, rate as usize); // −60 dBFS : « sans son »
        for _ in 0..(14 * 60) {
            mon.process(&quiet, &mut w);
        }
        assert!(!w.contains(&InputWarning::InactivityTimeout));
        // Une seconde de parole remet le compteur à zéro.
        mon.process(&sine(200.0, 0.5, rate, rate as usize), &mut w);
        assert_eq!(mon.inactive_ms(), 0);
        // 15 min + la fenêtre d'analyse en cours (au plus 1 s).
        for _ in 0..(15 * 60 + 2) {
            mon.process(&quiet, &mut w);
        }
        assert_eq!(w.iter().filter(|x| **x == InputWarning::InactivityTimeout).count(), 1);
    }
}
