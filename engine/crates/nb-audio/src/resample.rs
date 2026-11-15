//! Conversion de fréquence d'échantillonnage en flux (mono).
//!
//! Sinc fenêtré (Blackman) de 32 coefficients, table polyphase de 512 phases interpolée
//! linéairement : rapport quelconque (44,1 → 48 kHz, 48 → 16 kHz…), aucune latence de
//! positionnement (l'échantillon de sortie `n` correspond exactement à l'instant `n / fs_out`),
//! 16 échantillons d'entrée d'anticipation. Passe-bas à 97 % de la plus petite des deux
//! fréquences de Nyquist.

const HALF_TAPS: usize = 16;
const PHASES: usize = 512;

/// Rééchantillonneur en flux.
#[derive(Clone, Debug)]
pub struct Resampler {
    in_rate: u32,
    out_rate: u32,
    base_step: f64,
    step: f64,
    /// Rééchantillonnage forcé même à fréquences égales (correction de dérive).
    adaptive: bool,
    /// Table `[phase][tap]`, `PHASES + 1` lignes (la dernière pour l'interpolation).
    table: Vec<f32>,
    buf: Vec<f32>,
    /// Position (dans `buf`) du prochain échantillon de sortie.
    pos: f64,
}

impl Resampler {
    /// Nouveau rééchantillonneur `in_rate` → `out_rate`.
    pub fn new(in_rate: u32, out_rate: u32) -> Self {
        let step = in_rate as f64 / out_rate as f64;
        let fc = 0.5 * (out_rate as f64 / in_rate as f64).min(1.0) * 0.97;
        let taps = 2 * HALF_TAPS;
        let mut table = vec![0f32; (PHASES + 1) * taps];
        for ph in 0..=PHASES {
            let frac = ph as f64 / PHASES as f64;
            let mut sum = 0.0;
            for t in 0..taps {
                // Distance entre l'instant voulu et l'échantillon `t` de la fenêtre.
                let x = frac + (HALF_TAPS as f64 - 1.0) - t as f64;
                let v = 2.0 * fc * sinc(2.0 * fc * x) * blackman(x / HALF_TAPS as f64);
                table[ph * taps + t] = v as f32;
                sum += v;
            }
            // Gain unitaire en continu pour chaque phase.
            if sum.abs() > 1e-9 {
                for t in 0..taps {
                    table[ph * taps + t] /= sum as f32;
                }
            }
        }
        Resampler { in_rate, out_rate, base_step: step, step, adaptive: false, table, buf: vec![0.0; HALF_TAPS - 1], pos: (HALF_TAPS - 1) as f64 }
    }

    /// Rééchantillonneur dont le rapport peut être ajusté finement en cours de route
    /// ([`Resampler::set_trim`]) pour compenser la dérive entre deux horloges.
    pub fn adaptive(in_rate: u32, out_rate: u32) -> Self {
        let mut r = Self::new(in_rate, out_rate);
        r.adaptive = true;
        r
    }

    /// Correction relative du rapport (ex. `1e-4` = la source avance de 100 ppm : on consomme
    /// 100 ppm d'entrée de plus par échantillon produit). Bornée à ±1 %.
    pub fn set_trim(&mut self, trim: f64) {
        self.step = self.base_step * (1.0 + trim.clamp(-0.01, 0.01));
    }

    /// Fréquence d'entrée.
    pub fn in_rate(&self) -> u32 {
        self.in_rate
    }

    /// Fréquence de sortie.
    pub fn out_rate(&self) -> u32 {
        self.out_rate
    }

    /// Vrai si les deux fréquences sont égales (copie directe).
    pub fn is_identity(&self) -> bool {
        self.in_rate == self.out_rate && !self.adaptive
    }

    /// Repart de zéro (après un saut).
    pub fn reset(&mut self) {
        self.buf.clear();
        self.buf.resize(HALF_TAPS - 1, 0.0);
        self.pos = (HALF_TAPS - 1) as f64;
    }

    /// Ajoute `input` et écrit dans `out` tous les échantillons de sortie calculables.
    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        if self.is_identity() {
            out.extend_from_slice(input);
            return;
        }
        self.buf.extend_from_slice(input);
        let taps = 2 * HALF_TAPS;
        while (self.pos.floor() as usize) + HALF_TAPS < self.buf.len() {
            let i0 = self.pos.floor() as usize;
            let frac = self.pos - i0 as f64;
            let fp = frac * PHASES as f64;
            let ph = (fp.floor() as usize).min(PHASES - 1);
            let w = (fp - ph as f64) as f32;
            let start = i0 + 1 - HALF_TAPS;
            let a = &self.table[ph * taps..ph * taps + taps];
            let b = &self.table[(ph + 1) * taps..(ph + 1) * taps + taps];
            let window = &self.buf[start..start + taps];
            let mut acc = 0.0f32;
            for t in 0..taps {
                acc += window[t] * (a[t] + (b[t] - a[t]) * w);
            }
            out.push(acc);
            self.pos += self.step;
        }
        // Libère l'historique consommé.
        let keep_from = (self.pos.floor() as usize).saturating_sub(HALF_TAPS - 1);
        if keep_from > 4096 {
            self.buf.drain(..keep_from);
            self.pos -= keep_from as f64;
        }
    }

    /// Vide l'anticipation en fin de flux (ajoute des zéros).
    pub fn flush(&mut self, out: &mut Vec<f32>) {
        if self.is_identity() {
            return;
        }
        let pending = (self.buf.len() as f64 - self.pos).max(0.0);
        let expected = (pending / self.step).ceil() as usize;
        let before = out.len();
        self.process(&[0.0; HALF_TAPS + 1], out);
        out.truncate(before + expected);
    }

    /// Convertit un tampon complet (commodité, non en flux).
    pub fn convert(input: &[f32], in_rate: u32, out_rate: u32) -> Vec<f32> {
        let mut r = Resampler::new(in_rate, out_rate);
        let mut out = Vec::with_capacity((input.len() as f64 / r.step) as usize + 8);
        r.process(input, &mut out);
        r.flush(&mut out);
        out
    }
}

fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-12 {
        1.0
    } else {
        let px = std::f64::consts::PI * x;
        px.sin() / px
    }
}

/// Fenêtre de Blackman sur [−1, 1].
fn blackman(u: f64) -> f64 {
    if u.abs() >= 1.0 {
        return 0.0;
    }
    let a = std::f64::consts::PI * (u + 1.0);
    0.42 - 0.5 * a.cos() + 0.08 * (2.0 * a).cos()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm::sine;

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn length_and_tone_preserved() {
        let x = sine(1000.0, 0.5, 44_100, 44_100);
        let y = Resampler::convert(&x, 44_100, 48_000);
        assert!((y.len() as i64 - 48_000).abs() <= 2, "{}", y.len());
        // Même ton : comparer à une sinusoïde idéale à 48 kHz (hors bords).
        let ideal = sine(1000.0, 0.5, 48_000, 48_000);
        let err: f32 = y[200..47_000].iter().zip(&ideal[200..47_000]).map(|(a, b)| (a - b).powi(2)).sum::<f32>() / 46_800.0;
        assert!(err.sqrt() < 0.01, "erreur {}", err.sqrt());
        assert!((rms(&y[200..47_000]) - 0.3535).abs() < 0.01);
    }

    #[test]
    fn downsampling_filters_aliases() {
        // 20 kHz à 48 kHz → 16 kHz : au-dessus de Nyquist, doit être fortement atténué.
        let x = sine(20_000.0, 0.5, 48_000, 48_000);
        let y = Resampler::convert(&x, 48_000, 16_000);
        assert!(rms(&y[100..15_000]) < 0.01, "{}", rms(&y[100..15_000]));
    }

    #[test]
    fn streaming_equals_batch() {
        let x = sine(440.0, 0.3, 16_000, 16_000);
        let batch = Resampler::convert(&x, 16_000, 48_000);
        let mut r = Resampler::new(16_000, 48_000);
        let mut out = Vec::new();
        for c in x.chunks(123) {
            r.process(c, &mut out);
        }
        r.flush(&mut out);
        assert_eq!(out.len(), batch.len());
        assert!(out.iter().zip(&batch).all(|(a, b)| (a - b).abs() < 1e-6));
    }
}
