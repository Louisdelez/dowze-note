//! Gomme partielle **exacte** et chemins personnalisés (`EncodedCustomPath`, `EncodedFillPath`).
//!
//! Comme la référence (`constantes-rendu.md` §7, `pipeline-traits.md` §7) : on soustrait le
//! contour de la gomme (trait lisse épaissi à la taille de la gomme, bouts ronds) du contour du
//! trait par opération booléenne ; chaque morceau restant devient une nouvelle encre qui porte
//! la portion conservée de la ligne centrale, le **contour exact** après découpe (chemin
//! personnalisé, rempli en pair-impair) et la phase de tirets / graine de crayon de l'original.
//! Les opérations booléennes sont confiées à `i_overlay` (Rust pur, compatible wasm).

use crate::constants::InkConstants;
use crate::encoding::{auto_precision, decode, encode, DecodeError, ElementKind, PathElement};
use crate::eraser::{split_points, EraserPath, SplitResult};
use crate::geom::{point_in_polygon, polygon_area, vec2, Rect, Vec2};
use crate::outline::{stroke_outline, Outline};
use crate::stroke::{points_bounds, Stroke, StrokePoint};
use crate::tool::{Brush, StrokeStyle};
use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;

/// Contour fermé.
pub type Contour = Vec<Vec2>;
/// Forme : contour extérieur puis trous.
pub type Shape = Vec<Contour>;

fn to_io(c: &[Vec2]) -> Vec<[f64; 2]> {
    c.iter().map(|p| [p.x as f64, p.y as f64]).collect()
}

fn from_io(shapes: Vec<Vec<Vec<[f64; 2]>>>) -> Vec<Shape> {
    shapes
        .into_iter()
        .map(|s| s.into_iter().map(|c| c.into_iter().map(|p| vec2(p[0] as f32, p[1] as f32)).collect()).collect())
        .collect()
}

/// Contours d'un `Outline` (sans attributs).
pub fn outline_contours(o: &Outline) -> Vec<Contour> {
    o.contours.iter().filter(|c| c.len() >= 3).map(|c| c.iter().map(|v| v.pos).collect()).collect()
}

/// Union (règle non nulle) de contours de même orientation.
pub fn union(contours: &[Contour]) -> Vec<Shape> {
    if contours.is_empty() {
        return Vec::new();
    }
    let subj: Vec<Vec<[f64; 2]>> = contours.iter().map(|c| to_io(c)).collect();
    let empty: Vec<Vec<[f64; 2]>> = Vec::new();
    from_io(subj.overlay(&empty, OverlayRule::Subject, FillRule::NonZero))
}

fn flat(shapes: &[Shape]) -> Vec<Vec<[f64; 2]>> {
    shapes.iter().flat_map(|s| s.iter().map(|c| to_io(c))).collect()
}

/// `a − b` (formes : contour extérieur + trous, règle pair-impair à l'intérieur de chaque
/// forme, les formes ne se recouvrent pas).
pub fn difference(a: &[Shape], b: &[Contour]) -> Vec<Shape> {
    let clip: Vec<Vec<[f64; 2]>> = b.iter().map(|c| to_io(c)).collect();
    from_io(flat(a).overlay(&clip, OverlayRule::Difference, FillRule::EvenOdd))
}

/// `a ∩ b`.
pub fn intersection(a: &[Contour], b: &[Shape]) -> Vec<Shape> {
    let subj: Vec<Vec<[f64; 2]>> = a.iter().map(|c| to_io(c)).collect();
    from_io(subj.overlay(&flat(b), OverlayRule::Intersect, FillRule::EvenOdd))
}

/// Aire totale (trous déduits).
pub fn shapes_area(shapes: &[Shape]) -> f32 {
    shapes.iter().map(|s| s.iter().map(|c| polygon_area(c)).sum::<f32>().abs()).sum()
}

/// Point dans un ensemble de formes (pair-impair).
pub fn point_in_shapes(p: Vec2, shapes: &[Shape]) -> bool {
    shapes.iter().any(|s| s.iter().filter(|c| point_in_polygon(p, c)).count() % 2 == 1)
}

pub fn shapes_bounds(shapes: &[Shape]) -> Rect {
    let mut r = Rect::EMPTY;
    for p in shapes.iter().flatten().flatten() {
        r.include(*p);
    }
    r
}

/// Contour plein du trait (union de ses morceaux). Pour les tirets et points, c'est le contour
/// plein de largeur uniforme : le motif est appliqué au rendu (motif ∩ chemin personnalisé).
pub fn stroke_shapes(stroke: &Stroke, c: &InkConstants) -> Vec<Shape> {
    let mut b = stroke.brush;
    if matches!(b.style, StrokeStyle::Dash | StrokeStyle::Dots) {
        b.style = StrokeStyle::FixedWidth;
        let pts: Vec<StrokePoint> = stroke.points.iter().map(|p| StrokePoint { width: b.width, ..*p }).collect();
        return union(&outline_contours(&stroke_outline(&pts, &b, c)));
    }
    union(&outline_contours(&stroke_outline(&stroke.points, &b, c)))
}

/// Contour de la gomme : le chemin de gomme épaissi à son diamètre, bouts ronds.
pub fn eraser_contours(eraser: &EraserPath, c: &InkConstants) -> Vec<Contour> {
    let mut b = Brush::ballpoint(c);
    b.width = eraser.radius * 2.0;
    b.style = StrokeStyle::FixedWidth;
    let pts: Vec<StrokePoint> = eraser.points.iter().map(|p| StrokePoint::new(*p, b.width)).collect();
    outline_contours(&stroke_outline(&pts, &b, c))
}

/// Encode des formes en chemin non attribué (un sous-chemin par contour), relatif à `origin`.
pub fn encode_shapes(shapes: &[Shape], origin: Vec2) -> Vec<u8> {
    let mut els = Vec::new();
    for c in shapes.iter().flatten() {
        if c.len() < 3 {
            continue;
        }
        els.push(PathElement::move_to(c[0] - origin, None));
        for p in &c[1..] {
            els.push(PathElement::line_to(*p - origin, None));
        }
    }
    encode(&els, auto_precision(&els))
}

/// Décode un chemin personnalisé ou de remplissage en contours (pair-impair) ; les courbes
/// sont aplaties à `spacing`.
pub fn decode_contours(bytes: &[u8], origin: Vec2, spacing: f32) -> Result<Vec<Contour>, DecodeError> {
    let els = decode(bytes)?;
    let mut out: Vec<Contour> = Vec::new();
    let mut cur = Vec2::ZERO;
    for e in &els {
        match e.kind {
            ElementKind::MoveTo => {
                cur = e.pts[0];
                out.push(vec![cur + origin]);
            }
            ElementKind::Line => {
                cur = e.pts[0];
                if let Some(c) = out.last_mut() {
                    c.push(cur + origin);
                }
            }
            _ => {
                let ctrl = if e.kind == ElementKind::Quadratic {
                    [cur, cur + (e.pts[0] - cur) * (2.0 / 3.0), e.pts[1] + (e.pts[0] - e.pts[1]) * (2.0 / 3.0), e.pts[1]]
                } else {
                    [cur, e.pts[0], e.pts[1], e.pts[2]]
                };
                let len = ctrl[0].distance(ctrl[1]) + ctrl[1].distance(ctrl[2]) + ctrl[2].distance(ctrl[3]);
                let n = ((len / spacing).ceil() as usize).clamp(1, 128);
                if let Some(c) = out.last_mut() {
                    for k in 1..=n {
                        let t = k as f32 / n as f32;
                        c.push(crate::outline::bezier3(ctrl[0], ctrl[1], ctrl[2], ctrl[3], t) + origin);
                    }
                }
                cur = e.end();
            }
        }
    }
    out.retain(|c| c.len() >= 3);
    Ok(out)
}

/// Regroupe des contours pair-impair en formes (contour extérieur + trous contenus).
pub fn contours_to_shapes(contours: &[Contour]) -> Vec<Shape> {
    if contours.is_empty() {
        return Vec::new();
    }
    let subj: Vec<Vec<[f64; 2]>> = contours.iter().map(|c| to_io(c)).collect();
    let empty: Vec<Vec<[f64; 2]>> = Vec::new();
    from_io(subj.overlay(&empty, OverlayRule::Subject, FillRule::EvenOdd))
}

/// Morceau restant après une gomme partielle exacte.
#[derive(Clone, Debug)]
pub struct ErasedPiece {
    /// Trait du morceau (pinceau d'origine, phase de tirets corrigée).
    pub stroke: Stroke,
    /// Contour exact après découpe (devient `EncodedCustomPath`).
    pub shapes: Vec<Shape>,
}

/// Gomme partielle exacte. `custom` : contour personnalisé existant (morceau déjà gommé).
/// Renvoie `None` si la gomme ne change rien, sinon les morceaux (vide = tout effacé).
pub fn erase_exact(stroke: &Stroke, custom: Option<&[Shape]>, eraser: &EraserPath, c: &InkConstants) -> Option<Vec<ErasedPiece>> {
    let subject: Vec<Shape> = match custom {
        Some(s) => s.to_vec(),
        None => stroke_shapes(stroke, c),
    };
    let sb = shapes_bounds(&subject).union(&points_bounds(&stroke.points));
    if !sb.intersects(&eraser.bounds()) {
        return None;
    }
    let clip = eraser_contours(eraser, c);
    let before = shapes_area(&subject);
    let rest = difference(&subject, &clip);
    let after = shapes_area(&rest);
    if (before - after).abs() <= before * 1e-4 + 1e-4 {
        return None;
    }
    // Ligne centrale coupée là où la gomme touche l'encre (rayon + demi-largeur).
    let centers: Vec<Vec<StrokePoint>> = match split_points(&stroke.points, eraser) {
        SplitResult::Untouched => vec![stroke.points.clone()],
        SplitResult::Split(p) => p,
    };
    // Abscisse curviligne de départ de chaque morceau dans le trait d'origine (phase des tirets).
    let starts: Vec<f32> = centers.iter().map(|p| arclen_of(&stroke.points, p.first().map(|q| q.pos).unwrap_or_default())).collect();
    let mut groups: Vec<Vec<Shape>> = vec![Vec::new(); centers.len()];
    let mut orphans: Vec<Shape> = Vec::new();
    for shape in rest {
        let inside: Vec<usize> = centers.iter().map(|pts| pts.iter().filter(|p| point_in_shapes(p.pos, std::slice::from_ref(&shape))).count()).collect();
        let best = inside.iter().enumerate().max_by_key(|(_, n)| **n).map(|(i, n)| (i, *n));
        match best {
            Some((i, n)) if n > 0 => groups[i].push(shape),
            _ => {
                // Pas de ligne centrale dedans : rattaché au morceau le plus proche.
                let cen = shape_centroid(&shape);
                let near = centers
                    .iter()
                    .enumerate()
                    .map(|(i, pts)| (i, pts.iter().map(|p| p.pos.distance(cen)).fold(f32::MAX, f32::min)))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                match near {
                    Some((i, d)) if d < stroke.brush.width * 2.0 + 1.0 => groups[i].push(shape),
                    _ => orphans.push(shape),
                }
            }
        }
    }
    let period = stroke.brush.effective_dash_period(c);
    let mut out: Vec<ErasedPiece> = Vec::new();
    for ((pts, shapes), start) in centers.into_iter().zip(groups).zip(starts) {
        if shapes.is_empty() {
            continue;
        }
        let mut brush = stroke.brush;
        if matches!(brush.style, StrokeStyle::Dash | StrokeStyle::Dots) {
            brush.dash_phase = (brush.dash_phase + start).rem_euclid(period);
        }
        out.push(ErasedPiece { stroke: Stroke::new(brush, pts), shapes });
    }
    // Restes sans ligne centrale (gomme plus fine que le trait) : encre réduite à un point.
    for shape in orphans {
        let cen = shape_centroid(&shape);
        out.push(ErasedPiece { stroke: Stroke::new(stroke.brush, vec![StrokePoint::new(cen, stroke.brush.width)]), shapes: vec![shape] });
    }
    Some(out)
}

fn shape_centroid(s: &Shape) -> Vec2 {
    let c = &s[0];
    let n = c.len().max(1) as f32;
    c.iter().fold(Vec2::ZERO, |a, p| a + *p) * (1.0 / n)
}

fn arclen_of(pts: &[StrokePoint], at: Vec2) -> f32 {
    let mut acc = 0.0;
    let mut best = (f32::MAX, 0.0);
    for w in pts.windows(2) {
        let (d, t) = crate::geom::point_segment_distance(at, w[0].pos, w[1].pos);
        let seg = w[0].pos.distance(w[1].pos);
        if d < best.0 {
            best = (d, acc + seg * t);
        }
        acc += seg;
    }
    best.1
}

/// Contours à dessiner pour un trait à tirets/points coupé : motif ∩ contour personnalisé.
pub fn dashed_custom(stroke: &Stroke, shapes: &[Shape], c: &InkConstants) -> Vec<Shape> {
    let dashes = outline_contours(&stroke_outline(&stroke.points, &stroke.brush, c));
    intersection(&dashes, shapes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fit::EncodedStroke;

    fn hline(c: &InkConstants, w: f32) -> Stroke {
        let mut b = Brush::ballpoint(c);
        b.width = w;
        Stroke::new(b, (0..=50).map(|i| StrokePoint { t: i as f64 * 8.0, ..StrokePoint::new(vec2(i as f32 * 2.0, 0.0), w) }).collect())
    }

    #[test]
    fn cut_in_two_with_exact_edges() {
        let c = InkConstants::default();
        let s = hline(&c, 4.0);
        let e = EraserPath::segment(vec2(50.0, -20.0), vec2(50.0, 20.0), 5.0);
        let pieces = erase_exact(&s, None, &e, &c).unwrap();
        assert_eq!(pieces.len(), 2);
        // Aire = capsule d'origine − bande de la gomme (10 de large sur 4 de haut).
        let total: f32 = pieces.iter().map(|p| shapes_area(&p.shapes)).sum();
        let original = shapes_area(&stroke_shapes(&s, &c));
        assert!((original - total - 40.0).abs() < 1.5, "{original} − {total}");
        // Le bord coupé suit la gomme : aucun point du contour à moins de 5 − ε du centre.
        for p in &pieces {
            for q in p.shapes.iter().flatten().flatten() {
                assert!((*q - vec2(50.0, q.y)).length() >= 4.9 || q.y.abs() > 2.01, "{q:?}");
            }
        }
    }

    #[test]
    fn thin_eraser_along_center_leaves_two_slivers() {
        let c = InkConstants::default();
        let s = hline(&c, 10.0);
        let e = EraserPath::segment(vec2(-10.0, 0.0), vec2(110.0, 0.0), 1.0);
        let pieces = erase_exact(&s, None, &e, &c).unwrap();
        // La ligne centrale est entièrement effacée, deux bandes restent (au-dessus, au-dessous).
        let n: usize = pieces.iter().map(|p| p.shapes.len()).sum();
        assert_eq!(n, 2);
    }

    #[test]
    fn miss_is_none_and_custom_roundtrip() {
        let c = InkConstants::default();
        let s = hline(&c, 4.0);
        assert!(erase_exact(&s, None, &EraserPath::segment(vec2(0.0, 30.0), vec2(100.0, 30.0), 3.0), &c).is_none());
        let pieces = erase_exact(&s, None, &EraserPath::segment(vec2(30.0, -9.0), vec2(30.0, 9.0), 3.0), &c).unwrap();
        let origin = pieces[0].stroke.points[0].pos;
        let bytes = encode_shapes(&pieces[0].shapes, origin);
        // Non attribué : types 7 (moveto) et 6 (ligne).
        assert!(bytes[3] == 7);
        let back = contours_to_shapes(&decode_contours(&bytes, origin, 0.5).unwrap());
        assert!((shapes_area(&back) - shapes_area(&pieces[0].shapes)).abs() < 0.05);
        // Second passage sur le morceau (chemin personnalisé existant).
        let again = erase_exact(&pieces[0].stroke, Some(&back), &EraserPath::segment(vec2(10.0, -9.0), vec2(10.0, 9.0), 3.0), &c).unwrap();
        assert_eq!(again.len(), 2);
        // L'encodage de la ligne centrale reste valide.
        assert!(EncodedStroke::encode(&again[0].stroke, &c).elements().is_ok());
    }

    #[test]
    fn dash_phase_continues() {
        let c = InkConstants::default();
        let mut s = hline(&c, 2.0);
        s.brush = Brush::dashed(&c);
        let pieces = erase_exact(&s, None, &EraserPath::segment(vec2(50.0, -9.0), vec2(50.0, 9.0), 4.0), &c).unwrap();
        let period = s.brush.effective_dash_period(&c);
        // Le morceau de droite commence à x ≈ 55 : phase = 55 mod 6.
        let right = pieces.iter().max_by(|a, b| a.stroke.points[0].pos.x.total_cmp(&b.stroke.points[0].pos.x)).unwrap();
        let expect = right.stroke.points[0].pos.x.rem_euclid(period);
        assert!((right.stroke.brush.dash_phase - expect).abs() < 0.05, "{} vs {expect}", right.stroke.brush.dash_phase);
    }
}
