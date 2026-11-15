//! Gomme vectorielle : test de trait entier et découpe partielle.
//!
//! La gomme est un chemin (polyligne) de rayon `radius`. Un point de la ligne centrale est
//! « gommé » quand la gomme touche l'encre, c.-à-d. quand sa distance au chemin est inférieure
//! à `radius + largeur/2`. Les morceaux restants deviennent des traits indépendants (même
//! pinceau), avec leurs bouts ronds qui s'arrêtent au bord de la gomme.

use crate::geom::{point_segment_distance, segment_segment_distance, Rect, Vec2};
use crate::stroke::{points_bounds, Stroke, StrokePoint};
use crate::tool::Layer;

/// Chemin de gomme.
#[derive(Clone, Debug, PartialEq)]
pub struct EraserPath {
    pub points: Vec<Vec2>,
    pub radius: f32,
}

impl EraserPath {
    pub fn new(points: Vec<Vec2>, radius: f32) -> Self {
        Self { points, radius }
    }
    /// Segment de gomme (déplacement entre deux événements).
    pub fn segment(a: Vec2, b: Vec2, radius: f32) -> Self {
        Self { points: vec![a, b], radius }
    }
    pub fn bounds(&self) -> Rect {
        let mut r = Rect::EMPTY;
        for p in &self.points {
            r.include_circle(*p, self.radius);
        }
        r
    }
    /// Distance d'un point au chemin.
    pub fn distance(&self, p: Vec2) -> f32 {
        match self.points.len() {
            0 => f32::MAX,
            1 => p.distance(self.points[0]),
            _ => self.points.windows(2).map(|w| point_segment_distance(p, w[0], w[1]).0).fold(f32::MAX, f32::min),
        }
    }
    fn segments(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        let single = (self.points.len() == 1).then(|| (self.points[0], self.points[0]));
        self.points.windows(2).map(|w| (w[0], w[1])).chain(single)
    }
}

/// La gomme touche-t-elle le trait ?
pub fn hit_test(points: &[StrokePoint], eraser: &EraserPath) -> bool {
    if points.is_empty() || !points_bounds(points).intersects(&eraser.bounds()) {
        return false;
    }
    if points.len() == 1 {
        return eraser.distance(points[0].pos) <= eraser.radius + points[0].width * 0.5;
    }
    points.windows(2).any(|w| {
        let reach = eraser.radius + w[0].width.max(w[1].width) * 0.5;
        eraser.segments().any(|(a, b)| segment_segment_distance(w[0].pos, w[1].pos, a, b) <= reach)
    })
}

/// Gomme de trait entier : indices des traits touchés. Avec `priority`, seuls les objets du
/// rang le plus élevé touchés sont effacés : surligneur (2) > ruban (1) > le reste (0) [O] §6.
pub fn whole_stroke_hits(strokes: &[&Stroke], eraser: &EraserPath, priority: bool) -> Vec<usize> {
    let hits: Vec<usize> = (0..strokes.len()).filter(|&i| hit_test(&strokes[i].points, eraser)).collect();
    if !priority {
        return hits;
    }
    let rank = |i: usize| match strokes[i].brush.layer() {
        Layer::Highlight => 2,
        Layer::Tape => 1,
        Layer::Ink => 0,
    };
    let top = hits.iter().map(|&i| rank(i)).max().unwrap_or(0);
    hits.into_iter().filter(|&i| rank(i) == top).collect()
}

/// Résultat d'une découpe.
#[derive(Clone, Debug, PartialEq)]
pub enum SplitResult {
    /// La gomme ne touche pas le trait.
    Untouched,
    /// Le trait est remplacé par ces morceaux (vide = entièrement gommé).
    Split(Vec<Vec<StrokePoint>>),
}

/// Gomme partielle sur une suite de points.
pub fn split_points(points: &[StrokePoint], eraser: &EraserPath) -> SplitResult {
    if !hit_test(points, eraser) {
        return SplitResult::Untouched;
    }
    // Densifie pour que la frontière soit précise.
    let step = (eraser.radius * 0.25).clamp(0.1, 1.0);
    let mut dense: Vec<StrokePoint> = Vec::with_capacity(points.len() * 2);
    dense.push(points[0]);
    for w in points.windows(2) {
        let d = w[0].pos.distance(w[1].pos);
        let k = ((d / step).ceil() as usize).clamp(1, 4096);
        for j in 1..=k {
            dense.push(w[0].lerp(&w[1], j as f32 / k as f32));
        }
    }
    let inside = |p: &StrokePoint| eraser.distance(p.pos) <= eraser.radius + p.width * 0.5;
    let mut pieces: Vec<Vec<StrokePoint>> = Vec::new();
    let mut cur: Vec<StrokePoint> = Vec::new();
    let mut prev_in = inside(&dense[0]);
    if !prev_in {
        cur.push(dense[0]);
    }
    for i in 1..dense.len() {
        let p = dense[i];
        let now_in = inside(&p);
        if now_in != prev_in {
            // Frontière par dichotomie.
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            for _ in 0..12 {
                let mid = (lo + hi) * 0.5;
                if inside(&dense[i - 1].lerp(&p, mid)) == prev_in {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let b = dense[i - 1].lerp(&p, if prev_in { hi } else { lo });
            if prev_in {
                cur.push(b);
            } else {
                cur.push(b);
                pieces.push(core::mem::take(&mut cur));
            }
        }
        if !now_in {
            cur.push(p);
        }
        prev_in = now_in;
    }
    if !cur.is_empty() {
        pieces.push(cur);
    }
    // Retire les miettes et re-simplifie les morceaux.
    pieces.retain(|pc| {
        let len: f32 = pc.windows(2).map(|w| w[0].pos.distance(w[1].pos)).sum();
        let w = pc.iter().map(|p| p.width).fold(0.0, f32::max);
        len > (w * 0.25).max(0.3)
    });
    let pieces = pieces.into_iter().map(|pc| crate::simplify::simplify(&pc, 0.01, 0.01)).collect();
    SplitResult::Split(pieces)
}

/// Gomme partielle sur un trait : renvoie les traits restants (même pinceau).
pub fn split_stroke(stroke: &Stroke, eraser: &EraserPath) -> Option<Vec<Stroke>> {
    match split_points(&stroke.points, eraser) {
        SplitResult::Untouched => None,
        SplitResult::Split(pieces) => Some(pieces.into_iter().map(|p| Stroke::new(stroke.brush, p)).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::InkConstants;
    use crate::geom::vec2;
    use crate::tool::Brush;

    fn hline(w: f32) -> Stroke {
        let c = InkConstants::default();
        let mut b = Brush::ballpoint(&c);
        b.width = w;
        Stroke::new(b, (0..=50).map(|i| StrokePoint::new(vec2(i as f32 * 2.0, 0.0), w)).collect())
    }

    #[test]
    fn vertical_swipe_cuts_in_two() {
        let s = hline(2.0);
        let e = EraserPath::segment(vec2(50.0, -20.0), vec2(50.0, 20.0), 5.0);
        let pieces = split_stroke(&s, &e).unwrap();
        assert_eq!(pieces.len(), 2);
        let end_left = pieces[0].points.last().unwrap().pos.x;
        let start_right = pieces[1].points.first().unwrap().pos.x;
        // Bord à rayon + demi-largeur = 6 pt du centre de la gomme.
        assert!((end_left - 44.0).abs() < 0.05, "{end_left}");
        assert!((start_right - 56.0).abs() < 0.05, "{start_right}");
        assert!((pieces[0].points[0].pos.x - 0.0).abs() < 1e-4);
        assert!((pieces[1].points.last().unwrap().pos.x - 100.0).abs() < 1e-4);
    }

    #[test]
    fn miss_and_full_erase() {
        let s = hline(2.0);
        assert!(split_stroke(&s, &EraserPath::segment(vec2(0.0, 30.0), vec2(100.0, 30.0), 5.0)).is_none());
        let all = split_stroke(&s, &EraserPath::segment(vec2(-10.0, 0.0), vec2(110.0, 0.0), 5.0)).unwrap();
        assert!(all.is_empty());
    }

    #[test]
    fn end_trim() {
        let s = hline(2.0);
        let pieces = split_stroke(&s, &EraserPath::segment(vec2(100.0, -5.0), vec2(100.0, 5.0), 3.0)).unwrap();
        assert_eq!(pieces.len(), 1);
        assert!((pieces[0].points.last().unwrap().pos.x - 96.0).abs() < 0.05);
    }

    #[test]
    fn wide_stroke_is_hit_by_edge() {
        let s = hline(10.0);
        // Gomme qui passe à 7 pt du centre : touche le bord (5 + 3 > 7).
        assert!(hit_test(&s.points, &EraserPath::segment(vec2(0.0, 7.0), vec2(100.0, 7.0), 3.0)));
        assert!(!hit_test(&s.points, &EraserPath::segment(vec2(0.0, 9.0), vec2(100.0, 9.0), 3.0)));
    }

    #[test]
    fn highlighter_priority() {
        let c = InkConstants::default();
        let ink = hline(2.0);
        let mut hl = hline(12.0);
        hl.brush = Brush::highlighter(&c);
        let e = EraserPath::segment(vec2(50.0, -20.0), vec2(50.0, 20.0), 5.0);
        assert_eq!(whole_stroke_hits(&[&ink, &hl], &e, true), vec![1]);
        assert_eq!(whole_stroke_hits(&[&ink, &hl], &e, false), vec![0, 1]);
    }
}
