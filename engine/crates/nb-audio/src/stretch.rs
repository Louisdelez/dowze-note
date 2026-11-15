//! Changement de vitesse sans changement de hauteur : WSOLA (Waveform Similarity Overlap-Add).
//!
//! Trames de 32 ms (1536 échantillons à 48 kHz), fenêtre de Hann périodique, recouvrement de
//! 50 % (la somme des fenêtres vaut exactement 1), recherche de la meilleure similarité sur
//! ±8 ms autour de la position nominale (corrélation normalisée, décimée par 4 puis affinée).
//! À vitesse 1 la recherche est sautée : la sortie reproduit l'entrée à l'échantillon près
//! (après le fondu d'entrée de 16 ms qui suit un saut).
//!
//! Chaque échantillon produit garde sa position dans la source ([`Wsola::position`]) : c'est la
//! position de lecture affichée et celle qui pilote la relecture de l'encre.

/// Vitesse minimale.
pub const MIN_SPEED: f32 = 0.5;
/// Vitesse maximale.
pub const MAX_SPEED: f32 = 2.0;
/// Vitesses proposées par le menu (écran 26 §4.2 : 0,7×, Normale, 1,25×, 1,5×, 2×).
pub const SPEED_PRESETS: [f32; 5] = [0.7, 1.0, 1.25, 1.5, 2.0];

const N: usize = 1536;
const HS: usize = N / 2;
const TOL: i64 = 384;
const DECIM: usize = 4;

/// Étireur temporel en flux (mono).
#[derive(Clone, Debug)]
pub struct Wsola {
    speed: f64,
    window: Vec<f32>,
    /// Entrée tamponnée ; `input[0]` est l'échantillon source `input_base`.
    input: Vec<f32>,
    input_base: u64,
    /// La source est épuisée ; `input_end` = position de fin.
    input_end: Option<u64>,
    /// Position nominale de la prochaine trame d'analyse.
    next_analysis: f64,
    prev_actual: Option<u64>,
    acc: Vec<f32>,
    ready: Vec<f32>,
    ready_head: usize,
    ready_pos0: f64,
    ready_speed: f64,
    done: bool,
}

impl Wsola {
    /// Étireur positionné à l'échantillon source `pos`.
    pub fn new(pos: u64) -> Self {
        let window = (0..N).map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / N as f32).cos()).collect();
        let mut w = Wsola {
            speed: 1.0,
            window,
            input: Vec::new(),
            input_base: pos,
            input_end: None,
            next_analysis: pos as f64,
            prev_actual: None,
            acc: vec![0.0; N],
            ready: Vec::with_capacity(HS),
            ready_head: 0,
            ready_pos0: pos as f64,
            ready_speed: 1.0,
            done: false,
        };
        w.reset(pos);
        w
    }

    /// Vitesse (bornée à [`MIN_SPEED`, `MAX_SPEED`]). Prend effet à la trame suivante.
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.clamp(MIN_SPEED, MAX_SPEED) as f64;
    }

    /// Vitesse courante.
    pub fn speed(&self) -> f32 {
        self.speed as f32
    }

    /// Repart de l'échantillon source `pos` (saut). La source doit ensuite fournir l'audio à
    /// partir de `pos`.
    pub fn reset(&mut self, pos: u64) {
        self.input.clear();
        self.input_base = pos;
        self.input_end = None;
        self.next_analysis = pos as f64;
        self.prev_actual = None;
        self.acc.iter_mut().for_each(|x| *x = 0.0);
        self.ready.clear();
        self.ready_head = 0;
        self.ready_pos0 = pos as f64;
        self.ready_speed = self.speed;
        self.done = false;
    }

    /// Position source (échantillons) du prochain échantillon produit.
    pub fn position(&self) -> f64 {
        self.ready_pos0 + self.ready_head as f64 * self.ready_speed
    }

    /// Tout a été produit.
    pub fn is_done(&self) -> bool {
        self.done && self.ready_head >= self.ready.len()
    }

    /// Remplit `out` en tirant l'entrée de `src` (qui ajoute au plus `max` échantillons à son
    /// tampon et renvoie le nombre ajouté, 0 en fin de source). Renvoie le nombre produit.
    pub fn render(&mut self, out: &mut [f32], src: &mut dyn FnMut(&mut Vec<f32>, usize) -> usize) -> usize {
        let mut n = 0;
        while n < out.len() {
            if self.ready_head >= self.ready.len() {
                if self.done || !self.produce(src) {
                    break;
                }
                continue;
            }
            let k = (out.len() - n).min(self.ready.len() - self.ready_head);
            out[n..n + k].copy_from_slice(&self.ready[self.ready_head..self.ready_head + k]);
            self.ready_head += k;
            n += k;
        }
        n
    }

    fn sample(&self, abs: i64) -> f32 {
        let i = abs - self.input_base as i64;
        if i < 0 {
            0.0
        } else {
            self.input.get(i as usize).copied().unwrap_or(0.0)
        }
    }

    /// Assure que l'entrée couvre jusqu'à `abs_end` (exclu) ; faux si la source est finie avant.
    fn ensure(&mut self, abs_end: u64, src: &mut dyn FnMut(&mut Vec<f32>, usize) -> usize) {
        while self.input_end.is_none() && self.input_base + (self.input.len() as u64) < abs_end {
            let want = (abs_end - self.input_base - self.input.len() as u64) as usize;
            let got = src(&mut self.input, want.max(1024));
            if got == 0 {
                self.input_end = Some(self.input_base + self.input.len() as u64);
            }
        }
    }

    fn produce(&mut self, src: &mut dyn FnMut(&mut Vec<f32>, usize) -> usize) -> bool {
        let speed = self.speed;
        let a = self.next_analysis.round() as i64;
        let natural = self.prev_actual.map(|p| p as i64 + HS as i64);
        let search = natural.is_some() && (speed - 1.0).abs() > 1e-6;
        let reach = a + if search { TOL } else { 0 } + N as i64;
        let reach = reach.max(natural.map(|x| x + N as i64).unwrap_or(0));
        self.ensure(reach.max(0) as u64, src);
        // Un échantillon produit à la position p vient de la trame k telle que
        // a_k ≤ p < a_k + HS·vitesse : on s'arrête à la fin de la source.
        let mut emit = HS;
        if let Some(end) = self.input_end {
            let left = end as f64 - self.next_analysis;
            if left <= 0.0 {
                self.done = true;
                return false;
            }
            emit = ((left / speed).ceil() as usize).min(HS);
            if emit < HS {
                self.done = true;
            }
        }
        let x = match natural {
            Some(nat) if search => self.best_offset(a, nat),
            _ => a.max(self.input_base as i64),
        };
        for i in 0..N {
            self.acc[i] += self.window[i] * self.sample(x + i as i64);
        }
        self.ready.clear();
        self.ready.extend_from_slice(&self.acc[..emit]);
        self.ready_head = 0;
        self.ready_pos0 = self.next_analysis;
        self.ready_speed = speed;
        self.acc.copy_within(HS.., 0);
        self.acc[N - HS..].iter_mut().for_each(|v| *v = 0.0);
        self.prev_actual = Some(x as u64);
        self.next_analysis += HS as f64 * speed;
        // Libère l'entrée qui ne servira plus.
        let keep_from = (self.next_analysis as i64 - TOL).min(x + HS as i64).max(self.input_base as i64) as u64;
        let drop = (keep_from - self.input_base) as usize;
        if drop > 8192 {
            self.input.drain(..drop);
            self.input_base += drop as u64;
        }
        true
    }

    /// Décalage δ ∈ [−TOL, TOL] maximisant la similarité entre la trame candidate et la suite
    /// naturelle de la trame précédente.
    fn best_offset(&self, a: i64, natural: i64) -> i64 {
        let lo = (a - TOL).max(self.input_base as i64);
        let hi = a + TOL;
        let corr = |x: i64, step: usize| -> f32 {
            let (mut xy, mut xx, mut yy) = (0f32, 0f32, 0f32);
            let mut i = 0;
            while i < N {
                let u = self.sample(x + i as i64);
                let v = self.sample(natural + i as i64);
                xy += u * v;
                xx += u * u;
                yy += v * v;
                i += step;
            }
            xy / ((xx * yy).sqrt() + 1e-9)
        };
        let (mut best, mut best_c) = (a.clamp(lo, hi), f32::MIN);
        let mut x = lo;
        while x <= hi {
            let c = corr(x, DECIM);
            if c > best_c {
                best_c = c;
                best = x;
            }
            x += 2;
        }
        let coarse = best;
        for x in (coarse - 2).max(lo)..=(coarse + 2).min(hi) {
            let c = corr(x, 2);
            if c > best_c {
                best_c = c;
                best = x;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm::{sine, synthetic_voice};

    fn run(input: &[f32], speed: f32) -> (Vec<f32>, Vec<f64>) {
        let mut w = Wsola::new(0);
        w.set_speed(speed);
        let mut pos = 0usize;
        let mut src = |buf: &mut Vec<f32>, max: usize| {
            let n = max.min(input.len() - pos);
            buf.extend_from_slice(&input[pos..pos + n]);
            pos += n;
            n
        };
        let mut out = Vec::new();
        let mut positions = Vec::new();
        let mut block = [0f32; 480];
        loop {
            positions.push(w.position());
            let n = w.render(&mut block, &mut src);
            out.extend_from_slice(&block[..n]);
            if n < block.len() {
                break;
            }
        }
        (out, positions)
    }

    #[test]
    fn duration_scales_with_speed() {
        let x = synthetic_voice(48_000, 48_000 * 4, 0.5);
        for &s in &[0.5f32, 0.7, 1.0, 1.25, 1.5, 2.0] {
            let (y, pos) = run(&x, s);
            let expected = x.len() as f64 / s as f64;
            let err = (y.len() as f64 - expected).abs();
            assert!(err < 2.0 * HS as f64, "vitesse {s} : {} attendu {expected}", y.len());
            // Positions croissantes, dernière ≈ fin de la source.
            assert!(pos.windows(2).all(|w| w[1] >= w[0]));
            assert!((pos.last().unwrap() - x.len() as f64).abs() < 2.0 * N as f64, "{}", pos.last().unwrap());
        }
    }

    #[test]
    fn unity_speed_is_transparent() {
        let x = sine(440.0, 0.5, 48_000, 48_000);
        let (y, _) = run(&x, 1.0);
        assert_eq!(y.len(), x.len());
        let err = y[HS..].iter().zip(&x[HS..]).map(|(a, b)| (a - b).abs()).fold(0f32, f32::max);
        assert!(err < 1e-5, "{err}");
    }

    #[test]
    fn pitch_preserved_at_double_speed() {
        // 440 Hz à 2× reste 440 Hz : compter les passages par zéro sur 0,5 s de sortie.
        let x = sine(440.0, 0.5, 48_000, 48_000 * 3);
        let (y, _) = run(&x, 2.0);
        let seg = &y[4_800..28_800];
        let zc = seg.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((215..=225).contains(&zc), "{zc} passages pour 0,5 s");
    }
}
