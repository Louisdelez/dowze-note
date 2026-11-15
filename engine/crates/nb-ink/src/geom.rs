//! Petite géométrie 2D (points en points typographiques, pt).

use core::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

impl Vec2 {
    pub const ZERO: Vec2 = vec2(0.0, 0.0);
    #[inline]
    pub fn dot(self, o: Vec2) -> f32 {
        self.x * o.x + self.y * o.y
    }
    #[inline]
    pub fn cross(self, o: Vec2) -> f32 {
        self.x * o.y - self.y * o.x
    }
    #[inline]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    #[inline]
    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }
    #[inline]
    pub fn normalize_or(self, fallback: Vec2) -> Vec2 {
        let l = self.length();
        if l > 1e-9 {
            self * (1.0 / l)
        } else {
            fallback
        }
    }
    /// Perpendiculaire à gauche (repère écran, y vers le bas : rotation de -90°).
    #[inline]
    pub fn perp(self) -> Vec2 {
        vec2(self.y, -self.x)
    }
    #[inline]
    pub fn lerp(self, o: Vec2, t: f32) -> Vec2 {
        self + (o - self) * t
    }
    #[inline]
    pub fn distance(self, o: Vec2) -> f32 {
        (self - o).length()
    }
    #[inline]
    pub fn rotate(self, angle: f32) -> Vec2 {
        let (s, c) = angle.sin_cos();
        vec2(self.x * c - self.y * s, self.x * s + self.y * c)
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    #[inline]
    fn add(self, o: Vec2) -> Vec2 {
        vec2(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Vec2 {
    type Output = Vec2;
    #[inline]
    fn sub(self, o: Vec2) -> Vec2 {
        vec2(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for Vec2 {
    type Output = Vec2;
    #[inline]
    fn mul(self, s: f32) -> Vec2 {
        vec2(self.x * s, self.y * s)
    }
}
impl Neg for Vec2 {
    type Output = Vec2;
    #[inline]
    fn neg(self) -> Vec2 {
        vec2(-self.x, -self.y)
    }
}

/// Rectangle aligné sur les axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    pub const EMPTY: Rect = Rect { min: vec2(f32::MAX, f32::MAX), max: vec2(f32::MIN, f32::MIN) };
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect { min: vec2(x0.min(x1), y0.min(y1)), max: vec2(x0.max(x1), y0.max(y1)) }
    }
    pub fn from_point(p: Vec2) -> Rect {
        Rect { min: p, max: p }
    }
    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y
    }
    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }
    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }
    pub fn include(&mut self, p: Vec2) {
        self.min.x = self.min.x.min(p.x);
        self.min.y = self.min.y.min(p.y);
        self.max.x = self.max.x.max(p.x);
        self.max.y = self.max.y.max(p.y);
    }
    pub fn include_circle(&mut self, p: Vec2, r: f32) {
        self.include(vec2(p.x - r, p.y - r));
        self.include(vec2(p.x + r, p.y + r));
    }
    pub fn union(&self, o: &Rect) -> Rect {
        Rect {
            min: vec2(self.min.x.min(o.min.x), self.min.y.min(o.min.y)),
            max: vec2(self.max.x.max(o.max.x), self.max.y.max(o.max.y)),
        }
    }
    pub fn intersects(&self, o: &Rect) -> bool {
        !(self.is_empty() || o.is_empty())
            && self.min.x <= o.max.x
            && o.min.x <= self.max.x
            && self.min.y <= o.max.y
            && o.min.y <= self.max.y
    }
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }
    pub fn inflate(&self, d: f32) -> Rect {
        Rect { min: vec2(self.min.x - d, self.min.y - d), max: vec2(self.max.x + d, self.max.y + d) }
    }
}

/// Distance d'un point à un segment, et paramètre du projeté.
#[inline]
pub fn point_segment_distance(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) {
    let ab = b - a;
    let l2 = ab.length_sq();
    let t = if l2 > 1e-12 { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ((a + ab * t).distance(p), t)
}

/// Distance minimale entre deux segments.
pub fn segment_segment_distance(a0: Vec2, a1: Vec2, b0: Vec2, b1: Vec2) -> f32 {
    // Intersection propre ?
    let d1 = a1 - a0;
    let d2 = b1 - b0;
    let denom = d1.cross(d2);
    if denom.abs() > 1e-12 {
        let t = (b0 - a0).cross(d2) / denom;
        let u = (b0 - a0).cross(d1) / denom;
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            return 0.0;
        }
    }
    point_segment_distance(a0, b0, b1)
        .0
        .min(point_segment_distance(a1, b0, b1).0)
        .min(point_segment_distance(b0, a0, a1).0)
        .min(point_segment_distance(b1, a0, a1).0)
}

#[inline]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Transformation affine 2D : (x, y) ↦ (a·x + c·y + e, b·x + d·y + f).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

impl Default for Affine {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Affine {
    pub const IDENTITY: Affine = Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };
    pub fn translate(t: Vec2) -> Self {
        Affine { e: t.x, f: t.y, ..Self::IDENTITY }
    }
    pub fn scale(sx: f32, sy: f32) -> Self {
        Affine { a: sx, d: sy, ..Self::IDENTITY }
    }
    pub fn rotate(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        Affine { a: c, b: s, c: -s, d: c, e: 0.0, f: 0.0 }
    }
    /// `self` puis `next`.
    pub fn then(&self, next: &Affine) -> Affine {
        Affine {
            a: next.a * self.a + next.c * self.b,
            b: next.b * self.a + next.d * self.b,
            c: next.a * self.c + next.c * self.d,
            d: next.b * self.c + next.d * self.d,
            e: next.a * self.e + next.c * self.f + next.e,
            f: next.b * self.e + next.d * self.f + next.f,
        }
    }
    /// `m` appliquée autour du point `pivot`.
    pub fn around(pivot: Vec2, m: &Affine) -> Affine {
        Affine::translate(-pivot).then(m).then(&Affine::translate(pivot))
    }
    /// Placement du modèle : P = origine + R(rotation)·(x·sx, y·sy) (`format-ntb.md` §5.3).
    pub fn from_placement(origin: Vec2, rotation: f32, sx: f32, sy: f32) -> Affine {
        Affine::scale(sx, sy).then(&Affine::rotate(rotation)).then(&Affine::translate(origin))
    }
    #[inline]
    pub fn apply(&self, p: Vec2) -> Vec2 {
        vec2(self.a * p.x + self.c * p.y + self.e, self.b * p.x + self.d * p.y + self.f)
    }
    #[inline]
    pub fn apply_vector(&self, v: Vec2) -> Vec2 {
        vec2(self.a * v.x + self.c * v.y, self.b * v.x + self.d * v.y)
    }
    pub fn determinant(&self) -> f32 {
        self.a * self.d - self.b * self.c
    }
    pub fn inverse(&self) -> Option<Affine> {
        let det = self.determinant();
        if det.abs() < 1e-12 {
            return None;
        }
        let i = 1.0 / det;
        let a = self.d * i;
        let b = -self.b * i;
        let c = -self.c * i;
        let d = self.a * i;
        Some(Affine { a, b, c, d, e: -(a * self.e + c * self.f), f: -(b * self.e + d * self.f) })
    }
    /// Décomposition en (translation, rotation, échelle x, échelle y) si la transformation n'a
    /// pas de cisaillement (rotation puis échelle non uniforme impossible à représenter sinon).
    pub fn decompose(&self) -> Option<(Vec2, f32, f32, f32)> {
        let sx = (self.a * self.a + self.b * self.b).sqrt();
        let rot = self.b.atan2(self.a);
        let det = self.determinant();
        let sy = det / sx.max(1e-12);
        // Cisaillement : la 2e colonne doit être la 1re tournée de 90° × sy/sx.
        let expect_c = -rot.sin() * sy;
        let expect_d = rot.cos() * sy;
        if (expect_c - self.c).abs() > 1e-3 * (1.0 + sy.abs()) || (expect_d - self.d).abs() > 1e-3 * (1.0 + sy.abs()) {
            return None;
        }
        Some((vec2(self.e, self.f), rot, sx, sy))
    }
    /// Boîte englobante transformée d'un rectangle.
    pub fn transform_rect(&self, r: &Rect) -> Rect {
        let mut out = Rect::EMPTY;
        for p in [r.min, vec2(r.max.x, r.min.y), r.max, vec2(r.min.x, r.max.y)] {
            out.include(self.apply(p));
        }
        out
    }
}

/// Le point est-il dans le polygone (pair-impair) ?
pub fn point_in_polygon(p: Vec2, poly: &[Vec2]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Aire signée d'un polygone (positive dans le sens trigonométrique du repère y vers le bas).
pub fn polygon_area(poly: &[Vec2]) -> f32 {
    let n = poly.len();
    let mut a = 0.0;
    for i in 0..n {
        let p = poly[i];
        let q = poly[(i + 1) % n];
        a += p.x * q.y - q.x * p.y;
    }
    a * 0.5
}

/// Distance d'un point à une polyligne (ouverte ou fermée).
pub fn distance_to_polyline(p: Vec2, pts: &[Vec2], closed: bool) -> f32 {
    match pts.len() {
        0 => f32::MAX,
        1 => p.distance(pts[0]),
        n => {
            let mut d = f32::MAX;
            for i in 0..n - 1 {
                d = d.min(point_segment_distance(p, pts[i], pts[i + 1]).0);
            }
            if closed {
                d = d.min(point_segment_distance(p, pts[n - 1], pts[0]).0);
            }
            d
        }
    }
}

/// Les segments [a0,a1] et [b0,b1] se coupent-ils ?
pub fn segments_intersect(a0: Vec2, a1: Vec2, b0: Vec2, b1: Vec2) -> bool {
    segment_segment_distance(a0, a1, b0, b1) <= 1e-6
}

#[cfg(test)]
mod affine_tests {
    use super::*;
    #[test]
    fn placement_roundtrip() {
        let m = Affine::from_placement(vec2(10.0, 20.0), 0.7, 2.0, 0.5);
        let (t, r, sx, sy) = m.decompose().unwrap();
        assert!((t - vec2(10.0, 20.0)).length() < 1e-4 && (r - 0.7).abs() < 1e-5 && (sx - 2.0).abs() < 1e-5 && (sy - 0.5).abs() < 1e-5);
        let p = vec2(3.0, -4.0);
        let back = m.inverse().unwrap().apply(m.apply(p));
        assert!(back.distance(p) < 1e-4);
        // Rotation puis échelle non uniforme = cisaillement : non décomposable.
        let shear = Affine::rotate(0.5).then(&Affine::scale(2.0, 1.0));
        assert!(shear.decompose().is_none());
    }
}
