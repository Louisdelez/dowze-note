use serde::{Deserialize, Serialize};

/// Point d'encre : position (en points typographiques, 1/72 de pouce, origine
/// en haut à gauche de la page), pression normalisée 0..1 et instant relatif
/// au début du trait (ms).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    #[serde(default = "half", rename = "p")]
    pub pressure: f32,
    #[serde(default, rename = "t")]
    pub t: u32,
}

fn half() -> f32 {
    0.5
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y, pressure: 0.5, t: 0 }
    }
    pub const fn with_pressure(x: f32, y: f32, pressure: f32) -> Self {
        Self { x, y, pressure, t: 0 }
    }
    pub fn dist(&self, o: &Point) -> f32 {
        ((self.x - o.x).powi(2) + (self.y - o.y).powi(2)).sqrt()
    }
    pub fn lerp(&self, o: &Point, k: f32) -> Point {
        Point {
            x: self.x + (o.x - self.x) * k,
            y: self.y + (o.y - self.y) * k,
            pressure: self.pressure + (o.pressure - self.pressure) * k,
            t: self.t + ((o.t as f32 - self.t as f32) * k) as u32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn from_points<'a>(pts: impl IntoIterator<Item = &'a Point>) -> Option<Rect> {
        let mut it = pts.into_iter();
        let f = it.next()?;
        let (mut x0, mut y0, mut x1, mut y1) = (f.x, f.y, f.x, f.y);
        for p in it {
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.right() && y >= self.y && y <= self.bottom()
    }
    pub fn intersects(&self, o: &Rect) -> bool {
        self.x <= o.right() && o.x <= self.right() && self.y <= o.bottom() && o.y <= self.bottom()
    }
    pub fn union(&self, o: &Rect) -> Rect {
        let x = self.x.min(o.x);
        let y = self.y.min(o.y);
        Rect::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    pub fn inflate(&self, d: f32) -> Rect {
        Rect::new(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d)
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// Distance d'un point au segment [a, b].
pub fn dist_to_segment(px: f32, py: f32, a: &Point, b: &Point) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    if len2 <= f32::EPSILON {
        return ((px - a.x).powi(2) + (py - a.y).powi(2)).sqrt();
    }
    let t = (((px - a.x) * dx + (py - a.y) * dy) / len2).clamp(0.0, 1.0);
    let (cx, cy) = (a.x + t * dx, a.y + t * dy);
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

/// Test pair-impair du point dans un polygone fermé.
pub fn point_in_polygon(x: f32, y: f32, poly: &[Point]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (pi, pj) = (&poly[i], &poly[j]);
        if (pi.y > y) != (pj.y > y) && x < (pj.x - pi.x) * (y - pi.y) / (pj.y - pi.y) + pi.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Longueur totale d'une polyligne.
pub fn polyline_length(pts: &[Point]) -> f32 {
    pts.windows(2).map(|w| w[0].dist(&w[1])).sum()
}

/// Simplification Ramer–Douglas–Peucker (conserve la pression/temps des points gardés).
pub fn simplify(pts: &[Point], epsilon: f32) -> Vec<Point> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut keep = vec![false; pts.len()];
    keep[0] = true;
    *keep.last_mut().unwrap() = true;
    let mut stack = vec![(0usize, pts.len() - 1)];
    while let Some((s, e)) = stack.pop() {
        let mut idx = 0;
        let mut dmax = 0.0;
        for i in s + 1..e {
            let d = dist_to_segment(pts[i].x, pts[i].y, &pts[s], &pts[e]);
            if d > dmax {
                dmax = d;
                idx = i;
            }
        }
        if dmax > epsilon {
            keep[idx] = true;
            stack.push((s, idx));
            stack.push((idx, e));
        }
    }
    pts.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| *p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn polygon() {
        let sq = [Point::new(0., 0.), Point::new(10., 0.), Point::new(10., 10.), Point::new(0., 10.)];
        assert!(point_in_polygon(5., 5., &sq));
        assert!(!point_in_polygon(15., 5., &sq));
    }
    #[test]
    fn rdp() {
        let line: Vec<Point> = (0..100).map(|i| Point::new(i as f32, 0.0)).collect();
        assert_eq!(simplify(&line, 0.5).len(), 2);
    }
}
