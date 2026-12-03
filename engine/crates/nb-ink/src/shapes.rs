//! Formes : reconnaissance « tracer puis maintenir », géométrie, poignées, aimantation.
//!
//! La géométrie est celle du modèle (`nb_model::values::ShapeGeometry`) : `Line` (début,
//! contrôles facultatifs, fin, pointe de flèche), `Polygon` (sommets), `Ellipse` (taille).
//! Convention de Dowze Note (à confirmer à l'observation) : coordonnées relatives à l'origine du
//! placement ; une ellipse occupe la boîte `[0, taille]`.

use crate::geom::{distance_to_polyline, point_segment_distance, polygon_area, vec2, Affine, Rect, Vec2};
use crate::simplify::simplify;
use crate::stroke::StrokePoint;
use core::f32::consts::{PI, TAU};
use nb_model::values::{Point, ShapeGeometry, Size};

pub fn pt(p: Vec2) -> Point {
    Point::new(p.x, p.y)
}
pub fn v(p: Point) -> Vec2 {
    vec2(p.x, p.y)
}

/// Type de forme reconnu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    Line,
    Arrow,
    Triangle,
    Rectangle,
    Square,
    Diamond,
    /// Polygone régulier de 5 à 8 côtés.
    Polygon(u8),
    Star,
    Ellipse,
    Circle,
}

/// Forme reconnue, prête pour `CreateShape`.
#[derive(Clone, Debug, PartialEq)]
pub struct Recognized {
    pub kind: ShapeKind,
    pub origin: Vec2,
    pub rotation: f32,
    pub geometry: ShapeGeometry,
}

/// Réglages de la reconnaissance.
#[derive(Clone, Copy, Debug)]
pub struct RecognizeOptions {
    /// Écart maximal à la corde pour une ligne (fraction de la longueur).
    pub line_tolerance: f32,
    /// Pas d'aimantation angulaire des lignes (rad) et tolérance.
    pub angle_step: f32,
    pub angle_tolerance: f32,
}

impl Default for RecognizeOptions {
    fn default() -> Self {
        Self { line_tolerance: 0.06, angle_step: 15f32.to_radians(), angle_tolerance: 5f32.to_radians() }
    }
}

/// Aimante un angle sur un multiple de `step` s'il en est à moins de `tol`.
pub fn snap_angle(angle: f32, step: f32, tol: f32) -> f32 {
    let k = (angle / step).round();
    if (angle - k * step).abs() <= tol {
        k * step
    } else {
        angle
    }
}

/// Polygone régulier de `n` côtés.
pub fn regular_polygon(center: Vec2, radius: f32, n: usize, rotation: f32) -> Vec<Vec2> {
    (0..n).map(|i| center + Vec2 { x: 0.0, y: -radius }.rotate(rotation + i as f32 * TAU / n as f32)).collect()
}

/// Étoile à `n` branches.
pub fn star(center: Vec2, r_outer: f32, r_inner: f32, n: usize, rotation: f32) -> Vec<Vec2> {
    (0..2 * n)
        .map(|i| {
            let r = if i % 2 == 0 { r_outer } else { r_inner };
            center + Vec2 { x: 0.0, y: -r }.rotate(rotation + i as f32 * PI / n as f32)
        })
        .collect()
}

fn bounds(pts: &[Vec2]) -> Rect {
    let mut r = Rect::EMPTY;
    for p in pts {
        r.include(*p);
    }
    r
}

fn centroid(pts: &[Vec2]) -> Vec2 {
    pts.iter().fold(Vec2::ZERO, |a, p| a + *p) * (1.0 / pts.len().max(1) as f32)
}

fn path_len(pts: &[Vec2]) -> f32 {
    pts.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Sommets d'une boucle fermée simplifiée (Douglas-Peucker en partant du point le plus éloigné
/// du centre, pour ne pas dépendre de la jointure).
fn loop_corners(pts: &[Vec2], tol: f32) -> Vec<Vec2> {
    let c = centroid(pts);
    let start = pts.iter().enumerate().max_by(|a, b| a.1.distance(c).total_cmp(&b.1.distance(c))).map(|(i, _)| i).unwrap_or(0);
    let mut ring: Vec<StrokePoint> = pts[start..].iter().chain(pts[..start].iter()).map(|p| StrokePoint::new(*p, 1.0)).collect();
    ring.push(ring[0]);
    let s = simplify(&ring, tol, 1e6);
    let mut v: Vec<Vec2> = s.iter().map(|p| p.pos).collect();
    v.pop();
    // Fusionne les sommets trop proches et retire les quasi-alignés.
    let min_d = tol * 1.5;
    let mut out: Vec<Vec2> = Vec::new();
    for p in v {
        if out.last().is_none_or(|l: &Vec2| l.distance(p) > min_d) {
            out.push(p);
        }
    }
    if out.len() > 2 && out[0].distance(*out.last().unwrap()) < min_d {
        out.pop();
    }
    let mut changed = true;
    while changed && out.len() > 3 {
        changed = false;
        for i in 0..out.len() {
            let a = out[(i + out.len() - 1) % out.len()];
            let b = out[i];
            let cc = out[(i + 1) % out.len()];
            let turn = (b - a).normalize_or(Vec2::ZERO).dot((cc - b).normalize_or(Vec2::ZERO));
            if turn > 0.94 {
                out.remove(i);
                changed = true;
                break;
            }
        }
    }
    out
}

fn interior_angles(poly: &[Vec2]) -> Vec<f32> {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let a = poly[(i + n - 1) % n] - poly[i];
            let b = poly[(i + 1) % n] - poly[i];
            a.normalize_or(Vec2::ZERO).dot(b.normalize_or(Vec2::ZERO)).clamp(-1.0, 1.0).acos()
        })
        .collect()
}

/// Écart moyen des points à une polyligne fermée, rapporté à la diagonale.
fn polygon_fit_error(pts: &[Vec2], poly: &[Vec2], diag: f32) -> f32 {
    pts.iter().map(|p| distance_to_polyline(*p, poly, true)).sum::<f32>() / pts.len() as f32 / diag
}

/// Ajustement d'ellipse par moments : centre, demi-axes, angle, erreur relative.
fn fit_ellipse(pts: &[Vec2]) -> (Vec2, f32, f32, f32, f32) {
    let c = centroid(pts);
    let (mut sxx, mut syy, mut sxy) = (0.0f32, 0.0f32, 0.0f32);
    for p in pts {
        let d = *p - c;
        sxx += d.x * d.x;
        syy += d.y * d.y;
        sxy += d.x * d.y;
    }
    let n = pts.len() as f32;
    let (sxx, syy, sxy) = (sxx / n, syy / n, sxy / n);
    let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let u = vec2(angle.cos(), angle.sin());
    let w = u.perp();
    // Demi-axes : étendue le long des axes principaux.
    let (mut ra, mut rb) = (0.0f32, 0.0f32);
    for p in pts {
        let d = *p - c;
        ra = ra.max(d.dot(u).abs());
        rb = rb.max(d.dot(w).abs());
    }
    let err = pts
        .iter()
        .map(|p| {
            let d = *p - c;
            let r = ((d.dot(u) / ra.max(1e-3)).powi(2) + (d.dot(w) / rb.max(1e-3)).powi(2)).sqrt();
            (r - 1.0).abs()
        })
        .sum::<f32>()
        / n;
    (c, ra, rb, angle, err)
}

/// Reconnaît une forme dans un tracé (positions de la ligne centrale, en pt de page).
pub fn recognize(points: &[Vec2], opts: &RecognizeOptions) -> Option<Recognized> {
    if points.len() < 3 {
        return None;
    }
    let b = bounds(points);
    let diag = (b.width().powi(2) + b.height().powi(2)).sqrt();
    if diag < 6.0 {
        return None;
    }
    let len = path_len(points);
    let first = points[0];
    let last = *points.last().unwrap();
    let closed = first.distance(last) < (0.15 * len).max(diag * 0.12);
    if !closed {
        let chord = last - first;
        let cl = chord.length();
        let dev = points.iter().map(|p| point_segment_distance(*p, first, last).0).fold(0.0, f32::max);
        if cl > 0.0 && dev / cl < opts.line_tolerance {
            return Some(line(first, last, false, opts));
        }
        // Flèche : une longue hampe puis une pointe courte tracée d'un seul trait.
        let simp: Vec<Vec2> = simplify(&points.iter().map(|p| StrokePoint::new(*p, 1.0)).collect::<Vec<_>>(), diag * 0.05, 1e6).iter().map(|p| p.pos).collect();
        if simp.len() >= 4 {
            let shaft = simp[0].distance(simp[1]);
            let head: f32 = path_len(&simp[1..]);
            let near = simp[2..].iter().all(|p| p.distance(simp[1]) < shaft * 0.45);
            if shaft > head * 0.6 && near && shaft > diag * 0.5 {
                return Some(line(simp[0], simp[1], true, opts));
            }
        }
        return None;
    }
    let corners = loop_corners(points, diag * 0.06);
    let (ec, ra, rb, ea, eerr) = fit_ellipse(points);
    let n = corners.len();
    let poly_err = if (3..=10).contains(&n) { polygon_fit_error(points, &corners, diag) } else { f32::MAX };
    let angles = if n >= 3 { interior_angles(&corners) } else { vec![] };
    let sharp = angles.iter().filter(|a| **a < 2.5).count();
    // Erreurs comparées à la même échelle (rayon moyen) : un vrai polygone colle mieux à ses
    // côtés qu'à une ellipse ; un cercle tracé colle mieux à l'ellipse qu'à un octogone.
    let mean_r = points.iter().map(|p| p.distance(ec)).sum::<f32>() / points.len() as f32;
    let poly_rel = poly_err * diag / mean_r.max(1e-3);
    let prefer_polygon = (3..=10).contains(&n) && poly_err < 0.035 && (sharp == n || eerr > 0.09) && (poly_rel < eerr * 0.6 || eerr > 0.09);
    if prefer_polygon {
        return Some(polygon_shape(&corners, opts));
    }
    if eerr < 0.14 {
        let circle = (ra - rb).abs() / ra.max(rb) < 0.15;
        let (ra, rb, ang) = if circle {
            let r = (ra + rb) * 0.5;
            (r, r, 0.0)
        } else {
            (ra, rb, snap_angle(ea, PI / 2.0, 10f32.to_radians()))
        };
        // Ellipse : origine = coin haut-gauche de la boîte non tournée, rotation autour de l'origine.
        let size = Size::new(2.0 * ra, 2.0 * rb);
        let origin = ec - vec2(ra, rb).rotate(ang);
        return Some(Recognized { kind: if circle { ShapeKind::Circle } else { ShapeKind::Ellipse }, origin, rotation: ang, geometry: ShapeGeometry::Ellipse { size } });
    }
    None
}

fn line(a: Vec2, b: Vec2, arrow: bool, opts: &RecognizeOptions) -> Recognized {
    let d = b - a;
    let ang = snap_angle(d.y.atan2(d.x), opts.angle_step, opts.angle_tolerance);
    let end = a + vec2(ang.cos(), ang.sin()) * d.length();
    Recognized {
        kind: if arrow { ShapeKind::Arrow } else { ShapeKind::Line },
        origin: a,
        rotation: 0.0,
        geometry: ShapeGeometry::Line { start: Point::new(0.0, 0.0), control1: None, control2: None, end: pt(end - a), arrow_head: arrow },
    }
}

fn polygon_shape(corners: &[Vec2], opts: &RecognizeOptions) -> Recognized {
    let n = corners.len();
    let c = centroid(corners);
    let mean_r = corners.iter().map(|p| p.distance(c)).sum::<f32>() / n as f32;
    let mk = |kind, pts: Vec<Vec2>| {
        let b = bounds(&pts);
        Recognized { kind, origin: b.min, rotation: 0.0, geometry: ShapeGeometry::Polygon { points: pts.iter().map(|p| pt(*p - b.min)).collect() } }
    };
    let angles = interior_angles(corners);
    match n {
        3 => {
            // Triangle quasi équilatéral → régularisé.
            let sides: Vec<f32> = (0..3).map(|i| corners[i].distance(corners[(i + 1) % 3])).collect();
            let (mn, mx) = (sides.iter().copied().fold(f32::MAX, f32::min), sides.iter().copied().fold(0.0, f32::max));
            if mn / mx > 0.85 {
                let rot = snap_angle((corners[0] - c).x.atan2(-(corners[0] - c).y), TAU / 3.0, 12f32.to_radians());
                return mk(ShapeKind::Triangle, regular_polygon(c, mean_r, 3, rot));
            }
            mk(ShapeKind::Triangle, corners.to_vec())
        }
        4 => {
            let right = angles.iter().all(|a| (a - PI / 2.0).abs() < 18f32.to_radians());
            let e0 = corners[1] - corners[0];
            let edge_angle = e0.y.atan2(e0.x);
            let axis_aligned = (edge_angle - snap_angle(edge_angle, PI / 2.0, 12f32.to_radians())).abs() < 1e-6;
            if right {
                let w = e0.length();
                let h = corners[2].distance(corners[1]);
                let square = (w - h).abs() / w.max(h) < 0.12;
                let kind = if square { ShapeKind::Square } else { ShapeKind::Rectangle };
                if axis_aligned {
                    let b = bounds(corners);
                    let (w, h) = if square { let s = (b.width() + b.height()) * 0.5; (s, s) } else { (b.width(), b.height()) };
                    let o = b.min;
                    return mk(kind, vec![o, o + vec2(w, 0.0), o + vec2(w, h), o + vec2(0.0, h)]);
                }
                let ang = snap_angle(edge_angle, opts.angle_step, opts.angle_tolerance);
                let u = vec2(ang.cos(), ang.sin());
                let (w, h) = if square { let s = (w + h) * 0.5; (s, s) } else { (w, h) };
                let o = c - u * (w * 0.5) - u.perp() * (-h * 0.5);
                let wv = u * w;
                let hv = -u.perp() * h;
                return mk(kind, vec![o, o + wv, o + wv + hv, o + hv]);
            }
            // Losange : diagonales à peu près horizontale et verticale.
            let d1 = corners[2] - corners[0];
            let d2 = corners[3] - corners[1];
            let diag_axis = |d: Vec2| d.x.abs() < 0.25 * d.length() || d.y.abs() < 0.25 * d.length();
            if diag_axis(d1) && diag_axis(d2) {
                let b = bounds(corners);
                let m = vec2((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
                return mk(ShapeKind::Diamond, vec![vec2(m.x, b.min.y), vec2(b.max.x, m.y), vec2(m.x, b.max.y), vec2(b.min.x, m.y)]);
            }
            mk(ShapeKind::Polygon(4), corners.to_vec())
        }
        10 => {
            // Étoile : rayons alternés.
            let r: Vec<f32> = corners.iter().map(|p| p.distance(c)).collect();
            let (even, odd): (f32, f32) = (r.iter().step_by(2).sum::<f32>() / 5.0, r.iter().skip(1).step_by(2).sum::<f32>() / 5.0);
            let (outer, inner, first) = if even > odd { (even, odd, 0) } else { (odd, even, 1) };
            if inner / outer < 0.75 {
                let p0 = corners[first] - c;
                return mk(ShapeKind::Star, star(c, outer, inner, 5, p0.x.atan2(-p0.y)));
            }
            mk(ShapeKind::Polygon(8), regular_polygon(c, mean_r, 8, 0.0))
        }
        5..=9 => {
            let k = n.min(8);
            let p0 = corners[0] - c;
            mk(ShapeKind::Polygon(k as u8), regular_polygon(c, mean_r, k, p0.x.atan2(-p0.y)))
        }
        _ => mk(ShapeKind::Polygon(n as u8), corners.to_vec()),
    }
}

/// Polyligne d'une forme en coordonnées de page (`closed` = contour fermé).
pub fn shape_polyline(geometry: &ShapeGeometry, placement: &Affine, tolerance: f32) -> (Vec<Vec2>, bool) {
    match geometry {
        ShapeGeometry::Line { start, control1, control2, end, .. } => {
            let (a, b) = (v(*start), v(*end));
            let pts = match (control1, control2) {
                (None, None) => vec![a, b],
                (c1, c2) => {
                    let c1 = c1.map(v).unwrap_or_else(|| a.lerp(b, 1.0 / 3.0));
                    let c2 = c2.map(v).unwrap_or(c1);
                    let n = 48;
                    (0..=n).map(|i| crate::outline::bezier3(a, c1, c2, b, i as f32 / n as f32)).collect()
                }
            };
            (pts.into_iter().map(|p| placement.apply(p)).collect(), false)
        }
        ShapeGeometry::Polygon { points } => (points.iter().map(|p| placement.apply(v(*p))).collect(), true),
        ShapeGeometry::Ellipse { size } => {
            let (rx, ry) = (size.width * 0.5, size.height * 0.5);
            let r = rx.max(ry).max(0.1);
            let step = 2.0 * (1.0 - (tolerance / r).min(1.0)).acos();
            let n = ((TAU / step.max(0.02)).ceil() as usize).clamp(16, 256);
            let c = vec2(rx, ry);
            let pts = (0..n).map(|i| {
                let a = i as f32 / n as f32 * TAU;
                placement.apply(c + vec2(a.cos() * rx, a.sin() * ry))
            });
            (pts.collect(), true)
        }
    }
}

/// Pointe de flèche (triangle plein) au bout d'une ligne : longueur ∝ épaisseur.
pub fn arrow_head(tip: Vec2, dir: Vec2, width: f32) -> Vec<Vec2> {
    let d = dir.normalize_or(vec2(1.0, 0.0));
    let len = (width * 3.0).max(8.0);
    let half = len * 0.55;
    let base = tip - d * len;
    vec![tip, base + d.perp() * half, base - d.perp() * half]
}

/// Poignées d'édition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    /// Sommet `i` d'un polygone.
    Vertex(usize),
    /// Début / fin d'une ligne.
    Start,
    End,
    /// Point de contrôle (courbe à 3 points).
    Control,
    /// Coin de la boîte d'une ellipse (0 = haut-gauche, sens horaire).
    Corner(u8),
}

/// Positions (repère de la forme) des poignées.
pub fn handles(geometry: &ShapeGeometry) -> Vec<(Handle, Vec2)> {
    match geometry {
        ShapeGeometry::Line { start, end, control1, .. } => {
            let (a, b) = (v(*start), v(*end));
            vec![(Handle::Start, a), (Handle::End, b), (Handle::Control, control1.map(v).unwrap_or_else(|| a.lerp(b, 0.5)))]
        }
        ShapeGeometry::Polygon { points } => points.iter().enumerate().map(|(i, p)| (Handle::Vertex(i), v(*p))).collect(),
        ShapeGeometry::Ellipse { size } => {
            let (w, h) = (size.width, size.height);
            vec![(Handle::Corner(0), vec2(0.0, 0.0)), (Handle::Corner(1), vec2(w, 0.0)), (Handle::Corner(2), vec2(w, h)), (Handle::Corner(3), vec2(0.0, h))]
        }
    }
}

/// Déplace une poignée (coordonnées dans le repère de la forme). Pour une ellipse, renvoie aussi
/// le décalage d'origine à appliquer (coin haut-gauche déplacé).
pub fn move_handle(geometry: &ShapeGeometry, handle: Handle, to: Vec2) -> (ShapeGeometry, Vec2) {
    let mut g = geometry.clone();
    let mut shift = Vec2::ZERO;
    match (&mut g, handle) {
        (ShapeGeometry::Line { start, .. }, Handle::Start) => *start = pt(to),
        (ShapeGeometry::Line { end, .. }, Handle::End) => *end = pt(to),
        (ShapeGeometry::Line { start, end, control1, control2, .. }, Handle::Control) => {
            // Courbe à 3 points passant par `to` au milieu : contrôles quadratiques équivalents.
            let (a, b) = (v(*start), v(*end));
            let q = to * 2.0 - (a + b) * 0.5;
            *control1 = Some(pt(a + (q - a) * (2.0 / 3.0)));
            *control2 = Some(pt(b + (q - b) * (2.0 / 3.0)));
            if to.distance(a.lerp(b, 0.5)) < 1.0 {
                *control1 = None;
                *control2 = None;
            }
        }
        (ShapeGeometry::Polygon { points }, Handle::Vertex(i)) if i < points.len() => points[i] = pt(to),
        (ShapeGeometry::Ellipse { size }, Handle::Corner(k)) => {
            let (w, h) = (size.width, size.height);
            let fixed = match k % 4 {
                0 => vec2(w, h),
                1 => vec2(0.0, h),
                2 => vec2(0.0, 0.0),
                _ => vec2(w, 0.0),
            };
            let r = Rect::new(fixed.x, fixed.y, to.x, to.y);
            *size = Size::new(r.width().max(1.0), r.height().max(1.0));
            shift = r.min;
        }
        _ => {}
    }
    (g, shift)
}

/// Aire (pt²) et périmètre (pt) d'une forme, échelle comprise.
pub fn area_and_perimeter(geometry: &ShapeGeometry, placement: &Affine) -> (f32, f32) {
    let (pts, closed) = shape_polyline(geometry, placement, 0.05);
    let mut per = path_len(&pts);
    if closed && pts.len() > 2 {
        per += pts[0].distance(*pts.last().unwrap());
        (polygon_area(&pts).abs(), per)
    } else {
        (0.0, per)
    }
}

// ---- Guides d'alignement ----

/// Axe d'un guide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideAxis {
    /// Ligne verticale x = `at`.
    X,
    /// Ligne horizontale y = `at`.
    Y,
}

/// Guide d'alignement à afficher (ligne rouge).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    pub axis: GuideAxis,
    pub at: f32,
    pub from: f32,
    pub to: f32,
}

/// Aimante un rectangle en mouvement sur les bords et centres des autres (6 ancrages par axe,
/// `constantes-rendu.md` §8.2). Tolérance en pt (≈ 24 px ÷ √zoom ÷ zoom). Renvoie le décalage à
/// appliquer et les guides.
pub fn snap_to_guides(moving: &Rect, others: &[Rect], tolerance: f32) -> (Vec2, Vec<Guide>) {
    let anchors = |r: &Rect, axis: GuideAxis| match axis {
        GuideAxis::X => [r.min.x, (r.min.x + r.max.x) * 0.5, r.max.x],
        GuideAxis::Y => [r.min.y, (r.min.y + r.max.y) * 0.5, r.max.y],
    };
    let mut offset = Vec2::ZERO;
    let mut guides = Vec::new();
    for axis in [GuideAxis::X, GuideAxis::Y] {
        let mine = anchors(moving, axis);
        let mut best: Option<(f32, f32)> = None; // (|delta|, delta)
        for o in others {
            for a in anchors(o, axis) {
                for m in mine {
                    let d = a - m;
                    if d.abs() <= tolerance && best.is_none_or(|b| d.abs() < b.0 - 1e-3) {
                        best = Some((d.abs(), d));
                    }
                }
            }
        }
        if let Some((_, d)) = best {
            match axis {
                GuideAxis::X => offset.x = d,
                GuideAxis::Y => offset.y = d,
            }
            let moved = Rect { min: moving.min + if axis == GuideAxis::X { vec2(d, 0.0) } else { vec2(0.0, d) }, max: moving.max + if axis == GuideAxis::X { vec2(d, 0.0) } else { vec2(0.0, d) } };
            for o in others {
                for a in anchors(o, axis) {
                    if anchors(&moved, axis).iter().any(|m| (m - a).abs() < 1e-3) {
                        let span = moved.union(o);
                        let (from, to) = match axis {
                            GuideAxis::X => (span.min.y, span.max.y),
                            GuideAxis::Y => (span.min.x, span.max.x),
                        };
                        guides.push(Guide { axis, at: a, from, to });
                    }
                }
            }
        }
    }
    (offset, guides)
}

/// Tolérance d'aimantation (pt) pour un zoom donné : ~24 px ÷ √zoom.
pub fn guide_tolerance(zoom_px_per_pt: f32) -> f32 {
    24.0 / zoom_px_per_pt.max(0.01).sqrt() / zoom_px_per_pt.max(0.01)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_loop(poly: &[Vec2], per_edge: usize, jitter: f32) -> Vec<Vec2> {
        let mut out = Vec::new();
        let n = poly.len();
        for i in 0..n {
            for k in 0..per_edge {
                let t = k as f32 / per_edge as f32;
                let p = poly[i].lerp(poly[(i + 1) % n], t);
                let j = ((i * per_edge + k) as f32 * 1.7).sin() * jitter;
                out.push(p + vec2(j, -j));
            }
        }
        out.push(poly[0] + vec2(1.0, 1.5));
        out
    }

    fn kind_of(pts: &[Vec2]) -> Option<ShapeKind> {
        recognize(pts, &RecognizeOptions::default()).map(|r| r.kind)
    }

    #[test]
    fn recognizes_basic_shapes() {
        let o = vec2(100.0, 100.0);
        assert_eq!(kind_of(&[o, o + vec2(50.0, 1.0), o + vec2(100.0, 2.0)]), Some(ShapeKind::Line));
        let rect = [o, o + vec2(120.0, 0.0), o + vec2(120.0, 70.0), o + vec2(0.0, 70.0)];
        assert_eq!(kind_of(&sample_loop(&rect, 20, 0.8)), Some(ShapeKind::Rectangle));
        let sq = [o, o + vec2(80.0, 0.0), o + vec2(80.0, 82.0), o + vec2(0.0, 82.0)];
        assert_eq!(kind_of(&sample_loop(&sq, 20, 0.8)), Some(ShapeKind::Square));
        let tri = regular_polygon(o, 60.0, 3, 0.05);
        assert_eq!(kind_of(&sample_loop(&tri, 25, 0.8)), Some(ShapeKind::Triangle));
        let dia = [o + vec2(0.0, -50.0), o + vec2(35.0, 0.0), o + vec2(0.0, 50.0), o + vec2(-35.0, 0.0)];
        assert_eq!(kind_of(&sample_loop(&dia, 20, 0.6)), Some(ShapeKind::Diamond));
        for n in 5..=8 {
            let p = regular_polygon(o, 70.0, n, 0.1);
            assert_eq!(kind_of(&sample_loop(&p, 25, 0.5)), Some(ShapeKind::Polygon(n as u8)), "{n} côtés");
        }
        let st = star(o, 70.0, 30.0, 5, 0.0);
        assert_eq!(kind_of(&sample_loop(&st, 12, 0.4)), Some(ShapeKind::Star));
        let circle: Vec<Vec2> = (0..=90).map(|i| o + Vec2 { x: 50.0, y: 0.0 }.rotate(i as f32 / 90.0 * TAU) + vec2((i as f32).sin() * 0.8, 0.0)).collect();
        assert_eq!(kind_of(&circle), Some(ShapeKind::Circle));
        let ell: Vec<Vec2> = (0..=90).map(|i| { let a = i as f32 / 90.0 * TAU; o + vec2(a.cos() * 80.0, a.sin() * 40.0) }).collect();
        assert_eq!(kind_of(&ell), Some(ShapeKind::Ellipse));
        // Gribouillis : rien.
        let scribble: Vec<Vec2> = (0..80).map(|i| o + vec2((i as f32 * 0.9).sin() * 40.0 + i as f32, (i as f32 * 1.7).cos() * 30.0)).collect();
        assert_eq!(kind_of(&scribble), None);
    }

    #[test]
    fn arrow_and_angle_snap() {
        let a = vec2(0.0, 0.0);
        let tip = vec2(100.0, 3.0);
        let pts = vec![a, vec2(50.0, 1.5), tip, tip + vec2(-12.0, -9.0), tip, tip + vec2(-12.0, 9.0)];
        let r = recognize(&pts, &RecognizeOptions::default()).unwrap();
        assert_eq!(r.kind, ShapeKind::Arrow);
        match r.geometry {
            ShapeGeometry::Line { end, arrow_head, .. } => {
                assert!(arrow_head);
                assert!(end.y.abs() < 1e-3, "aimanté à 0° : {end:?}");
            }
            _ => panic!(),
        }
    }

    #[test]
    fn handles_and_guides() {
        let g = ShapeGeometry::Ellipse { size: Size::new(40.0, 20.0) };
        let (g2, shift) = move_handle(&g, Handle::Corner(0), vec2(-10.0, -5.0));
        assert_eq!(g2, ShapeGeometry::Ellipse { size: Size::new(50.0, 25.0) });
        assert_eq!(shift, vec2(-10.0, -5.0));
        let (off, guides) = snap_to_guides(&Rect::new(0.0, 0.0, 10.0, 10.0), &[Rect::new(12.5, 50.0, 30.0, 60.0)], 4.0);
        assert_eq!(off, vec2(2.5, 0.0));
        assert_eq!(guides.len(), 1);
        let (area, per) = area_and_perimeter(&ShapeGeometry::Polygon { points: vec![Point::new(0.0, 0.0), Point::new(10.0, 0.0), Point::new(10.0, 5.0), Point::new(0.0, 5.0)] }, &Affine::IDENTITY);
        assert!((area - 50.0).abs() < 1e-3 && (per - 30.0).abs() < 1e-3);
    }
}
