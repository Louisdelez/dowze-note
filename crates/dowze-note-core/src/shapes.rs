//! Reconnaissance de formes : un trait tracé à main levée est régularisé en
//! ligne, flèche, rectangle, ellipse, triangle ou polygone.

use crate::geometry::{polyline_length, simplify, Point, Rect};
use crate::model::{ShapeKind, Stroke};

#[derive(Debug, Clone, PartialEq)]
pub struct Recognized {
    pub kind: ShapeKind,
    pub points: Vec<Point>,
}

/// Tente de reconnaître une forme. `None` si le trait n'en est pas une.
pub fn recognize(points: &[Point]) -> Option<Recognized> {
    if points.len() < 4 {
        return None;
    }
    let len = polyline_length(points);
    let bb = Rect::from_points(points)?;
    let diag = (bb.w.powi(2) + bb.h.powi(2)).sqrt();
    if len < 12.0 || diag < 8.0 {
        return None;
    }
    let first = points[0];
    let last = *points.last().unwrap();
    let gap = first.dist(&last);

    // Ligne droite : distance extrémités ≈ longueur parcourue.
    if gap / len > 0.94 {
        return Some(Recognized { kind: ShapeKind::Line, points: vec![first, last] });
    }

    // Flèche : un trait ouvert dont la simplification donne 4 sommets
    // (tige + deux barbes revenant près de la pointe) — détection simple.
    let closed = gap < diag * 0.22;
    if !closed {
        let simp = simplify(points, diag * 0.06);
        if simp.len() == 2 || (simp.len() == 3 && angle_at(&simp, 1) > 160.0) {
            return Some(Recognized { kind: ShapeKind::Line, points: vec![first, last] });
        }
        return None;
    }

    let simp = simplify(points, diag * 0.07);
    // Simplification fermée : on retire le dernier point s'il rejoint le premier.
    let mut verts: Vec<Point> = simp.clone();
    if verts.len() > 2 && verts[0].dist(verts.last().unwrap()) < diag * 0.22 {
        verts.pop();
    }
    let corners = verts.len();

    // Ellipse : variance du rayon faible par rapport au centre de la boîte.
    let (cx, cy) = bb.center();
    let (rx, ry) = (bb.w / 2.0, bb.h / 2.0);
    if rx > 2.0 && ry > 2.0 {
        let err: f32 = points
            .iter()
            .map(|p| {
                let v = ((p.x - cx) / rx).powi(2) + ((p.y - cy) / ry).powi(2);
                (v.sqrt() - 1.0).abs()
            })
            .sum::<f32>()
            / points.len() as f32;
        if err < 0.12 && corners > 4 {
            return Some(Recognized { kind: ShapeKind::Ellipse, points: ellipse(cx, cy, rx, ry, 64) });
        }
    }

    match corners {
        3 => {
            let mut v = verts.clone();
            v.push(verts[0]);
            Some(Recognized { kind: ShapeKind::Triangle, points: v })
        }
        4 => {
            // Rectangle aligné si les côtés sont proches des axes, sinon quadrilatère.
            let axis_aligned = verts.windows(2).all(|w| {
                let a = (w[1].y - w[0].y).atan2(w[1].x - w[0].x).to_degrees().abs() % 90.0;
                !(18.0..=72.0).contains(&a)
            });
            if axis_aligned {
                Some(Recognized {
                    kind: ShapeKind::Rectangle,
                    points: vec![
                        Point::new(bb.x, bb.y),
                        Point::new(bb.right(), bb.y),
                        Point::new(bb.right(), bb.bottom()),
                        Point::new(bb.x, bb.bottom()),
                        Point::new(bb.x, bb.y),
                    ],
                })
            } else {
                let mut v = verts.clone();
                v.push(verts[0]);
                Some(Recognized { kind: ShapeKind::Polygon, points: v })
            }
        }
        5..=8 => {
            let mut v = verts.clone();
            v.push(verts[0]);
            Some(Recognized { kind: ShapeKind::Polygon, points: v })
        }
        _ => {
            if rx > 2.0 && ry > 2.0 {
                Some(Recognized { kind: ShapeKind::Ellipse, points: ellipse(cx, cy, rx, ry, 64) })
            } else {
                None
            }
        }
    }
}

fn angle_at(pts: &[Point], i: usize) -> f32 {
    let (a, b, c) = (pts[i - 1], pts[i], pts[i + 1]);
    let v1 = (a.x - b.x, a.y - b.y);
    let v2 = (c.x - b.x, c.y - b.y);
    let dot = v1.0 * v2.0 + v1.1 * v2.1;
    let n = ((v1.0.powi(2) + v1.1.powi(2)) * (v2.0.powi(2) + v2.1.powi(2))).sqrt();
    if n < 1e-6 {
        return 180.0;
    }
    (dot / n).clamp(-1.0, 1.0).acos().to_degrees()
}

pub fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, seg: usize) -> Vec<Point> {
    (0..=seg)
        .map(|i| {
            let a = i as f32 / seg as f32 * std::f32::consts::TAU;
            Point::new(cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// Flèche de `a` vers `b` (tige + deux barbes) sous forme de polyligne.
pub fn arrow(a: Point, b: Point, head: f32) -> Vec<Point> {
    let ang = (b.y - a.y).atan2(b.x - a.x);
    let l = Point::new(b.x - head * (ang - 0.45).cos(), b.y - head * (ang - 0.45).sin());
    let r = Point::new(b.x - head * (ang + 0.45).cos(), b.y - head * (ang + 0.45).sin());
    vec![a, b, l, b, r]
}

/// Remplace les points d'un trait par la forme reconnue.
pub fn apply(stroke: &mut Stroke) -> bool {
    match recognize(&stroke.points) {
        Some(r) => {
            stroke.points = r.points;
            stroke.shape = Some(r.kind);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line() {
        let pts: Vec<Point> = (0..50).map(|i| Point::new(i as f32 * 2.0, i as f32 + (i % 3) as f32 * 0.2)).collect();
        assert_eq!(recognize(&pts).unwrap().kind, ShapeKind::Line);
    }

    #[test]
    fn circle() {
        let pts = ellipse(100.0, 100.0, 50.0, 50.0, 80);
        let r = recognize(&pts).unwrap();
        assert_eq!(r.kind, ShapeKind::Ellipse);
    }

    #[test]
    fn rectangle() {
        let mut pts = Vec::new();
        for i in 0..=20 {
            pts.push(Point::new(i as f32 * 5.0, 0.0));
        }
        for i in 0..=20 {
            pts.push(Point::new(100.0, i as f32 * 3.0));
        }
        for i in 0..=20 {
            pts.push(Point::new(100.0 - i as f32 * 5.0, 60.0));
        }
        for i in 0..=20 {
            pts.push(Point::new(0.0, 60.0 - i as f32 * 3.0));
        }
        assert_eq!(recognize(&pts).unwrap().kind, ShapeKind::Rectangle);
    }
}
