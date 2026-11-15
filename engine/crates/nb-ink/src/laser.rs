//! Pointeur laser : traînée éphémère qui s'efface avec le temps (jamais enregistrée).

use crate::geom::Vec2;
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub struct LaserTrail {
    pub fade_ms: f32,
    points: VecDeque<(Vec2, f64)>,
}

impl LaserTrail {
    pub fn new(fade_ms: f32) -> Self {
        Self { fade_ms, points: VecDeque::new() }
    }
    /// Ajoute une position. `pen_up` coupe la traînée (nouveau segment).
    pub fn push(&mut self, p: Vec2, t_ms: f64) {
        self.points.push_back((p, t_ms));
    }
    /// Marque une levée : un point « NaN » sépare les traînées.
    pub fn lift(&mut self, t_ms: f64) {
        self.points.push_back((Vec2 { x: f32::NAN, y: f32::NAN }, t_ms));
    }
    /// Supprime les points complètement effacés.
    pub fn prune(&mut self, now_ms: f64) {
        while let Some((_, t)) = self.points.front() {
            if now_ms - t > self.fade_ms as f64 {
                self.points.pop_front();
            } else {
                break;
            }
        }
    }
    pub fn is_empty(&self) -> bool {
        self.points.iter().all(|(p, _)| p.x.is_nan())
    }
    /// Segments visibles `(a, b, alpha_a, alpha_b)` au temps `now_ms`.
    pub fn segments(&self, now_ms: f64) -> Vec<(Vec2, Vec2, f32, f32)> {
        let alpha = |t: f64| (1.0 - ((now_ms - t) as f32 / self.fade_ms)).clamp(0.0, 1.0);
        let v: Vec<_> = self.points.iter().copied().collect();
        v.windows(2)
            .filter(|w| !w[0].0.x.is_nan() && !w[1].0.x.is_nan())
            .map(|w| (w[0].0, w[1].0, alpha(w[0].1), alpha(w[1].1)))
            .filter(|s| s.3 > 0.0)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::vec2;
    #[test]
    fn fades() {
        let mut l = LaserTrail::new(500.0);
        l.push(vec2(0.0, 0.0), 0.0);
        l.push(vec2(1.0, 0.0), 100.0);
        l.lift(100.0);
        l.push(vec2(5.0, 0.0), 200.0);
        l.push(vec2(6.0, 0.0), 300.0);
        assert_eq!(l.segments(300.0).len(), 2);
        l.prune(650.0);
        assert_eq!(l.segments(650.0).len(), 1);
        l.prune(1000.0);
        assert!(l.is_empty());
    }
}
