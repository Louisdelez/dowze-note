//! Rendu de l'encre : lissage des points saisis et calcul du contour d'un
//! trait à largeur variable (pression, vitesse, angle de plume).
//!
//! Le contour est un polygone fermé, réutilisé tel quel pour le SVG, le PDF
//! et les tests d'intersection — le rendu est donc identique partout.

use crate::geometry::Point;
use crate::model::{InkKind, Stroke};

/// Lissage « streamline » appliqué pendant la saisie : chaque nouveau point
/// est tiré vers le précédent selon `smoothing` (0 = brut, 1 = très lisse).
pub fn streamline(prev: Option<&Point>, raw: Point, smoothing: f32) -> Point {
    match prev {
        None => raw,
        Some(p) => {
            let k = 1.0 - smoothing.clamp(0.0, 0.95) * 0.85;
            Point { x: p.x + (raw.x - p.x) * k, y: p.y + (raw.y - p.y) * k, pressure: raw.pressure, t: raw.t }
        }
    }
}

/// Indique si la pression des points est « réelle » (stylet) ou constante
/// (souris, doigt). Sans pression, on simule une variation selon la vitesse.
fn has_real_pressure(pts: &[Point]) -> bool {
    let first = pts.first().map(|p| p.pressure).unwrap_or(0.5);
    pts.iter().any(|p| (p.pressure - first).abs() > 0.02)
}

/// Largeur (diamètre) du trait au point `i`.
pub fn width_at(stroke: &Stroke, i: usize, real_pressure: bool) -> f32 {
    let pts = &stroke.points;
    let p = pts[i];
    let base = stroke.width;
    let pressure = if real_pressure {
        p.pressure.clamp(0.0, 1.0)
    } else {
        // Vitesse locale → pression simulée : rapide = plus fin.
        let prev = if i > 0 { pts[i - 1] } else { p };
        let next = if i + 1 < pts.len() { pts[i + 1] } else { p };
        let d = prev.dist(&next);
        let dt = (next.t.saturating_sub(prev.t)).max(1) as f32;
        let speed = if next.t == prev.t { d / 6.0 } else { d / dt };
        (0.62 - speed.min(3.0) * 0.12).clamp(0.25, 0.7)
    };
    match stroke.kind {
        InkKind::Pen => base * (0.32 + 1.05 * pressure),
        InkKind::Ballpoint => base * (0.85 + 0.3 * pressure),
        InkKind::Pencil => base * (0.55 + 0.7 * pressure),
        InkKind::Highlighter | InkKind::Tape => base,
        InkKind::Calligraphy => {
            let prev = if i > 0 { pts[i - 1] } else { p };
            let next = if i + 1 < pts.len() { pts[i + 1] } else { p };
            let ang = (next.y - prev.y).atan2(next.x - prev.x);
            let nib = std::f32::consts::FRAC_PI_4;
            base * (0.18 + 0.95 * (ang - nib).sin().abs()) * (0.7 + 0.5 * pressure)
        }
    }
}

/// Contour fermé (polygone) du trait. Pour un point isolé, renvoie un disque.
pub fn outline(stroke: &Stroke) -> Vec<[f32; 2]> {
    let pts = dedupe(&stroke.points);
    if pts.is_empty() {
        return Vec::new();
    }
    let real = has_real_pressure(&stroke.points);
    let tmp = Stroke { points: pts.clone(), ..stroke.clone() };
    if pts.len() == 1 {
        let r = width_at(&tmp, 0, real).max(0.5) / 2.0;
        return circle(pts[0].x, pts[0].y, r, 16);
    }
    let n = pts.len();
    let mut widths: Vec<f32> = (0..n).map(|i| width_at(&tmp, i, real)).collect();
    // Lissage des largeurs pour éviter les à-coups.
    for _ in 0..2 {
        let w0 = widths.clone();
        for i in 1..n - 1 {
            widths[i] = (w0[i - 1] + 2.0 * w0[i] + w0[i + 1]) / 4.0;
        }
    }
    // Effilage du départ et de la fin pour le stylo plume.
    if stroke.kind == InkKind::Pen && n > 4 {
        let taper = (n / 6).clamp(1, 6);
        for k in 0..taper {
            let f = 0.55 + 0.45 * (k as f32 / taper as f32);
            widths[k] *= f;
            widths[n - 1 - k] *= f;
        }
    }
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    for i in 0..n {
        let a = if i == 0 { pts[0] } else { pts[i - 1] };
        let b = if i == n - 1 { pts[n - 1] } else { pts[i + 1] };
        let (mut tx, mut ty) = (b.x - a.x, b.y - a.y);
        let len = (tx * tx + ty * ty).sqrt();
        if len < 1e-6 {
            tx = 1.0;
            ty = 0.0;
        } else {
            tx /= len;
            ty /= len;
        }
        let (nx, ny) = (-ty, tx);
        let r = widths[i].max(0.3) / 2.0;
        left.push([pts[i].x + nx * r, pts[i].y + ny * r]);
        right.push([pts[i].x - nx * r, pts[i].y - ny * r]);
    }
    let mut poly = Vec::with_capacity(2 * n + 24);
    poly.extend_from_slice(&left);
    // Bout arrondi final.
    let end = pts[n - 1];
    let re = widths[n - 1].max(0.3) / 2.0;
    poly.extend(arc(end.x, end.y, re, left[n - 1], right[n - 1], 8));
    poly.extend(right.iter().rev());
    let start = pts[0];
    let rs = widths[0].max(0.3) / 2.0;
    poly.extend(arc(start.x, start.y, rs, right[0], left[0], 8));
    poly
}

fn dedupe(pts: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(pts.len());
    for p in pts {
        if out.last().map(|l| l.dist(p) > 0.25).unwrap_or(true) {
            out.push(*p);
        }
    }
    out
}

fn circle(cx: f32, cy: f32, r: f32, seg: usize) -> Vec<[f32; 2]> {
    (0..seg)
        .map(|i| {
            let a = i as f32 / seg as f32 * std::f32::consts::TAU;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}

/// Demi-cercle de `from` à `to` autour de (cx, cy), côté extérieur.
fn arc(cx: f32, cy: f32, r: f32, from: [f32; 2], to: [f32; 2], seg: usize) -> Vec<[f32; 2]> {
    let a0 = (from[1] - cy).atan2(from[0] - cx);
    let mut a1 = (to[1] - cy).atan2(to[0] - cx);
    // On tourne dans le sens horaire de `from` vers `to` (sens SVG, y vers le bas).
    while a1 > a0 {
        a1 -= std::f32::consts::TAU;
    }
    let mut out = Vec::with_capacity(seg);
    for k in 1..seg {
        let a = a0 + (a1 - a0) * (k as f32 / seg as f32);
        out.push([cx + r * a.cos(), cy + r * a.sin()]);
    }
    out
}

/// Chemin SVG lissé (quadratiques par points milieux) d'un polygone fermé.
pub fn polygon_to_svg_path(poly: &[[f32; 2]]) -> String {
    use std::fmt::Write;
    let n = poly.len();
    if n < 3 {
        return String::new();
    }
    let mid = |a: [f32; 2], b: [f32; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let mut d = String::with_capacity(n * 18);
    let m0 = mid(poly[0], poly[1]);
    let _ = write!(d, "M{:.2} {:.2}", m0[0], m0[1]);
    for i in 1..=n {
        let p = poly[i % n];
        let m = mid(p, poly[(i + 1) % n]);
        let _ = write!(d, "Q{:.2} {:.2} {:.2} {:.2}", p[0], p[1], m[0], m[1]);
    }
    d.push('Z');
    d
}

/// Chemin SVG d'une polyligne ouverte (surligneur, tirets, formes).
pub fn polyline_to_svg_path(pts: &[Point]) -> String {
    use std::fmt::Write;
    let mut d = String::with_capacity(pts.len() * 14);
    for (i, p) in pts.iter().enumerate() {
        let _ = write!(d, "{}{:.2} {:.2}", if i == 0 { 'M' } else { 'L' }, p.x, p.y);
    }
    if pts.len() == 1 {
        let p = pts[0];
        let _ = write!(d, "L{:.2} {:.2}", p.x + 0.01, p.y);
    }
    d
}

/// Mode de rendu d'un trait.
#[derive(Debug, Clone, PartialEq)]
pub enum StrokeRender {
    /// Polygone rempli (stylos).
    Fill { d: String },
    /// Trait de largeur fixe (surligneur, formes, tirets).
    Line { d: String, width: f32, dashed: bool, square_caps: bool },
}

pub fn render(stroke: &Stroke) -> StrokeRender {
    let polyline = matches!(stroke.kind, InkKind::Highlighter | InkKind::Tape) || stroke.dashed || stroke.shape.is_some();
    if polyline {
        StrokeRender::Line {
            d: polyline_to_svg_path(&stroke.points),
            width: stroke.width,
            dashed: stroke.dashed,
            square_caps: matches!(stroke.kind, InkKind::Highlighter | InkKind::Tape),
        }
    } else {
        StrokeRender::Fill { d: polygon_to_svg_path(&outline(stroke)) }
    }
}

/// Fragment SVG complet d'un trait (utilisé pour l'export et les vignettes).
pub fn stroke_svg(stroke: &Stroke) -> String {
    let color = stroke.color.to_hex();
    let op = stroke.kind.opacity() * stroke.color.alpha_f32() * if stroke.revealed { 0.16 } else { 1.0 };
    match render(stroke) {
        StrokeRender::Fill { d } => format!(r#"<path d="{d}" fill="{color}" opacity="{op:.2}"/>"#),
        StrokeRender::Line { d, width, dashed, square_caps } => {
            let cap = if square_caps { "butt" } else { "round" };
            let dash = if dashed { format!(r#" stroke-dasharray="{} {}""#, width * 2.5, width * 2.0) } else { String::new() };
            let blend = if stroke.kind == InkKind::Highlighter { r#" style="mix-blend-mode:multiply""# } else { "" };
            format!(
                r#"<path d="{d}" fill="none" stroke="{color}" stroke-width="{width:.2}" stroke-linecap="{cap}" stroke-linejoin="round" opacity="{op:.2}"{dash}{blend}/>"#
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;

    fn line_stroke(kind: InkKind) -> Stroke {
        let mut s = Stroke::new(kind, Color::BLACK, 3.0);
        for i in 0..30 {
            s.points.push(Point { x: i as f32 * 3.0, y: (i as f32 * 0.3).sin() * 10.0, pressure: 0.3 + i as f32 / 60.0, t: i * 8 });
        }
        s
    }

    #[test]
    fn outline_is_closed_polygon() {
        let s = line_stroke(InkKind::Pen);
        let poly = outline(&s);
        assert!(poly.len() > 60);
        let d = polygon_to_svg_path(&poly);
        assert!(d.starts_with('M') && d.ends_with('Z'));
    }

    #[test]
    fn single_dot() {
        let mut s = Stroke::new(InkKind::Pen, Color::BLACK, 3.0);
        s.points.push(Point::new(5.0, 5.0));
        assert_eq!(outline(&s).len(), 16);
    }

    #[test]
    fn highlighter_is_line() {
        assert!(matches!(render(&line_stroke(InkKind::Highlighter)), StrokeRender::Line { .. }));
        assert!(stroke_svg(&line_stroke(InkKind::Calligraphy)).contains("fill="));
    }
}
