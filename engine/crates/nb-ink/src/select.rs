//! Sélection : touche sur chaque type d'entité, lasso libre et rectangle, poignées,
//! transformations (déplacer, redimensionner, pivoter), alignement.
//!
//! Valeurs de référence (`constantes-rendu.md` §8.1, `14-selection-lasso.md`) : diamètre de
//! touche minimal 10 px écran ; lasso : un point tous les 2 pt ; un objet est sélectionné s'il
//! coupe le lasso / le rectangle ou s'y trouve ; rotation par pas de 15° avec ⇧ (sinon 1°) ;
//! objets verrouillés jamais sélectionnés par lasso ou rectangle.

use crate::boolean::{point_in_shapes, Shape};
use crate::geom::{distance_to_polyline, point_in_polygon, segments_intersect, vec2, Affine, Rect, Vec2};

/// Géométrie de touche d'une entité, en pt de page.
#[derive(Clone, Debug)]
pub enum HitGeometry {
    /// Ligne centrale et demi-largeur (encre, ligne, connecteur).
    Polyline { points: Vec<Vec2>, radius: f32, closed: bool },
    /// Polygone (forme fermée) ; `filled` : l'intérieur compte.
    Polygon { points: Vec<Vec2>, border: f32, filled: bool },
    /// Contour exact (encre gommée : chemin personnalisé).
    Shapes(Vec<Shape>),
    /// Boîte éventuellement tournée (blocs : texte, image, tableau).
    Box { rect: Rect, rotation: f32 },
}

/// Entité sélectionnable.
#[derive(Clone, Debug)]
pub struct Selectable<Id> {
    pub id: Id,
    pub geometry: HitGeometry,
    pub bounds: Rect,
    pub locked: bool,
    pub z: i64,
}

fn box_corners(rect: &Rect, rotation: f32) -> [Vec2; 4] {
    let c = vec2((rect.min.x + rect.max.x) * 0.5, (rect.min.y + rect.max.y) * 0.5);
    let m = Affine::around(c, &Affine::rotate(rotation));
    [m.apply(rect.min), m.apply(vec2(rect.max.x, rect.min.y)), m.apply(rect.max), m.apply(vec2(rect.min.x, rect.max.y))]
}

/// Contours (polylignes) représentant la géométrie, pour les tests d'intersection.
fn outlines(g: &HitGeometry) -> Vec<(Vec<Vec2>, bool)> {
    match g {
        HitGeometry::Polyline { points, closed, .. } => vec![(points.clone(), *closed)],
        HitGeometry::Polygon { points, .. } => vec![(points.clone(), true)],
        HitGeometry::Shapes(s) => s.iter().flatten().map(|c| (c.clone(), true)).collect(),
        HitGeometry::Box { rect, rotation } => vec![(box_corners(rect, *rotation).to_vec(), true)],
    }
}

/// Touche d'un point avec une tolérance supplémentaire `tol` (pt). Pour l'encre, la référence
/// prend un diamètre max(largeur × zoom, 10 px) : passer `tol = max(0, 5 px / zoom − largeur/2)`.
pub fn hit_point(g: &HitGeometry, p: Vec2, tol: f32) -> bool {
    match g {
        HitGeometry::Polyline { points, radius, closed } => distance_to_polyline(p, points, *closed) <= radius + tol,
        HitGeometry::Polygon { points, border, filled } => {
            (*filled && point_in_polygon(p, points)) || distance_to_polyline(p, points, true) <= border * 0.5 + tol
        }
        HitGeometry::Shapes(s) => point_in_shapes(p, s) || s.iter().flatten().any(|c| distance_to_polyline(p, c, true) <= tol),
        HitGeometry::Box { rect, rotation } => {
            let c = box_corners(rect, *rotation);
            point_in_polygon(p, &c) || distance_to_polyline(p, &c, true) <= tol
        }
    }
}

/// Tolérance de touche (pt) pour un trait de largeur `width` au zoom `zoom` (px/pt).
pub fn ink_hit_tolerance(width: f32, zoom: f32, min_px: f32) -> f32 {
    ((min_px / zoom.max(1e-3)) * 0.5 - width * 0.5).max(0.0)
}

fn any_point_inside(g: &HitGeometry, poly: &[Vec2]) -> bool {
    outlines(g).iter().any(|(pts, _)| pts.iter().any(|p| point_in_polygon(*p, poly)))
}

fn crosses(g: &HitGeometry, poly: &[Vec2]) -> bool {
    let n = poly.len();
    for (pts, closed) in outlines(g) {
        let m = pts.len();
        if m < 2 {
            continue;
        }
        let segs = if closed { m } else { m - 1 };
        for i in 0..segs {
            let (a0, a1) = (pts[i], pts[(i + 1) % m]);
            for j in 0..n {
                if segments_intersect(a0, a1, poly[j], poly[(j + 1) % n]) {
                    return true;
                }
            }
        }
    }
    false
}

/// L'entité est-elle prise par le polygone de sélection (coupe ou contenue) ?
pub fn selected_by_polygon(g: &HitGeometry, poly: &[Vec2]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    any_point_inside(g, poly) || crosses(g, poly) || poly.iter().take(1).any(|p| hit_point(g, *p, 0.0))
}

/// Lasso libre : ids des entités non verrouillées sélectionnées.
pub fn lasso_select<Id: Copy>(items: &[Selectable<Id>], lasso: &[Vec2]) -> Vec<Id> {
    let mut b = Rect::EMPTY;
    for p in lasso {
        b.include(*p);
    }
    items.iter().filter(|it| !it.locked && it.bounds.intersects(&b) && selected_by_polygon(&it.geometry, lasso)).map(|it| it.id).collect()
}

/// Rectangle : ids des entités non verrouillées qui le coupent.
pub fn rect_select<Id: Copy>(items: &[Selectable<Id>], r: &Rect) -> Vec<Id> {
    let poly = [r.min, vec2(r.max.x, r.min.y), r.max, vec2(r.min.x, r.max.y)];
    items.iter().filter(|it| !it.locked && it.bounds.intersects(r) && selected_by_polygon(&it.geometry, &poly)).map(|it| it.id).collect()
}

/// Entité la plus haute (z) sous le point.
pub fn pick<Id: Copy>(items: &[Selectable<Id>], p: Vec2, tol: f32) -> Option<Id> {
    items.iter().filter(|it| it.bounds.inflate(tol + 1.0).contains(p) && hit_point(&it.geometry, p, tol)).max_by_key(|it| it.z).map(|it| it.id)
}

/// Ajoute un point au lasso s'il est à ≥ 2 pt du précédent.
pub fn lasso_push(lasso: &mut Vec<Vec2>, p: Vec2) {
    if lasso.last().is_none_or(|l| l.distance(p) >= 2.0) {
        lasso.push(p);
    }
}

/// Poignée de transformation d'une sélection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformHandle {
    /// Coins 0..4 (haut-gauche, haut-droit, bas-droit, bas-gauche).
    Corner(u8),
    /// Milieux des côtés 0..4 (haut, droite, bas, gauche).
    Edge(u8),
    Rotate,
    /// Intérieur : déplacement.
    Move,
}

/// Positions des poignées (pt) ; la poignée de rotation est à `rotate_offset` au-dessus.
pub fn transform_handles(b: &Rect, rotate_offset: f32) -> Vec<(TransformHandle, Vec2)> {
    let (x0, y0, x1, y1) = (b.min.x, b.min.y, b.max.x, b.max.y);
    let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
    vec![
        (TransformHandle::Corner(0), vec2(x0, y0)),
        (TransformHandle::Corner(1), vec2(x1, y0)),
        (TransformHandle::Corner(2), vec2(x1, y1)),
        (TransformHandle::Corner(3), vec2(x0, y1)),
        (TransformHandle::Edge(0), vec2(cx, y0)),
        (TransformHandle::Edge(1), vec2(x1, cy)),
        (TransformHandle::Edge(2), vec2(cx, y1)),
        (TransformHandle::Edge(3), vec2(x0, cy)),
        (TransformHandle::Rotate, vec2(cx, y0 - rotate_offset)),
    ]
}

/// Poignée sous le point (rayon `r` pt), sinon déplacement si dans la boîte.
pub fn hit_handle(b: &Rect, p: Vec2, r: f32, rotate_offset: f32) -> Option<TransformHandle> {
    transform_handles(b, rotate_offset).into_iter().find(|(_, q)| q.distance(p) <= r).map(|(h, _)| h).or_else(|| b.contains(p).then_some(TransformHandle::Move))
}

/// Transformation produite par le glisser d'une poignée de `from` à `to`.
/// `keep_aspect` : coins proportionnels ; `snap15` : rotation par pas de 15° (sinon 1°).
pub fn drag_transform(handle: TransformHandle, b: &Rect, from: Vec2, to: Vec2, keep_aspect: bool, snap15: bool) -> Affine {
    let c = vec2((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
    match handle {
        TransformHandle::Move => Affine::translate(to - from),
        TransformHandle::Rotate => {
            let a0 = (from - c).y.atan2((from - c).x);
            let a1 = (to - c).y.atan2((to - c).x);
            let step = if snap15 { 15f32.to_radians() } else { 1f32.to_radians() };
            let ang = ((a1 - a0) / step).round() * step;
            Affine::around(c, &Affine::rotate(ang))
        }
        TransformHandle::Corner(k) | TransformHandle::Edge(k) => {
            let is_corner = matches!(handle, TransformHandle::Corner(_));
            // Point fixe opposé.
            let fixed = if is_corner {
                [b.max, vec2(b.min.x, b.max.y), b.min, vec2(b.max.x, b.min.y)][k as usize % 4]
            } else {
                [vec2(c.x, b.max.y), vec2(b.min.x, c.y), vec2(c.x, b.min.y), vec2(b.max.x, c.y)][k as usize % 4]
            };
            let moving0 = from - fixed;
            let moving1 = to - fixed;
            let mut sx = if moving0.x.abs() > 1e-3 { moving1.x / moving0.x } else { 1.0 };
            let mut sy = if moving0.y.abs() > 1e-3 { moving1.y / moving0.y } else { 1.0 };
            if !is_corner {
                if k % 2 == 0 {
                    sx = 1.0;
                } else {
                    sy = 1.0;
                }
            } else if keep_aspect {
                let s = sx.abs().max(sy.abs());
                sx = s * if sx < 0.0 { -1.0 } else { 1.0 };
                sy = s * if sy < 0.0 { -1.0 } else { 1.0 };
            }
            Affine::around(fixed, &Affine::scale(sx, sy))
        }
    }
}

/// Applique une transformation à un placement (origine, rotation, échelle) du modèle :
/// P' = M · (origine + R(rot)·S·x). Renvoie `None` si le résultat n'est pas représentable
/// (cisaillement : rotation puis échelle non uniforme).
pub fn transform_placement(m: &Affine, origin: Vec2, rotation: f32, sx: f32, sy: f32) -> Option<(Vec2, f32, f32, f32)> {
    Affine::from_placement(origin, rotation, sx, sy).then(m).decompose()
}

/// Alignements de la barre de sélection (≥ 2 objets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Top,
    Right,
    Bottom,
    HorizontalCenter,
    VerticalCenter,
}

/// Décalage de chaque boîte pour l'alignement demandé (sur la boîte d'ensemble).
pub fn align(boxes: &[Rect], mode: Align) -> Vec<Vec2> {
    let mut all = Rect::EMPTY;
    for b in boxes {
        all = all.union(b);
    }
    let (cx, cy) = ((all.min.x + all.max.x) * 0.5, (all.min.y + all.max.y) * 0.5);
    boxes
        .iter()
        .map(|b| match mode {
            Align::Left => vec2(all.min.x - b.min.x, 0.0),
            Align::Right => vec2(all.max.x - b.max.x, 0.0),
            Align::Top => vec2(0.0, all.min.y - b.min.y),
            Align::Bottom => vec2(0.0, all.max.y - b.max.y),
            Align::HorizontalCenter => vec2(cx - (b.min.x + b.max.x) * 0.5, 0.0),
            Align::VerticalCenter => vec2(0.0, cy - (b.min.y + b.max.y) * 0.5),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<Selectable<u32>> {
        vec![
            Selectable { id: 1, geometry: HitGeometry::Polyline { points: vec![vec2(0.0, 0.0), vec2(100.0, 0.0)], radius: 1.0, closed: false }, bounds: Rect::new(0.0, -1.0, 100.0, 1.0), locked: false, z: 1 },
            Selectable { id: 2, geometry: HitGeometry::Polygon { points: vec![vec2(200.0, 0.0), vec2(260.0, 0.0), vec2(260.0, 60.0), vec2(200.0, 60.0)], border: 4.0, filled: true }, bounds: Rect::new(198.0, -2.0, 262.0, 62.0), locked: false, z: 2 },
            Selectable { id: 3, geometry: HitGeometry::Box { rect: Rect::new(0.0, 100.0, 100.0, 150.0), rotation: 0.3 }, bounds: Rect::new(-10.0, 80.0, 110.0, 170.0), locked: true, z: 3 },
        ]
    }

    #[test]
    fn picking_and_selection() {
        let it = items();
        assert_eq!(pick(&it, vec2(50.0, 0.5), 0.0), Some(1));
        assert_eq!(pick(&it, vec2(50.0, 4.0), ink_hit_tolerance(2.0, 1.0, 10.0)), Some(1));
        assert_eq!(pick(&it, vec2(230.0, 30.0), 0.0), Some(2));
        assert_eq!(pick(&it, vec2(50.0, 125.0), 0.0), Some(3));
        // Rectangle qui coupe la ligne et la forme ; la boîte verrouillée n'est jamais prise.
        assert_eq!(rect_select(&it, &Rect::new(90.0, -5.0, 210.0, 200.0)), vec![1, 2]);
        let lasso = vec![vec2(-5.0, -5.0), vec2(40.0, -5.0), vec2(40.0, 5.0), vec2(-5.0, 5.0)];
        assert_eq!(lasso_select(&it, &lasso), vec![1]);
    }

    #[test]
    fn transforms() {
        let b = Rect::new(0.0, 0.0, 100.0, 50.0);
        let m = drag_transform(TransformHandle::Corner(2), &b, vec2(100.0, 50.0), vec2(200.0, 100.0), true, false);
        assert!((m.apply(vec2(100.0, 50.0)) - vec2(200.0, 100.0)).length() < 1e-3);
        assert!((m.apply(Vec2::ZERO)).length() < 1e-3);
        let r = drag_transform(TransformHandle::Rotate, &b, vec2(50.0, -30.0), vec2(120.0, 25.0), false, true);
        let (_, rot, _, _) = r.decompose().unwrap();
        assert!((rot.to_degrees() / 15.0 - (rot.to_degrees() / 15.0).round()).abs() < 1e-3);
        let (o, rot2, sx, _) = transform_placement(&Affine::translate(vec2(5.0, 5.0)), vec2(10.0, 10.0), 0.2, 1.0, 1.0).unwrap();
        assert!((o - vec2(15.0, 15.0)).length() < 1e-4 && (rot2 - 0.2).abs() < 1e-5 && (sx - 1.0).abs() < 1e-5);
        let offs = align(&[Rect::new(0.0, 0.0, 10.0, 10.0), Rect::new(30.0, 5.0, 50.0, 25.0)], Align::Right);
        assert_eq!(offs, vec![vec2(40.0, 0.0), vec2(0.0, 0.0)]);
    }
}
