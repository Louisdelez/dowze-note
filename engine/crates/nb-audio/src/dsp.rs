//! Réglage du son à la lecture (« Réglage du son », écran 26 §4.2) : égaliseur 5 bandes et
//! « Amplification de la voix » (passe-haut, présence, compression de dynamique, limiteur).
//!
//! Les bandes, plages et réglages du compresseur sont **provisoires** (question ouverte n°2 de
//! l'écran 26) : 100 Hz, 300 Hz, 1 kHz, 3 kHz, 8 kHz, ±12 dB.

use crate::pcm::db_to_gain;

/// Fréquences centrales de l'égaliseur (Hz).
pub const EQ_BANDS_HZ: [f32; 5] = [100.0, 300.0, 1000.0, 3000.0, 8000.0];
/// Gain maximal d'une bande (dB).
pub const EQ_MAX_DB: f32 = 12.0;

/// Filtre biquadratique (formes de R. Bristow-Johnson), forme directe transposée II.
#[derive(Clone, Copy, Debug, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn from_coeffs(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> Self {
        Biquad { b0: (b0 / a0) as f32, b1: (b1 / a0) as f32, b2: (b2 / a0) as f32, a1: (a1 / a0) as f32, a2: (a2 / a0) as f32, z1: 0.0, z2: 0.0 }
    }

    /// Filtre en cloche.
    pub fn peaking(rate: u32, f0: f32, q: f32, gain_db: f32) -> Self {
        let a = 10f64.powf(gain_db as f64 / 40.0);
        let w = 2.0 * std::f64::consts::PI * f0 as f64 / rate as f64;
        let alpha = w.sin() / (2.0 * q as f64);
        Self::from_coeffs(1.0 + alpha * a, -2.0 * w.cos(), 1.0 - alpha * a, 1.0 + alpha / a, -2.0 * w.cos(), 1.0 - alpha / a)
    }

    /// Passe-haut du second ordre.
    pub fn highpass(rate: u32, f0: f32, q: f32) -> Self {
        let w = 2.0 * std::f64::consts::PI * f0 as f64 / rate as f64;
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q as f64));
        Self::from_coeffs((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0, 1.0 + alpha, -2.0 * c, 1.0 - alpha)
    }

    /// Filtre un échantillon.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    /// Remet l'état à zéro (après un saut).
    pub fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
}

/// Égaliseur 5 bandes.
#[derive(Clone, Debug)]
pub struct Equalizer {
    rate: u32,
    gains: [f32; 5],
    filters: [Biquad; 5],
}

impl Equalizer {
    /// Égaliseur neutre.
    pub fn new(rate: u32) -> Self {
        let mut e = Equalizer { rate, gains: [0.0; 5], filters: [Biquad::default(); 5] };
        e.set_gains([0.0; 5]);
        e
    }

    /// Gains par bande (dB, bornés à ±12).
    pub fn set_gains(&mut self, gains: [f32; 5]) {
        for (i, g) in gains.iter().enumerate() {
            self.gains[i] = g.clamp(-EQ_MAX_DB, EQ_MAX_DB);
            let state = self.filters[i];
            self.filters[i] = Biquad::peaking(self.rate, EQ_BANDS_HZ[i], 1.0, self.gains[i]);
            // Garde l'état pour éviter un clic au réglage.
            self.filters[i].z1 = state.z1;
            self.filters[i].z2 = state.z2;
        }
    }

    /// Gains courants.
    pub fn gains(&self) -> [f32; 5] {
        self.gains
    }

    /// Vrai si toutes les bandes sont à 0 dB.
    pub fn is_flat(&self) -> bool {
        self.gains.iter().all(|g| g.abs() < 1e-3)
    }

    /// Traite un tampon en place.
    pub fn process(&mut self, x: &mut [f32]) {
        if self.is_flat() {
            return;
        }
        for s in x.iter_mut() {
            let mut v = *s;
            for f in &mut self.filters {
                v = f.tick(v);
            }
            *s = v;
        }
    }

    /// Remet l'état à zéro.
    pub fn reset(&mut self) {
        self.filters.iter_mut().for_each(Biquad::reset);
    }
}

/// Compresseur à détection RMS, attaque/relâchement exponentiels.
#[derive(Clone, Debug)]
pub struct Compressor {
    threshold_db: f32,
    ratio: f32,
    makeup_db: f32,
    attack: f32,
    release: f32,
    env: f32,
}

impl Compressor {
    /// Compresseur (`attack_ms`, `release_ms` à `rate`).
    pub fn new(rate: u32, threshold_db: f32, ratio: f32, attack_ms: f32, release_ms: f32, makeup_db: f32) -> Self {
        let coef = |ms: f32| (-1.0 / (ms * 0.001 * rate as f32)).exp();
        Compressor { threshold_db, ratio, makeup_db, attack: coef(attack_ms), release: coef(release_ms), env: 0.0 }
    }

    /// Gain appliqué (dB) pour un niveau d'entrée (dB) en régime établi.
    pub fn static_gain_db(&self, level_db: f32) -> f32 {
        let over = level_db - self.threshold_db;
        let reduction = if over > 0.0 { over - over / self.ratio } else { 0.0 };
        self.makeup_db - reduction
    }

    /// Traite un échantillon.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let p = x * x;
        let c = if p > self.env { self.attack } else { self.release };
        self.env = c * self.env + (1.0 - c) * p;
        let level_db = 10.0 * self.env.max(1e-12).log10();
        x * db_to_gain(self.static_gain_db(level_db))
    }

    /// Remet l'enveloppe à zéro.
    pub fn reset(&mut self) {
        self.env = 0.0;
    }
}

/// « Amplification de la voix » : passe-haut 90 Hz, présence +5 dB à 2,5 kHz, compression 4:1
/// sous −30 dBFS avec gain de rattrapage, limiteur doux à −1 dBFS. `amount` (0..1) dose le
/// mélange et le rattrapage.
#[derive(Clone, Debug)]
pub struct VoiceBoost {
    amount: f32,
    hp: Biquad,
    presence: Biquad,
    comp: Compressor,
}

impl VoiceBoost {
    /// Chaîne inactive (`amount = 0`).
    pub fn new(rate: u32) -> Self {
        VoiceBoost {
            amount: 0.0,
            hp: Biquad::highpass(rate, 90.0, 0.707),
            presence: Biquad::peaking(rate, 2500.0, 0.9, 5.0),
            comp: Compressor::new(rate, -30.0, 4.0, 5.0, 150.0, 14.0),
        }
    }

    /// Dosage 0 (coupé) à 1 (maximal).
    pub fn set_amount(&mut self, amount: f32) {
        self.amount = amount.clamp(0.0, 1.0);
    }

    /// Dosage courant.
    pub fn amount(&self) -> f32 {
        self.amount
    }

    /// Traite en place.
    pub fn process(&mut self, x: &mut [f32]) {
        if self.amount <= 0.0 {
            return;
        }
        let a = self.amount;
        for s in x.iter_mut() {
            let dry = *s;
            let wet = self.comp.tick(self.presence.tick(self.hp.tick(dry)));
            *s = soft_limit(dry + (wet - dry) * a);
        }
    }

    /// Remet l'état à zéro.
    pub fn reset(&mut self) {
        self.hp.reset();
        self.presence.reset();
        self.comp.reset();
    }
}

/// Limiteur doux : linéaire jusqu'à −6 dBFS, tangente hyperbolique au-delà, plafond −1 dBFS.
#[inline]
pub fn soft_limit(x: f32) -> f32 {
    const KNEE: f32 = 0.5;
    const CEIL: f32 = 0.891; // −1 dBFS
    let ax = x.abs();
    if ax <= KNEE {
        x
    } else {
        let y = KNEE + (CEIL - KNEE) * ((ax - KNEE) / (CEIL - KNEE)).tanh();
        y.copysign(x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm::{sine, to_dbfs};

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn eq_boosts_band() {
        let mut eq = Equalizer::new(48_000);
        eq.set_gains([0.0, 0.0, 6.0, 0.0, 0.0]);
        let mut x = sine(1000.0, 0.1, 48_000, 48_000);
        eq.process(&mut x);
        let gain = to_dbfs(rms(&x[4800..])) - to_dbfs(0.1 / 2f32.sqrt());
        assert!((gain - 6.0).abs() < 0.3, "{gain}");
        // Une bande éloignée reste presque intacte.
        let mut y = sine(8000.0, 0.1, 48_000, 48_000);
        eq.process(&mut y);
        assert!((to_dbfs(rms(&y[4800..])) - to_dbfs(0.1 / 2f32.sqrt())).abs() < 1.0);
    }

    #[test]
    fn voice_boost_raises_quiet_speech_and_limits() {
        let mut vb = VoiceBoost::new(48_000);
        vb.set_amount(1.0);
        let mut quiet = sine(500.0, 0.02, 48_000, 48_000);
        let before = rms(&quiet);
        vb.process(&mut quiet);
        assert!(to_dbfs(rms(&quiet[9600..])) - to_dbfs(before) > 6.0);
        let mut loud = sine(500.0, 1.0, 48_000, 48_000);
        vb.process(&mut loud);
        assert!(loud.iter().all(|s| s.abs() <= 0.892));
        assert_eq!(soft_limit(0.3), 0.3);
    }

    #[test]
    fn compressor_static_curve() {
        let c = Compressor::new(48_000, -30.0, 4.0, 5.0, 150.0, 0.0);
        assert_eq!(c.static_gain_db(-40.0), 0.0);
        assert!((c.static_gain_db(-10.0) + 15.0).abs() < 1e-4);
    }
}
