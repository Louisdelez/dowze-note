//! Filtrage des échantillons : filtre One-Euro (Casiez et al., 2012) en 2D.
//!
//! La fréquence de coupure s'adapte à la vitesse : forte stabilisation quand le stylet est lent
//! (supprime le tremblement), faible retard quand il est rapide. Le niveau de stabilisation
//! utilisateur (0 / 0,3 / 0,6 / 1,0) choisit `min_cutoff` et `beta` par interpolation
//! logarithmique entre les bornes de [`InkConstants`]. Niveau 0 = aucun filtrage.

use crate::constants::InkConstants;
use crate::geom::Vec2;

#[inline]
fn smoothing_alpha(cutoff_hz: f32, dt_s: f32) -> f32 {
    let tau = 1.0 / (core::f32::consts::TAU * cutoff_hz.max(1e-3));
    1.0 / (1.0 + tau / dt_s)
}

/// Filtre One-Euro 2D (une seule coupure pour x et y, pilotée par la vitesse 2D).
#[derive(Clone, Copy, Debug)]
pub struct OneEuro2 {
    pub min_cutoff: f32,
    pub beta: f32,
    pub d_cutoff: f32,
    enabled: bool,
    prev: Option<(Vec2, f64)>,
    dpos: Vec2,
}

impl OneEuro2 {
    pub fn new(min_cutoff: f32, beta: f32, d_cutoff: f32) -> Self {
        Self { min_cutoff, beta, d_cutoff, enabled: true, prev: None, dpos: Vec2::ZERO }
    }

    /// Filtre réglé pour un niveau de stabilisation 0..1.
    pub fn for_level(level: f32, c: &InkConstants) -> Self {
        let s = level.clamp(0.0, 1.0);
        let lerp_log = |a: f32, b: f32| (a.ln() + (b.ln() - a.ln()) * s).exp();
        let mut f = Self::new(
            lerp_log(c.one_euro_min_cutoff_low, c.one_euro_min_cutoff_high),
            lerp_log(c.one_euro_beta_low, c.one_euro_beta_high),
            c.one_euro_d_cutoff,
        );
        f.enabled = s > 0.0;
        f
    }

    pub fn reset(&mut self) {
        self.prev = None;
        self.dpos = Vec2::ZERO;
    }

    /// Filtre une position au temps `t_ms`.
    pub fn filter(&mut self, p: Vec2, t_ms: f64) -> Vec2 {
        if !self.enabled {
            self.prev = Some((p, t_ms));
            return p;
        }
        let Some((prev, prev_t)) = self.prev else {
            self.prev = Some((p, t_ms));
            return p;
        };
        let dt = (((t_ms - prev_t) / 1000.0) as f32).max(0.0005);
        let raw_d = (p - prev) * (1.0 / dt);
        let ad = smoothing_alpha(self.d_cutoff, dt);
        self.dpos = self.dpos.lerp(raw_d, ad);
        let cutoff = self.min_cutoff + self.beta * self.dpos.length();
        let a = smoothing_alpha(cutoff, dt);
        let out = prev.lerp(p, a);
        self.prev = Some((out, t_ms));
        out
    }

    /// Dernière valeur filtrée.
    pub fn last(&self) -> Option<Vec2> {
        self.prev.map(|(p, _)| p)
    }

    /// Vitesse filtrée (pt/s).
    pub fn velocity(&self) -> Vec2 {
        self.dpos
    }
}

/// Passe-bas simple du premier ordre (pression).
#[derive(Clone, Copy, Debug)]
pub struct LowPass {
    pub cutoff_hz: f32,
    state: Option<(f32, f64)>,
}

impl LowPass {
    pub fn new(cutoff_hz: f32) -> Self {
        Self { cutoff_hz, state: None }
    }
    pub fn filter(&mut self, v: f32, t_ms: f64) -> f32 {
        let out = match self.state {
            None => v,
            Some((prev, pt)) => {
                let dt = (((t_ms - pt) / 1000.0) as f32).max(0.0005);
                prev + (v - prev) * smoothing_alpha(self.cutoff_hz, dt)
            }
        };
        self.state = Some((out, t_ms));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::vec2;

    #[test]
    fn level_zero_is_passthrough() {
        let c = InkConstants::default();
        let mut f = OneEuro2::for_level(0.0, &c);
        for i in 0..10 {
            let p = vec2(i as f32 * 3.0, (i * i) as f32);
            assert_eq!(f.filter(p, i as f64 * 8.0), p);
        }
    }

    #[test]
    fn reduces_jitter() {
        let c = InkConstants::default();
        let mut f = OneEuro2::for_level(0.6, &c);
        let mut raw_var = 0.0;
        let mut out_var = 0.0;
        for i in 0..400 {
            let t = i as f64 * 4.0;
            let jitter = if i % 2 == 0 { 0.4 } else { -0.4 };
            let p = vec2(100.0, 100.0 + jitter);
            let o = f.filter(p, t);
            if i > 50 {
                raw_var += jitter * jitter;
                out_var += (o.y - 100.0) * (o.y - 100.0);
            }
        }
        assert!(out_var < raw_var * 0.1, "{out_var} vs {raw_var}");
    }
}
