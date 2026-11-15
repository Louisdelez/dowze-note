//! Échantillons PCM : constantes de format, conversions, mixage, signaux synthétiques et
//! formatage du temps.

/// Fréquence interne (Hz). Opus code nativement à 48 kHz ; tout est ramené à cette fréquence.
pub const SAMPLE_RATE: u32 = 48_000;
/// Échantillons par milliseconde à [`SAMPLE_RATE`].
pub const SAMPLES_PER_MS: u64 = (SAMPLE_RATE / 1000) as u64;

/// Millisecondes → échantillons à 48 kHz.
pub fn ms_to_samples(ms: u64) -> u64 {
    ms * SAMPLES_PER_MS
}

/// Échantillons à 48 kHz → millisecondes (arrondi inférieur).
pub fn samples_to_ms(samples: u64) -> u64 {
    samples / SAMPLES_PER_MS
}

/// Mixe un tampon entrelacé de `channels` canaux en mono (moyenne), en ajoutant à `out`.
pub fn downmix_into(interleaved: &[f32], channels: usize, out: &mut Vec<f32>) {
    if channels <= 1 {
        out.extend_from_slice(interleaved);
        return;
    }
    let inv = 1.0 / channels as f32;
    out.extend(interleaved.chunks_exact(channels).map(|f| f.iter().sum::<f32>() * inv));
}

/// Duplique un signal mono vers `channels` canaux entrelacés.
pub fn upmix(mono: &[f32], channels: usize, out: &mut [f32]) {
    if channels == 0 {
        return;
    }
    for (frame, &s) in out.chunks_exact_mut(channels).zip(mono) {
        frame.fill(s);
    }
}

/// `f32` [-1, 1] → `i16` avec saturation.
pub fn f32_to_i16(s: f32) -> i16 {
    (s.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

/// `i16` → `f32`.
pub fn i16_to_f32(s: i16) -> f32 {
    s as f32 / 32768.0
}

/// Amplitude → dBFS (−∞ remplacé par −120).
pub fn to_dbfs(amplitude: f32) -> f32 {
    if amplitude <= 1e-6 {
        -120.0
    } else {
        20.0 * amplitude.log10()
    }
}

/// dB → gain linéaire.
pub fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// Sinusoïde de test (`amp` crête) à la fréquence `rate`.
pub fn sine(freq: f32, amp: f32, rate: u32, samples: usize) -> Vec<f32> {
    let w = 2.0 * std::f64::consts::PI * freq as f64 / rate as f64;
    (0..samples).map(|i| (amp as f64 * (w * i as f64).sin()) as f32).collect()
}

/// Générateur pseudo-aléatoire déterministe (xorshift) : bruit blanc de test.
#[derive(Clone, Debug)]
pub struct Noise(u64);

impl Noise {
    /// Graine non nulle.
    pub fn new(seed: u64) -> Self {
        Noise(seed.max(1))
    }

    /// Échantillon uniforme dans [−1, 1].
    pub fn next_sample(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

/// Signal « voix » synthétique : sinusoïdes harmoniques modulées en syllabes (≈ 4 Hz), pour les
/// tests de bout en bout sans micro.
pub fn synthetic_voice(rate: u32, samples: usize, amp: f32) -> Vec<f32> {
    synthetic_voice_range(rate, 0, samples, amp)
}

/// Morceau `[start, start + len)` de [`synthetic_voice`] (génération en flux).
pub fn synthetic_voice_range(rate: u32, start: usize, len: usize, amp: f32) -> Vec<f32> {
    (start..start + len)
        .map(|i| {
            let t = i as f32 / rate as f32;
            let f0 = 140.0 + 25.0 * (2.0 * std::f32::consts::PI * 0.7 * t).sin();
            let mut s = 0.0;
            for h in 1..=5 {
                s += (2.0 * std::f32::consts::PI * f0 * h as f32 * t).sin() / h as f32;
            }
            let env = (0.5 - 0.5 * (2.0 * std::f32::consts::PI * 4.0 * t).cos()).powf(1.5);
            let noise = Noise::new((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1).next_sample();
            amp * (0.6 * s * env + 0.02 * noise)
        })
        .collect()
}

/// Minuteur affiché : `m:ss`, ou `h:mm:ss` à partir d'une heure (écran 26 §4.1).
pub fn format_clock(ms: u64) -> String {
    let s = ms / 1000;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_format() {
        assert_eq!(format_clock(0), "0:00");
        assert_eq!(format_clock(65_400), "1:05");
        assert_eq!(format_clock(3_600_000 + 61_000), "1:01:01");
    }

    #[test]
    fn downmix_and_upmix() {
        let mut out = Vec::new();
        downmix_into(&[1.0, 0.0, 0.5, 0.5], 2, &mut out);
        assert_eq!(out, vec![0.5, 0.5]);
        let mut st = [0.0; 4];
        upmix(&out, 2, &mut st);
        assert_eq!(st, [0.5; 4]);
    }

    #[test]
    fn conversions() {
        assert_eq!(f32_to_i16(2.0), 32767);
        assert!((i16_to_f32(16384) - 0.5).abs() < 1e-4);
        assert_eq!(ms_to_samples(20), 960);
        assert_eq!(samples_to_ms(48_000), 1000);
        assert!((to_dbfs(1.0)).abs() < 1e-6);
    }
}
