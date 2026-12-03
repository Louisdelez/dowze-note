//! Ligne centrale ↔ éléments de chemin.
//!
//! * [`hermite_elements`] (défaut, **construction de référence**, pipeline-traits §3.2) : une
//!   cubique de Hermite pondérée par le temps par échantillon retenu, contrôles à 0,333 de la
//!   tangente ; le nombre d'éléments = nombre d'échantillons − 1.
//! * [`fit_points`] (option « compacte ») : ajustement de Schneider, ~10× moins d'éléments.
//! * [`flatten`] : aplatissement en points attribués (sous-chemins séparés aux moveto).
//!
//! Les attributs stockés sont des **multiplicateurs** de la largeur de l'encre.
//!
//! Algorithme de Schneider (« An Algorithm for Automatically Fitting Digitized Curves »,
//! Graphics Gems, 1990) : paramétrage par la corde, moindres carrés pour les deux points de
//! contrôle, reparamétrage de Newton, découpe au point d'erreur maximale. On ajoute un critère
//! sur les attributs : la largeur doit rester interpolable linéairement le long de l'élément.

use crate::constants::InkConstants;
use crate::encoding::{auto_precision, decode, encode, Attrs, DecodeError, ElementKind, PathElement};
use crate::outline::hermite_controls;
use crate::geom::{vec2, Vec2};
use crate::simplify::simplify;
use crate::stroke::{Stroke, StrokePoint};
use crate::tool::Brush;

fn attrs_of(p: &StrokePoint, base_width: f32) -> Attrs {
    Attrs { width: p.width / base_width.max(1e-6), force: p.force, altitude: p.altitude, azimuth: p.azimuth }
}

/// Construction de référence : moveto + une cubique de Hermite par point suivant.
pub fn hermite_elements(points: &[StrokePoint], origin: Vec2, base_width: f32, c: &InkConstants) -> Vec<PathElement> {
    let mut out = Vec::with_capacity(points.len());
    let Some(first) = points.first() else { return out };
    out.push(PathElement::move_to(first.pos - origin, Some(attrs_of(first, base_width))));
    let timed = points.windows(2).all(|w| w[1].t > w[0].t);
    for i in 0..points.len().saturating_sub(1) {
        let (c1, c2) = if timed {
            hermite_controls(points, i, c.hermite_control)
        } else {
            (points[i].pos.lerp(points[i + 1].pos, 1.0 / 3.0), points[i].pos.lerp(points[i + 1].pos, 2.0 / 3.0))
        };
        let p = &points[i + 1];
        out.push(PathElement::cubic_to(c1 - origin, c2 - origin, p.pos - origin, Some(attrs_of(p, base_width))));
    }
    out
}

/// Ajuste des points (coordonnées absolues) en éléments relatifs à `origin` (mode compact).
pub fn fit_points(points: &[StrokePoint], origin: Vec2, base_width: f32, c: &InkConstants) -> Vec<PathElement> {
    let mut out = Vec::new();
    if points.is_empty() {
        return out;
    }
    let pts = simplify(points, c.simplify_tolerance, c.fit_width_tolerance * 0.5);
    let rel = |p: Vec2| p - origin;
    out.push(PathElement::move_to(rel(pts[0].pos), Some(attrs_of(&pts[0], base_width))));
    if pts.len() == 1 {
        return out;
    }
    let n = pts.len();
    let t_hat1 = (pts[1].pos - pts[0].pos).normalize_or(vec2(1.0, 0.0));
    let t_hat2 = (pts[n - 2].pos - pts[n - 1].pos).normalize_or(vec2(-1.0, 0.0));
    fit_cubic(&pts, 0, n - 1, t_hat1, t_hat2, c, origin, base_width, &mut out, 0);
    out
}

#[allow(clippy::too_many_arguments)]
fn fit_cubic(
    d: &[StrokePoint],
    first: usize,
    last: usize,
    t_hat1: Vec2,
    t_hat2: Vec2,
    c: &InkConstants,
    origin: Vec2,
    base_width: f32,
    out: &mut Vec<PathElement>,
    depth: u32,
) {
    let err = c.fit_tolerance;
    let p0 = d[first].pos;
    let p3 = d[last].pos;
    let emit = |out: &mut Vec<PathElement>, b: [Vec2; 4]| {
        let a = Some(attrs_of(&d[last], base_width));
        // Élément droit si les contrôles sont sur la corde.
        let chord = b[3] - b[0];
        let len = chord.length();
        let straight = len > 1e-6 && {
            let n = chord.perp() * (1.0 / len);
            (b[1] - b[0]).dot(n).abs() < err * 0.5 && (b[2] - b[0]).dot(n).abs() < err * 0.5
        };
        if straight {
            out.push(PathElement::line_to(b[3] - origin, a));
        } else {
            out.push(PathElement::cubic_to(b[1] - origin, b[2] - origin, b[3] - origin, a));
        }
    };
    let n_pts = last - first + 1;
    if n_pts == 2 {
        let dist = p0.distance(p3) / 3.0;
        emit(out, [p0, p0 + t_hat1 * dist, p3 + t_hat2 * dist, p3]);
        return;
    }
    let mut u = chord_length_parameterize(d, first, last);
    let mut bez = generate_bezier(d, first, last, &u, t_hat1, t_hat2);
    let (mut max_err, mut split) = max_error(d, first, last, &bez, &u, c);
    if max_err < 1.0 {
        emit(out, bez);
        return;
    }
    if max_err < 4.0 {
        for _ in 0..4 {
            u = reparameterize(d, first, last, &u, &bez);
            bez = generate_bezier(d, first, last, &u, t_hat1, t_hat2);
            let (e, s) = max_error(d, first, last, &bez, &u, c);
            max_err = e;
            split = s;
            if max_err < 1.0 {
                emit(out, bez);
                return;
            }
        }
    }
    if depth > 40 {
        emit(out, bez);
        return;
    }
    let split = split.clamp(first + 1, last - 1);
    let t_center = (d[split - 1].pos - d[split + 1].pos).normalize_or((d[first].pos - d[last].pos).normalize_or(vec2(1.0, 0.0)));
    fit_cubic(d, first, split, t_hat1, t_center, c, origin, base_width, out, depth + 1);
    fit_cubic(d, split, last, -t_center, t_hat2, c, origin, base_width, out, depth + 1);
}

fn chord_length_parameterize(d: &[StrokePoint], first: usize, last: usize) -> Vec<f32> {
    let mut u = Vec::with_capacity(last - first + 1);
    u.push(0.0);
    for i in first + 1..=last {
        let prev = *u.last().unwrap();
        u.push(prev + d[i].pos.distance(d[i - 1].pos));
    }
    let total = *u.last().unwrap();
    if total > 0.0 {
        for x in &mut u {
            *x /= total;
        }
    }
    u
}

fn bezier(b: &[Vec2; 4], t: f32) -> Vec2 {
    let mt = 1.0 - t;
    b[0] * (mt * mt * mt) + b[1] * (3.0 * mt * mt * t) + b[2] * (3.0 * mt * t * t) + b[3] * (t * t * t)
}

fn generate_bezier(d: &[StrokePoint], first: usize, last: usize, u: &[f32], t1: Vec2, t2: Vec2) -> [Vec2; 4] {
    let p0 = d[first].pos;
    let p3 = d[last].pos;
    let (mut c00, mut c01, mut c11, mut x0, mut x1) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for (k, &t) in u.iter().enumerate() {
        let mt = 1.0 - t;
        let b0 = mt * mt * mt;
        let b1 = 3.0 * mt * mt * t;
        let b2 = 3.0 * mt * t * t;
        let b3 = t * t * t;
        let a1 = t1 * b1;
        let a2 = t2 * b2;
        c00 += a1.dot(a1);
        c01 += a1.dot(a2);
        c11 += a2.dot(a2);
        let tmp = d[first + k].pos - (p0 * (b0 + b1) + p3 * (b2 + b3));
        x0 += a1.dot(tmp);
        x1 += a2.dot(tmp);
    }
    let det = c00 * c11 - c01 * c01;
    let seg = p0.distance(p3);
    let eps = 1e-6 * seg;
    let (mut a_l, mut a_r) = if det.abs() > 1e-12 { ((x0 * c11 - x1 * c01) / det, (c00 * x1 - c01 * x0) / det) } else { (0.0, 0.0) };
    if a_l < eps || a_r < eps || a_l > seg * 2.0 || a_r > seg * 2.0 {
        a_l = seg / 3.0;
        a_r = seg / 3.0;
    }
    [p0, p0 + t1 * a_l, p3 + t2 * a_r, p3]
}

/// Erreur maximale normalisée (1 = à la tolérance) et indice où découper.
fn max_error(d: &[StrokePoint], first: usize, last: usize, b: &[Vec2; 4], u: &[f32], c: &InkConstants) -> (f32, usize) {
    let mut max = 0.0;
    let mut split = (first + last) / 2;
    let w0 = d[first].width;
    let w1 = d[last].width;
    for i in first + 1..last {
        let t = u[i - first];
        let pos_err = bezier(b, t).distance(d[i].pos) / c.fit_tolerance;
        let w = d[i].width;
        let w_tol = (c.fit_width_tolerance * w).max(0.01);
        let w_err = (w - (w0 + (w1 - w0) * t)).abs() / w_tol;
        let o_err = (d[i].opacity - (d[first].opacity + (d[last].opacity - d[first].opacity) * t)).abs() / 0.04;
        let e = pos_err.max(w_err).max(o_err);
        if e > max {
            max = e;
            split = i;
        }
    }
    (max, split)
}

fn reparameterize(d: &[StrokePoint], first: usize, last: usize, u: &[f32], b: &[Vec2; 4]) -> Vec<f32> {
    let d1 = [(b[1] - b[0]) * 3.0, (b[2] - b[1]) * 3.0, (b[3] - b[2]) * 3.0];
    let d2 = [(d1[1] - d1[0]) * 2.0, (d1[2] - d1[1]) * 2.0];
    (first..=last)
        .zip(u.iter())
        .map(|(i, &t)| {
            let mt = 1.0 - t;
            let q = bezier(b, t);
            let q1 = d1[0] * (mt * mt) + d1[1] * (2.0 * mt * t) + d1[2] * (t * t);
            let q2 = d2[0] * mt + d2[1] * t;
            let diff = q - d[i].pos;
            let num = diff.dot(q1);
            let den = q1.dot(q1) + diff.dot(q2);
            if den.abs() < 1e-12 {
                t
            } else {
                (t - num / den).clamp(0.0, 1.0)
            }
        })
        .collect()
}

/// Aplatit des éléments (relatifs à `origin`) en points attribués, pas maximal `spacing`,
/// un vecteur par sous-chemin. Largeur = `base_width` × multiplicateur ; les éléments non
/// attribués reprennent les attributs précédents (ou les défauts).
pub fn flatten(elements: &[PathElement], origin: Vec2, base_width: f32, spacing: f32) -> Vec<Vec<StrokePoint>> {
    let mut subpaths: Vec<Vec<StrokePoint>> = Vec::new();
    let mut cur = Vec2::ZERO;
    let mut cur_a = Attrs::default();
    let mk = |p: Vec2, a: &Attrs| StrokePoint {
        pos: p + origin,
        width: a.width * base_width,
        force: a.force,
        altitude: a.altitude,
        azimuth: a.azimuth,
        opacity: 1.0,
        t: 0.0,
    };
    for e in elements {
        let a = e.attrs.unwrap_or(cur_a);
        if e.kind == ElementKind::MoveTo {
            cur = e.pts[0];
            cur_a = a;
            subpaths.push(vec![mk(cur, &cur_a)]);
            continue;
        }
        if subpaths.is_empty() {
            subpaths.push(vec![mk(cur, &cur_a)]);
        }
        let out = subpaths.last_mut().unwrap();
        let ctrl: [Vec2; 4] = match e.kind {
            ElementKind::Line => [cur, cur.lerp(e.pts[0], 1.0 / 3.0), cur.lerp(e.pts[0], 2.0 / 3.0), e.pts[0]],
            ElementKind::Quadratic => [cur, cur + (e.pts[0] - cur) * (2.0 / 3.0), e.pts[1] + (e.pts[0] - e.pts[1]) * (2.0 / 3.0), e.pts[1]],
            _ => [cur, e.pts[0], e.pts[1], e.pts[2]],
        };
        let len = ctrl[0].distance(ctrl[1]) + ctrl[1].distance(ctrl[2]) + ctrl[2].distance(ctrl[3]);
        let steps = if e.kind == ElementKind::Line { 1 } else { ((len / spacing).ceil() as usize).clamp(1, 256) };
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            let p = bezier(&ctrl, t);
            let attr = Attrs {
                width: cur_a.width + (a.width - cur_a.width) * t,
                force: cur_a.force + (a.force - cur_a.force) * t,
                altitude: cur_a.altitude + (a.altitude - cur_a.altitude) * t,
                azimuth: if k == steps { a.azimuth } else { cur_a.azimuth },
            };
            out.push(mk(p, &attr));
        }
        cur = e.end();
        cur_a = a;
    }
    subpaths
}

/// Mode d'écriture de la ligne centrale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FitMode {
    /// Une cubique de Hermite par échantillon (référence).
    #[default]
    Hermite,
    /// Ajustement de Schneider à tolérance (≈ 10× plus compact).
    Compact,
}

/// Trait encodé : ce qui est stocké dans `CreateInk` (`Origin` + `Width` + `EncodedCenterPath`).
#[derive(Clone, Debug, PartialEq)]
pub struct EncodedStroke {
    pub brush: Brush,
    pub origin: Vec2,
    /// Chemin encodé, en-tête compris.
    pub path: Vec<u8>,
}

impl EncodedStroke {
    /// Encode un trait (construction de référence, précision automatique).
    pub fn encode(stroke: &Stroke, c: &InkConstants) -> Self {
        Self::encode_with(stroke, c, FitMode::Hermite)
    }

    pub fn encode_with(stroke: &Stroke, c: &InkConstants, mode: FitMode) -> Self {
        // Origine = premier point (comme la référence), arrondie au 1/64 pt.
        let origin = stroke.points.first().map(|p| p.pos).unwrap_or_default();
        let origin = vec2((origin.x * 64.0).round() / 64.0, (origin.y * 64.0).round() / 64.0);
        let w = stroke.brush.width;
        let els = match mode {
            FitMode::Hermite => hermite_elements(&stroke.points, origin, w, c),
            FitMode::Compact => fit_points(&stroke.points, origin, w, c),
        };
        Self { brush: stroke.brush, origin, path: encode(&els, auto_precision(&els)) }
    }

    pub fn elements(&self) -> Result<Vec<PathElement>, DecodeError> {
        decode(&self.path)
    }

    /// Décode tous les sous-chemins.
    pub fn decode_all(&self, c: &InkConstants) -> Result<Vec<Stroke>, DecodeError> {
        let els = self.elements()?;
        let subs = flatten(&els, self.origin, self.brush.width, c.outline_spacing * 2.0);
        Ok(subs
            .into_iter()
            .map(|mut pts| {
                // Opacité du crayon : recalculée depuis la force (non stockée par élément).
                if self.brush.kind() == crate::tool::PenKind::Pencil {
                    for p in &mut pts {
                        p.opacity = crate::stroke::width_model(&self.brush, c, Some(p.force.min(1.0)), 0.0, p.altitude, 1e9).1;
                    }
                }
                Stroke { brush: self.brush, points: pts }
            })
            .collect())
    }

    /// Décode le premier sous-chemin (les traits de Dowze Note n'en ont qu'un).
    pub fn decode(&self, c: &InkConstants) -> Result<Stroke, DecodeError> {
        Ok(self.decode_all(c)?.into_iter().next().unwrap_or(Stroke { brush: self.brush, points: vec![] }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::point_at_arclen;
    use crate::sample::InputSample;
    use crate::stroke::build_stroke;

    fn wavy(c: &InkConstants) -> Stroke {
        let samples: Vec<_> = (0..200)
            .map(|i| {
                let t = i as f32 * 0.05;
                InputSample::pen(20.0 + t * 15.0, 40.0 + (t * 2.0).sin() * 10.0, i as f64 * 4.0, 0.3 + 0.4 * (t * 0.7).sin().abs())
            })
            .collect();
        build_stroke(Brush::fountain(c), c, &samples).unwrap()
    }

    #[test]
    fn fit_roundtrip_within_tolerance() {
        let c = InkConstants::default();
        let s = wavy(&c);
        let enc = EncodedStroke::encode_with(&s, &c, FitMode::Compact);
        let els = enc.elements().unwrap();
        // Compact : beaucoup moins d'éléments que de points.
        assert!(els.len() * 4 < s.points.len(), "{} éléments pour {} points", els.len(), s.points.len());
        assert_eq!(enc.path[0], 0, "bits16 attendu");
        let back = enc.decode(&c).unwrap();
        // Chaque point d'origine est proche de la courbe décodée.
        for p in &s.points {
            let d = back
                .points
                .windows(2)
                .map(|w| crate::geom::point_segment_distance(p.pos, w[0].pos, w[1].pos).0)
                .fold(f32::MAX, f32::min);
            assert!(d < c.fit_tolerance * 2.0 + 0.08, "écart {d}");
        }
        // Largeur conservée le long du trait.
        let len_a = s.length();
        let len_b = back.length();
        assert!((len_a - len_b).abs() / len_a < 0.01);
        for k in 1..10 {
            let a = point_at_arclen(&s.points, len_a * k as f32 / 10.0);
            let b = point_at_arclen(&back.points, len_b * k as f32 / 10.0);
            assert!((a.width - b.width).abs() < a.width * 0.08 + 0.02, "{} vs {}", a.width, b.width);
        }
    }

    #[test]
    fn hermite_reference_roundtrip() {
        let c = InkConstants::default();
        let s = wavy(&c);
        let enc = EncodedStroke::encode(&s, &c);
        let els = enc.elements().unwrap();
        // Une cubique par échantillon retenu, moveto (0,0) en tête.
        assert_eq!(els.len(), s.points.len());
        assert_eq!(els[0].kind, ElementKind::MoveTo);
        assert_eq!(els[0].pts[0], Vec2::ZERO);
        // Taille = 3 + 11 (moveto) + 19 par cubique (bits16).
        assert_eq!(enc.path.len(), 3 + 11 + 19 * (els.len() - 1));
        // Multiplicateur de largeur stocké (≈ 1 en moyenne).
        let m: f32 = els.iter().map(|e| e.attrs.unwrap().width).sum::<f32>() / els.len() as f32;
        assert!(m > 0.3 && m < 2.0, "{m}");
        let back = enc.decode(&c).unwrap();
        for p in s.points.iter().step_by(7) {
            let d = back.points.windows(2).map(|w| crate::geom::point_segment_distance(p.pos, w[0].pos, w[1].pos).0).fold(f32::MAX, f32::min);
            assert!(d < 0.05, "écart {d}");
        }
    }

    #[test]
    fn subpaths_and_far_points() {
        let c = InkConstants::default();
        let b = Brush::ballpoint(&c);
        let els = vec![
            PathElement::move_to(Vec2::ZERO, None),
            PathElement::line_to(vec2(300.5, 0.0), None),
            PathElement::move_to(vec2(0.0, 40.0), None),
            PathElement::line_to(vec2(10.0, 40.0), None),
        ];
        assert_eq!(auto_precision(&els), crate::encoding::Precision::Bits32);
        let enc = EncodedStroke { brush: b, origin: vec2(5.0, 5.0), path: encode(&els, auto_precision(&els)) };
        let all = enc.decode_all(&c).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].points.last().unwrap().pos, vec2(15.0, 45.0));
        assert_eq!(all[0].points[0].width, b.width);
        assert_eq!(all[0].points[0].force, 1.0);
    }

    #[test]
    fn straight_stroke_becomes_lines() {
        let c = InkConstants::default();
        let samples: Vec<_> = (0..50).map(|i| InputSample::new(i as f32 * 2.0, 10.0, i as f64 * 8.0)).collect();
        let s = build_stroke(Brush::ballpoint(&c), &c, &samples).unwrap();
        let els = fit_points(&s.points, s.points[0].pos, s.brush.width, &c);
        assert!(els.len() <= 3, "{els:?}");
        assert!(els[1..].iter().all(|e| e.kind == ElementKind::Line));
    }
}
