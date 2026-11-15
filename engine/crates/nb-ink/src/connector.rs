//! Connecteurs : extrémités (cardinales, fractionnelles, libres), routage orthogonal / courbe /
//! droit avec coudes, extrémités décoratives, position du libellé. Le routage est recalculé à
//! partir des boîtes **actuelles** des entités reliées : il suit les objets déplacés.

use crate::geom::{vec2, Rect, Vec2};
use nb_model::ids::EntityId;
use nb_model::values::{Bend, BendPin, Cap, ConnectorPath, Endpoint, Side};

/// Distance de sortie perpendiculaire au bord avant le premier coude (pt).
pub const EXIT_MARGIN: f32 = 16.0;

/// Extrémité résolue : point et direction de sortie (normale au bord) si attachée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub at: Vec2,
    pub dir: Option<Vec2>,
}

fn side_point(r: &Rect, side: Side) -> (Vec2, Vec2) {
    let c = vec2((r.min.x + r.max.x) * 0.5, (r.min.y + r.max.y) * 0.5);
    match side {
        Side::Top => (vec2(c.x, r.min.y), vec2(0.0, -1.0)),
        Side::Bottom => (vec2(c.x, r.max.y), vec2(0.0, 1.0)),
        Side::Left => (vec2(r.min.x, c.y), vec2(-1.0, 0.0)),
        Side::Right | Side::Auto => (vec2(r.max.x, c.y), vec2(1.0, 0.0)),
    }
}

/// Côté le plus proche de la direction vers `toward` (ancrage `Auto`).
pub fn auto_side(r: &Rect, toward: Vec2) -> Side {
    let c = vec2((r.min.x + r.max.x) * 0.5, (r.min.y + r.max.y) * 0.5);
    let d = toward - c;
    // Normalisé par la taille de la boîte pour choisir le côté réellement en face.
    let nx = d.x / (r.width() * 0.5).max(1e-3);
    let ny = d.y / (r.height() * 0.5).max(1e-3);
    if nx.abs() >= ny.abs() {
        if nx >= 0.0 {
            Side::Right
        } else {
            Side::Left
        }
    } else if ny >= 0.0 {
        Side::Bottom
    } else {
        Side::Top
    }
}

fn center_hint(ep: &Endpoint, bounds: &dyn Fn(EntityId) -> Option<Rect>) -> Option<Vec2> {
    match ep {
        Endpoint::Free { at, .. } => Some(vec2(at.x, at.y)),
        Endpoint::Attached { entity, .. } | Endpoint::Fractional { entity, .. } => {
            bounds(*entity).map(|r| vec2((r.min.x + r.max.x) * 0.5, (r.min.y + r.max.y) * 0.5))
        }
    }
}

/// Résout une extrémité ; `other` = centre de l'autre extrémité (pour `Auto`).
pub fn resolve(ep: &Endpoint, other: Vec2, bounds: &dyn Fn(EntityId) -> Option<Rect>) -> Option<Anchor> {
    match ep {
        Endpoint::Free { at, .. } => Some(Anchor { at: vec2(at.x, at.y), dir: None }),
        Endpoint::Attached { entity, side } => {
            let r = bounds(*entity)?;
            let s = if *side == Side::Auto { auto_side(&r, other) } else { *side };
            let (p, d) = side_point(&r, s);
            Some(Anchor { at: p, dir: Some(d) })
        }
        Endpoint::Fractional { entity, at } => {
            let r = bounds(*entity)?;
            let p = vec2(r.min.x + at.x * r.width(), r.min.y + at.y * r.height());
            // Direction : vers le bord le plus proche.
            let dl = [p.x - r.min.x, r.max.x - p.x, p.y - r.min.y, r.max.y - p.y];
            let i = (0..4).min_by(|a, b| dl[*a].total_cmp(&dl[*b])).unwrap();
            let d = [vec2(-1.0, 0.0), vec2(1.0, 0.0), vec2(0.0, -1.0), vec2(0.0, 1.0)][i];
            Some(Anchor { at: p, dir: Some(d) })
        }
    }
}

/// Route d'un connecteur (polyligne, page).
pub fn route(style: ConnectorPath, start: &Endpoint, end: &Endpoint, bends: &[Bend], bounds: &dyn Fn(EntityId) -> Option<Rect>) -> Option<Vec<Vec2>> {
    let hs = center_hint(start, bounds)?;
    let he = center_hint(end, bounds)?;
    let a = resolve(start, he, bounds)?;
    let b = resolve(end, hs, bounds)?;
    Some(match style {
        ConnectorPath::Straight => vec![a.at, b.at],
        ConnectorPath::Curved => curved(a, b),
        ConnectorPath::Orthogonal => orthogonal(a, b, bends),
    })
}

fn curved(a: Anchor, b: Anchor) -> Vec<Vec2> {
    let dist = a.at.distance(b.at);
    let k = (dist * 0.45).max(EXIT_MARGIN);
    let ta = a.dir.unwrap_or((b.at - a.at).normalize_or(vec2(1.0, 0.0)));
    let tb = b.dir.unwrap_or((a.at - b.at).normalize_or(vec2(-1.0, 0.0)));
    let (c1, c2) = (a.at + ta * k, b.at + tb * k);
    let n = 48;
    (0..=n).map(|i| crate::outline::bezier3(a.at, c1, c2, b.at, i as f32 / n as f32)).collect()
}

fn orthogonal(a: Anchor, b: Anchor, bends: &[Bend]) -> Vec<Vec2> {
    let da = a.dir.unwrap_or_else(|| dominant(b.at - a.at));
    let db = b.dir.unwrap_or_else(|| dominant(a.at - b.at));
    let pa = a.at + da * EXIT_MARGIN;
    let pb = b.at + db * EXIT_MARGIN;
    let horizontal_a = da.x != 0.0;
    let horizontal_b = db.x != 0.0;
    let mut pts = vec![a.at, pa];
    let bend_x = bends.iter().find(|b| b.pin == BendPin::X).map(|b| b.offset);
    let bend_y = bends.iter().find(|b| b.pin == BendPin::Y).map(|b| b.offset);
    match (horizontal_a, horizontal_b) {
        (true, true) => {
            let x = bend_x.unwrap_or((pa.x + pb.x) * 0.5);
            pts.push(vec2(x, pa.y));
            pts.push(vec2(x, pb.y));
        }
        (false, false) => {
            let y = bend_y.unwrap_or((pa.y + pb.y) * 0.5);
            pts.push(vec2(pa.x, y));
            pts.push(vec2(pb.x, y));
        }
        (true, false) => pts.push(vec2(pb.x, pa.y)),
        (false, true) => pts.push(vec2(pa.x, pb.y)),
    }
    pts.push(pb);
    pts.push(b.at);
    simplify_orthogonal(pts)
}

fn dominant(d: Vec2) -> Vec2 {
    if d.x.abs() >= d.y.abs() {
        vec2(d.x.signum(), 0.0)
    } else {
        vec2(0.0, d.y.signum())
    }
}

/// Retire les points en double et les points alignés.
pub fn simplify_orthogonal(pts: Vec<Vec2>) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(pts.len());
    for p in pts {
        if out.last().is_some_and(|l: &Vec2| l.distance(p) < 1e-3) {
            continue;
        }
        if out.len() >= 2 {
            let a = out[out.len() - 2];
            let b = out[out.len() - 1];
            if (b - a).cross(p - b).abs() < 1e-3 && (b - a).dot(p - b) >= 0.0 {
                out.pop();
            }
        }
        out.push(p);
    }
    out
}

/// Point du libellé à la fraction `t` (0..1) de la longueur de la route (défaut 0,5).
pub fn label_point(route: &[Vec2], t: Option<f32>) -> Vec2 {
    let total: f32 = route.windows(2).map(|w| w[0].distance(w[1])).sum();
    let target = total * t.unwrap_or(0.5).clamp(0.0, 1.0);
    let mut acc = 0.0;
    for w in route.windows(2) {
        let d = w[0].distance(w[1]);
        if acc + d >= target {
            return w[0].lerp(w[1], if d > 0.0 { (target - acc) / d } else { 0.0 });
        }
        acc += d;
    }
    route.last().copied().unwrap_or_default()
}

/// Géométrie d'une extrémité décorative : contour fermé, rempli ou non. `dir` = direction
/// d'arrivée (vers la pointe). La route doit être raccourcie de `setback` pour que le trait
/// ne dépasse pas la pointe.
#[derive(Clone, Debug, PartialEq)]
pub struct CapGeometry {
    pub polygon: Vec<Vec2>,
    pub filled: bool,
    /// Pointe ouverte (« flèche ») : polyligne sans fermeture.
    pub open: bool,
    pub setback: f32,
}

pub fn cap_geometry(cap: Cap, tip: Vec2, dir: Vec2, width: f32) -> Option<CapGeometry> {
    let d = dir.normalize_or(vec2(1.0, 0.0));
    let n = d.perp();
    let len = (width * 3.0).max(9.0);
    let half = len * 0.55;
    let base = tip - d * len;
    Some(match cap {
        Cap::None => return None,
        Cap::FilledTriangle | Cap::Triangle => CapGeometry {
            polygon: vec![tip, base + n * half, base - n * half],
            filled: cap == Cap::FilledTriangle,
            open: false,
            setback: if cap == Cap::FilledTriangle { len * 0.9 } else { len },
        },
        Cap::Arrow => CapGeometry { polygon: vec![base + n * half, tip, base - n * half], filled: false, open: true, setback: width * 0.5 },
        Cap::Diamond | Cap::FilledDiamond => {
            let mid = tip - d * (len * 0.5);
            CapGeometry {
                polygon: vec![tip, mid + n * (half * 0.8), tip - d * len, mid - n * (half * 0.8)],
                filled: cap == Cap::FilledDiamond,
                open: false,
                setback: len,
            }
        }
        Cap::Oval | Cap::FilledOval => {
            let r = len * 0.35;
            let c = tip - d * r;
            let poly = (0..24).map(|i| c + Vec2 { x: r, y: 0.0 }.rotate(i as f32 / 24.0 * core::f32::consts::TAU)).collect();
            CapGeometry { polygon: poly, filled: cap == Cap::FilledOval, open: false, setback: 2.0 * r }
        }
    })
}

/// Raccourcit le début et la fin d'une route.
pub fn trim(route: &[Vec2], start: f32, end: f32) -> Vec<Vec2> {
    let total: f32 = route.windows(2).map(|w| w[0].distance(w[1])).sum();
    if total <= start + end + 1e-3 {
        return route.to_vec();
    }
    let pts: Vec<crate::stroke::StrokePoint> = route.iter().map(|p| crate::stroke::StrokePoint::new(*p, 1.0)).collect();
    crate::outline::sub_run(&pts, start, total - end).into_iter().map(|p| p.pos).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_model::ids::{OpId, SiteId};
    use nb_model::values::Point;

    fn id(n: u32) -> EntityId {
        OpId { counter: n, site: SiteId(1) }
    }

    #[test]
    fn orthogonal_follows_moved_entity() {
        let boxes = std::cell::RefCell::new(vec![(id(1), Rect::new(0.0, 0.0, 50.0, 30.0)), (id(2), Rect::new(200.0, 100.0, 260.0, 140.0))]);
        let bounds = |e: EntityId| boxes.borrow().iter().find(|(i, _)| *i == e).map(|(_, r)| *r);
        let s = Endpoint::Attached { entity: id(1), side: Side::Auto };
        let e = Endpoint::Attached { entity: id(2), side: Side::Auto };
        let r = route(ConnectorPath::Orthogonal, &s, &e, &[], &bounds).unwrap();
        assert_eq!(r[0], vec2(50.0, 15.0));
        assert_eq!(*r.last().unwrap(), vec2(200.0, 120.0));
        assert!(r.windows(2).all(|w| w[0].x == w[1].x || w[0].y == w[1].y), "{r:?}");
        // On déplace la 2e boîte sous la 1re : sortie par le bas, entrée par le haut.
        boxes.borrow_mut()[1].1 = Rect::new(0.0, 200.0, 50.0, 240.0);
        let r2 = route(ConnectorPath::Orthogonal, &s, &e, &[], &bounds).unwrap();
        assert_eq!(r2[0], vec2(25.0, 30.0));
        assert_eq!(*r2.last().unwrap(), vec2(25.0, 200.0));
        // Coude imposé.
        let r3 = route(ConnectorPath::Orthogonal, &s, &Endpoint::Free { page: Default::default(), at: Point::new(300.0, 15.0) }, &[Bend { pin: BendPin::X, offset: 120.0 }], &bounds).unwrap();
        assert!(r3.iter().any(|p| (p.x - 120.0).abs() < 1e-3) || r3.len() == 2, "{r3:?}");
        let lp = label_point(&[vec2(0.0, 0.0), vec2(10.0, 0.0), vec2(10.0, 10.0)], None);
        assert_eq!(lp, vec2(10.0, 0.0));
    }

    #[test]
    fn caps() {
        let c = cap_geometry(Cap::FilledTriangle, vec2(10.0, 0.0), vec2(1.0, 0.0), 4.0).unwrap();
        assert!(c.filled && c.polygon[0] == vec2(10.0, 0.0));
        assert!(cap_geometry(Cap::None, Vec2::ZERO, vec2(1.0, 0.0), 4.0).is_none());
        let t = trim(&[vec2(0.0, 0.0), vec2(100.0, 0.0)], 0.0, 12.0);
        assert!((t.last().unwrap().x - 88.0).abs() < 1e-3);
    }
}
