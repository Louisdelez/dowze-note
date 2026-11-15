//! Génération du contour d'un trait : polygone à largeur variable, bouts et jointures ronds,
//! plume elliptique orientée pour la calligraphie, tirets et points.
//!
//! Le résultat est un ensemble de contours fermés, tous orientés dans le même sens, à remplir
//! avec la règle **non nulle** (nonzero) : les chevauchements d'un même trait ne se cumulent pas
//! et un translucide (surligneur) reste uniforme.
//!
//! Étapes :
//! 1. rééchantillonnage de la ligne centrale en Catmull-Rom centripète (pas `outline_spacing`) ;
//! 2. découpe en tirets / points selon le style ;
//! 3. segments serrés (coins vifs, petites boucles, plume plate parallèle au trait) : enveloppe
//!    convexe exacte de deux plumes consécutives ;
//! 4. décalage de chaque côté par la fonction de support de la plume (cercle ou ellipse),
//!    jointures rondes côté extérieur, repli intérieur supprimé ;
//! 5. demi-plumes aux deux extrémités.

use crate::constants::InkConstants;
use crate::geom::{vec2, Vec2};
use crate::stroke::StrokePoint;
use crate::tool::{Brush, PenKind, StrokeStyle};
use core::f32::consts::PI;

/// Sommet de contour avec l'opacité interpolée du point de la ligne centrale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutlineVertex {
    pub pos: Vec2,
    pub opacity: f32,
}

/// Contours fermés, tous de même orientation. Le trait est leur **union** : soit par la règle
/// non nulle (une seule tessellation), soit au GPU (chaque morceau dessiné à part, union par
/// test de profondeur), ce que fait `nb-render`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    pub contours: Vec<Vec<OutlineVertex>>,
    /// `convex[i]` : le contour `i` est convexe (point, enveloppe) → triangulation en éventail.
    pub convex: Vec<bool>,
}

impl Outline {
    pub fn push(&mut self, contour: Vec<OutlineVertex>, convex: bool) {
        self.contours.push(contour);
        self.convex.push(convex);
    }
    pub fn vertex_count(&self) -> usize {
        self.contours.iter().map(Vec::len).sum()
    }
}

/// Forme de la plume : ellipse de demi-grand axe `w/2` et de rapport `ratio` (1 = disque),
/// orientée selon `angle`.
#[derive(Clone, Copy, Debug)]
struct NibShape {
    u: Vec2,
    v: Vec2,
    ratio: f32,
}

impl NibShape {
    fn round() -> Self {
        Self { u: vec2(1.0, 0.0), v: vec2(0.0, 1.0), ratio: 1.0 }
    }
    fn ellipse(angle: f32, ratio: f32) -> Self {
        let u = vec2(angle.cos(), angle.sin());
        Self { u, v: vec2(-u.y, u.x), ratio }
    }
    /// Point de support de la plume (rayon `r` = demi-largeur) dans la direction normale `n`.
    #[inline]
    fn support(&self, n: Vec2, r: f32) -> Vec2 {
        if self.ratio >= 0.999 {
            return n * r;
        }
        let a = r;
        let b = r * self.ratio;
        let nu = n.dot(self.u);
        let nv = n.dot(self.v);
        let h = (a * a * nu * nu + b * b * nv * nv).sqrt().max(1e-9);
        (self.u * (a * a * nu) + self.v * (b * b * nv)) * (1.0 / h)
    }
    /// Paramètre φ du point de l'ellipse dont la normale extérieure est `n`.
    #[inline]
    fn phi_of_normal(&self, n: Vec2) -> f32 {
        (self.ratio * n.dot(self.v)).atan2(n.dot(self.u))
    }
    #[inline]
    fn point_at(&self, phi: f32, r: f32) -> Vec2 {
        self.u * (r * phi.cos()) + self.v * (r * self.ratio * phi.sin())
    }
    /// Rayon de courbure du bord de la plume au point de support de normale `n`.
    fn curvature_radius(&self, n: Vec2, r: f32) -> f32 {
        if self.ratio >= 0.999 {
            return r;
        }
        let a = r;
        let b = r * self.ratio;
        let h = (a * a * n.dot(self.u).powi(2) + b * b * n.dot(self.v).powi(2)).sqrt().max(1e-6);
        (a * b) * (a * b) / (h * h * h)
    }
    #[inline]
    fn normal_at(&self, phi: f32) -> Vec2 {
        (self.u * phi.cos() + self.v * (phi.sin() / self.ratio.max(1e-3))).normalize_or(self.u)
    }
}

fn arc_segments(r: f32, sweep: f32, tol: f32) -> usize {
    if r <= tol {
        return 2;
    }
    let step = 2.0 * (1.0 - tol / r).clamp(-1.0, 1.0).acos();
    ((sweep / step.max(0.02)).ceil() as usize).clamp(2, 64)
}

/// Rééchantillonne la ligne centrale, pas maximal `spacing`. Points horodatés : cubiques de
/// Hermite pondérées par le temps (construction de référence, contrôles à 0,333) ; sinon
/// (points décodés, déjà denses) : Catmull-Rom centripète.
pub fn resample(points: &[StrokePoint], spacing: f32) -> Vec<StrokePoint> {
    resample_with(points, spacing, 0.333)
}

/// Comme [`resample`], avec la fraction de tangente des points de contrôle de Hermite.
pub fn resample_with(points: &[StrokePoint], spacing: f32, hermite_k: f32) -> Vec<StrokePoint> {
    // Supprime les doublons.
    let mut pts: Vec<StrokePoint> = Vec::with_capacity(points.len());
    for p in points {
        if pts.last().is_none_or(|l: &StrokePoint| l.pos.distance(p.pos) > 1e-3) {
            pts.push(*p);
        } else if let Some(l) = pts.last_mut() {
            // Même position : garde l'attribut le plus récent (largeur finale).
            l.width = p.width;
            l.opacity = p.opacity;
        }
    }
    let n = pts.len();
    if n < 3 {
        if n == 2 {
            let len = pts[0].pos.distance(pts[1].pos);
            let k = ((len / spacing).ceil() as usize).max(1);
            return (0..=k).map(|i| pts[0].lerp(&pts[1], i as f32 / k as f32)).collect();
        }
        return pts;
    }
    let timed = pts.windows(2).all(|w| w[1].t > w[0].t);
    let mut out = Vec::with_capacity(n * 2);
    out.push(pts[0]);
    for i in 0..n - 1 {
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let len = p1.pos.distance(p2.pos);
        let k = ((len / spacing).ceil() as usize).clamp(1, 512);
        let ctrl = if timed { Some(hermite_controls(&pts, i, hermite_k)) } else { None };
        let p0 = if i == 0 { p1.pos * 2.0 - p2.pos } else { pts[i - 1].pos };
        let p3 = if i + 2 < n { pts[i + 2].pos } else { p2.pos * 2.0 - p1.pos };
        for j in 1..=k {
            let t = j as f32 / k as f32;
            let mut q = p1.lerp(&p2, t);
            if j < k {
                q.pos = match ctrl {
                    Some((c1, c2)) => bezier3(p1.pos, c1, c2, p2.pos, t),
                    None => centripetal(p0, p1.pos, p2.pos, p3, t),
                };
            }
            out.push(q);
        }
    }
    out
}

/// Points de contrôle de la cubique de Hermite du segment `i → i+1` (pipeline-traits §3.2) :
/// tangente en P1 = (P2 − P0)·(t2 − t1)/(t2 − t0), en P2 = (P3 − P1)·(t2 − t1)/(t3 − t1) ;
/// aux extrémités, simple différence avec le voisin ; contrôles à `k` de la tangente.
pub fn hermite_controls(pts: &[StrokePoint], i: usize, k: f32) -> (Vec2, Vec2) {
    let n = pts.len();
    let (p1, p2) = (pts[i], pts[i + 1]);
    let dt = ((p2.t - p1.t) as f32).max(0.001);
    let t1 = if i > 0 {
        let p0 = pts[i - 1];
        (p2.pos - p0.pos) * (dt / ((p2.t - p0.t) as f32).max(0.001))
    } else {
        p2.pos - p1.pos
    };
    let t2 = if i + 2 < n {
        let p3 = pts[i + 2];
        (p3.pos - p1.pos) * (dt / ((p3.t - p1.t) as f32).max(0.001))
    } else {
        p2.pos - p1.pos
    };
    // Garde-fous de référence : tangente démesurée ou nulle → droite.
    let ok = |v: Vec2| (1e-5..=1000.0).contains(&v.length());
    if !ok(t1) || !ok(t2) {
        return (p1.pos.lerp(p2.pos, 1.0 / 3.0), p1.pos.lerp(p2.pos, 2.0 / 3.0));
    }
    (p1.pos + t1 * k, p2.pos - t2 * k)
}

#[inline]
pub(crate) fn bezier3(a: Vec2, b: Vec2, c: Vec2, d: Vec2, t: f32) -> Vec2 {
    let mt = 1.0 - t;
    a * (mt * mt * mt) + b * (3.0 * mt * mt * t) + c * (3.0 * mt * t * t) + d * (t * t * t)
}

/// Catmull-Rom centripète (α = 0,5) entre p1 et p2, paramètre local t ∈ [0, 1].
fn centripetal(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let kt = |a: Vec2, b: Vec2| a.distance(b).sqrt().max(1e-4);
    let t0 = 0.0;
    let t1 = t0 + kt(p0, p1);
    let t2 = t1 + kt(p1, p2);
    let t3 = t2 + kt(p2, p3);
    let t = t1 + (t2 - t1) * t;
    let a1 = p0 * ((t1 - t) / (t1 - t0)) + p1 * ((t - t0) / (t1 - t0));
    let a2 = p1 * ((t2 - t) / (t2 - t1)) + p2 * ((t - t1) / (t2 - t1));
    let a3 = p2 * ((t3 - t) / (t3 - t2)) + p3 * ((t - t2) / (t3 - t2));
    let b1 = a1 * ((t2 - t) / (t2 - t0)) + a2 * ((t - t0) / (t2 - t0));
    let b2 = a2 * ((t3 - t) / (t3 - t1)) + a3 * ((t - t1) / (t3 - t1));
    b1 * ((t2 - t) / (t2 - t1)) + b2 * ((t - t1) / (t2 - t1))
}

fn nib_for(brush: &Brush, c: &InkConstants) -> NibShape {
    match (brush.kind(), brush.nib) {
        (PenKind::Calligraphy, Some(nib)) => {
            NibShape::ellipse(nib.angle, (1.0 - nib.flatness).max(c.calligraphy_min_minor_ratio))
        }
        _ => NibShape::round(),
    }
}

/// Contour complet d'un trait selon son pinceau.
pub fn stroke_outline(points: &[StrokePoint], brush: &Brush, c: &InkConstants) -> Outline {
    let mut out = Outline::default();
    if points.is_empty() {
        return out;
    }
    let nib = nib_for(brush, c);
    let mut pts = resample_with(points, c.outline_spacing, c.hermite_control);
    if matches!(brush.style, StrokeStyle::Dash | StrokeStyle::Dots) && brush.kind() != PenKind::Laser {
        // Tirets et points : largeur uniforme, multiplicateurs ignorés [O] §4.
        for p in &mut pts {
            p.width = brush.width;
        }
    }
    let total: f32 = pts.windows(2).map(|w| w[0].pos.distance(w[1].pos)).sum();
    if pts.len() < 2 || total < 0.01 {
        out.push(dot_contour(&pts[0], &nib, c), true);
        return out;
    }
    let (on, _) = brush.dash_pattern(c);
    let period = brush.effective_dash_period(c);
    match brush.style {
        StrokeStyle::Dots if brush.kind() != PenKind::Laser => {
            let mut s = (-brush.dash_phase).rem_euclid(period);
            while s <= total + 1e-3 {
                let p = point_at_arclen(&pts, s);
                out.push(dot_contour(&p, &nib, c), true);
                s += period;
            }
        }
        StrokeStyle::Dash if brush.kind() != PenKind::Laser => {
            // Tirets : 2w plein, 1w vide, bouts carrés [O] §4.
            let mut s0 = -brush.dash_phase.rem_euclid(period);
            while s0 < total {
                let a = s0.max(0.0);
                let b = (s0 + on).min(total);
                if b - a > 1e-3 {
                    let run = sub_run(&pts, a, b);
                    solid_outline(&run, &nib, c, false, &mut out);
                }
                s0 += period;
            }
        }
        _ => {
            solid_outline(&pts, &nib, c, true, &mut out);
        }
    }
    out
}

/// Point interpolé à l'abscisse curviligne `s`.
pub fn point_at_arclen(pts: &[StrokePoint], s: f32) -> StrokePoint {
    let mut acc = 0.0;
    for w in pts.windows(2) {
        let d = w[0].pos.distance(w[1].pos);
        if acc + d >= s {
            let t = if d > 0.0 { (s - acc) / d } else { 0.0 };
            return w[0].lerp(&w[1], t.clamp(0.0, 1.0));
        }
        acc += d;
    }
    *pts.last().unwrap()
}

/// Sous-suite de points entre les abscisses `a` et `b`.
pub fn sub_run(pts: &[StrokePoint], a: f32, b: f32) -> Vec<StrokePoint> {
    let mut out = vec![point_at_arclen(pts, a)];
    let mut acc = 0.0;
    for w in pts.windows(2) {
        acc += w[0].pos.distance(w[1].pos);
        if acc > a && acc < b {
            out.push(w[1]);
        }
        if acc >= b {
            break;
        }
    }
    out.push(point_at_arclen(pts, b));
    out
}

/// Contour d'un morceau continu : les segments « serrés » (rayon de courbure du chemin plus
/// petit que celui du bord de la plume — coins vifs, petites boucles, plume plate parallèle au
/// trait) deviennent l'enveloppe convexe exacte de deux plumes consécutives ; le reste est
/// décalé normalement. L'union (règle non nulle) est la somme de Minkowski chemin ⊕ plume.
fn solid_outline(pts: &[StrokePoint], nib: &NibShape, c: &InkConstants, round: bool, out: &mut Outline) {
    let n = pts.len();
    if n < 3 {
        run_outline(pts, nib, c, round, out);
        return;
    }
    let dir = |i: usize| (pts[i + 1].pos - pts[i].pos).normalize_or(Vec2::ZERO);
    let mut tight_pt = vec![false; n];
    for i in 1..n - 1 {
        let (a, b) = (dir(i - 1), dir(i));
        let theta = a.dot(b).clamp(-1.0, 1.0).acos();
        if theta < 1e-4 {
            continue;
        }
        let ds = 0.5 * (pts[i].pos.distance(pts[i - 1].pos) + pts[i].pos.distance(pts[i + 1].pos));
        let radius = ds / theta;
        let rho = nib.curvature_radius(b.perp(), pts[i].width * 0.5).max(nib.curvature_radius(a.perp(), pts[i].width * 0.5));
        tight_pt[i] = radius < rho * 1.3;
    }
    let mut start = 0;
    for i in 0..n - 1 {
        if tight_pt[i] || tight_pt[i + 1] {
            if i > start {
                run_outline(&pts[start..=i], nib, c, round, out);
            }
            out.push(hull_contour(&pts[i], &pts[i + 1], nib, c), true);
            start = i + 1;
        }
    }
    if start < n - 1 {
        run_outline(&pts[start..], nib, c, round, out);
    }
}

/// Enveloppe convexe exacte de deux plumes, orientation positive. Calcul analytique : dans
/// le repère où la plume est un disque (affinité le long du petit axe), l'enveloppe de deux
/// disques est faite de deux arcs reliés par les tangentes extérieures.
fn hull_contour(p: &StrokePoint, q: &StrokePoint, nib: &NibShape, c: &InkConstants) -> Vec<OutlineVertex> {
    let ratio = nib.ratio.max(1e-3);
    let to = |w: Vec2| nib.u * w.dot(nib.u) + nib.v * (w.dot(nib.v) / ratio);
    let from = |w: Vec2| nib.u * w.dot(nib.u) + nib.v * (w.dot(nib.v) * ratio);
    let (c0, c1) = (to(p.pos), to(q.pos));
    let (r0, r1) = ((p.width * 0.5).max(0.02), (q.width * 0.5).max(0.02));
    let d = c1 - c0;
    let len = d.length();
    if len <= (r1 - r0).abs() + 1e-5 {
        return dot_contour(if r0 >= r1 { p } else { q }, nib, c);
    }
    let phi = d.y.atan2(d.x);
    let theta = ((r0 - r1) / len).clamp(-1.0, 1.0).acos();
    let mut out = Vec::with_capacity(64);
    let mut arc = |center: Vec2, r: f32, a0: f32, a1: f32, opacity: f32| {
        let n = arc_segments(r, a1 - a0, c.tolerance(r * 2.0)).max(2);
        for k in 0..=n {
            let a = a0 + (a1 - a0) * k as f32 / n as f32;
            out.push(OutlineVertex { pos: from(center + vec2(a.cos(), a.sin()) * r), opacity });
        }
    };
    arc(c1, r1, phi - theta, phi + theta, q.opacity);
    arc(c0, r0, phi + theta, phi + 2.0 * PI - theta, p.opacity);
    out
}

fn dot_contour(p: &StrokePoint, nib: &NibShape, c: &InkConstants) -> Vec<OutlineVertex> {
    let r = (p.width * 0.5).max(0.05);
    let n = arc_segments(r, 2.0 * PI, c.tolerance(r * 2.0)).max(8);
    (0..n)
        .map(|i| {
            let phi = i as f32 / n as f32 * 2.0 * PI;
            OutlineVertex { pos: p.pos + nib.point_at(phi, r), opacity: p.opacity }
        })
        .collect()
}

/// Contour d'un morceau continu (sans coin vif).
fn run_outline(run: &[StrokePoint], nib: &NibShape, c: &InkConstants, round: bool, out: &mut Outline) {
    let n = run.len();
    if n < 2 {
        if let Some(p) = run.first() {
            out.push(dot_contour(p, nib, c), true);
        }
        return;
    }
    // Tangentes (moyenne des segments adjacents).
    let mut tangents = Vec::with_capacity(n);
    for i in 0..n {
        let a = run[i.saturating_sub(1)].pos;
        let b = run[(i + 1).min(n - 1)].pos;
        let fallback = tangents.last().copied().unwrap_or(vec2(1.0, 0.0));
        tangents.push((b - a).normalize_or(fallback));
    }
    let mut left: Vec<OutlineVertex> = Vec::with_capacity(n + 16);
    let mut right: Vec<OutlineVertex> = Vec::with_capacity(n + 16);
    let tol = c.tolerance(run[0].width);
    for i in 0..n {
        let p = run[i];
        let r = (p.width * 0.5).max(0.02);
        let d = tangents[i];
        let nl = d.perp();
        if i > 0 {
            // Jointure ronde côté extérieur quand la normale tourne beaucoup entre deux points.
            let dprev = tangents[i - 1];
            let turn = dprev.cross(d); // > 0 : virage vers la droite (repère y vers le bas)
            let ang = dprev.dot(d).clamp(-1.0, 1.0).acos();
            let segs = arc_segments(r, ang, tol);
            if segs > 2 && ang > 0.05 {
                // turn > 0 : l'extérieur est à gauche et la normale tourne dans le sens +.
                let (side, sign) = if turn > 0.0 { (&mut left, 1.0) } else { (&mut right, -1.0) };
                let n0 = dprev.perp() * sign;
                for k in 1..segs {
                    let nk = n0.rotate(sign * ang * k as f32 / segs as f32);
                    push_side(side, p.pos + nib.support(nk, r), d, p.opacity);
                }
            }
        }
        push_side(&mut left, p.pos + nib.support(nl, r), d, p.opacity);
        push_side(&mut right, p.pos + nib.support(-nl, r), d, p.opacity);
    }
    let mut contour = Vec::with_capacity(left.len() + right.len() + 64);
    // Bout de départ : de la droite à la gauche en passant par l'arrière.
    // Bouts carrés (tirets) : on relie directement les deux côtés.
    let p0 = run[0];
    if round {
        cap(&mut contour, p0.pos, (p0.width * 0.5).max(0.02), -tangents[0], nib, tol, p0.opacity);
    }
    contour.extend_from_slice(&left);
    let pn = run[n - 1];
    if round {
        cap(&mut contour, pn.pos, (pn.width * 0.5).max(0.02), tangents[n - 1], nib, tol, pn.opacity);
    }
    contour.extend(right.iter().rev());
    out.push(contour, false);
}

/// Ajoute un point de bord en supprimant les replis (le bord ne doit pas reculer).
#[inline]
fn push_side(side: &mut Vec<OutlineVertex>, q: Vec2, d: Vec2, opacity: f32) {
    if let Some(last) = side.last() {
        if (q - last.pos).dot(d) < -1e-4 {
            return;
        }
    }
    side.push(OutlineVertex { pos: q, opacity });
}

/// Demi-plume tournée vers `outward` (−tangente au départ, +tangente à l'arrivée), parcourue
/// du côté « droit au départ / gauche à l'arrivée » vers l'autre, sans les extrémités.
fn cap(contour: &mut Vec<OutlineVertex>, center: Vec2, r: f32, outward: Vec2, nib: &NibShape, tol: f32, opacity: f32) {
    // Au départ (outward = −d), on va du côté droit (−nl) au côté gauche (+nl) ;
    // à l'arrivée (outward = +d), du côté gauche (+nl) au côté droit (−nl).
    // Dans les deux cas : de la normale outward.perp() vers −outward.perp().
    let from_n = outward.perp();
    let phi_from = nib.phi_of_normal(from_n);
    let mid_dir = nib.normal_at(phi_from + PI * 0.5);
    let dir = if mid_dir.dot(outward) >= 0.0 { 1.0 } else { -1.0 };
    let segs = arc_segments(r, PI, tol).max(4);
    for k in 0..=segs {
        let phi = phi_from + dir * PI * k as f32 / segs as f32;
        contour.push(OutlineVertex { pos: center + nib.point_at(phi, r), opacity });
    }
}

/// Aire signée d'un contour (positive dans l'orientation utilisée ici).
pub fn signed_area(c: &[OutlineVertex]) -> f32 {
    let mut a = 0.0;
    for i in 0..c.len() {
        let p = c[i].pos;
        let q = c[(i + 1) % c.len()].pos;
        a += p.x * q.y - q.x * p.y;
    }
    a * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stroke::StrokePoint;

    fn line(n: usize, w: f32) -> Vec<StrokePoint> {
        (0..n).map(|i| StrokePoint::new(vec2(i as f32 * 2.0, 0.0), w)).collect()
    }

    #[test]
    fn straight_line_area_matches_capsule() {
        let c = InkConstants::default();
        let b = Brush::ballpoint(&c);
        let pts = line(21, 4.0); // longueur 40, rayon 2
        let o = stroke_outline(&pts, &b, &c);
        assert_eq!(o.contours.len(), 1);
        let area = signed_area(&o.contours[0]).abs();
        let expected = 40.0 * 4.0 + PI * 4.0;
        assert!((area - expected).abs() / expected < 0.01, "{area} vs {expected}");
    }

    #[test]
    fn calligraphy_is_thin_along_nib() {
        let c = InkConstants::default();
        let mut b = Brush::calligraphy(&c);
        b.nib.as_mut().unwrap().angle = 0.0; // plume horizontale
        // Trait horizontal → épaisseur = petit axe ; vertical → grand axe.
        let horiz = stroke_outline(&line(21, 6.0), &b, &c);
        let vert_pts: Vec<_> = (0..21).map(|i| StrokePoint::new(vec2(0.0, i as f32 * 2.0), 6.0)).collect();
        let vert = stroke_outline(&vert_pts, &b, &c);
        let a_h = signed_area(&horiz.contours[0]).abs();
        let a_v = signed_area(&vert.contours[0]).abs();
        assert!(a_v > a_h * 3.0, "{a_v} vs {a_h}");
    }

    #[test]
    fn dashes_and_dots() {
        let c = InkConstants::default();
        let pts = line(51, 2.0); // 100 pt
        let o = stroke_outline(&pts, &Brush::dashed(&c), &c);
        // 2w plein / 1w vide, w = 2 → période 6 ; bouts carrés : aire d'un tiret = 4 × 2.
        assert_eq!(Brush::dashed(&c).effective_dash_period(&c), 6.0);
        assert!((o.contours.len() as f32 - 100.0 / 6.0).abs() <= 1.0);
        assert!((signed_area(&o.contours[1]) - 8.0).abs() < 0.05, "{}", signed_area(&o.contours[1]));
        let d = stroke_outline(&pts, &Brush::dotted(&c), &c);
        let period = Brush::dotted(&c).effective_dash_period(&c);
        assert!((period - 4.002).abs() < 1e-4);
        assert!((d.contours.len() as f32 - (100.0 / period + 1.0)).abs() <= 1.0);
    }

    #[test]
    fn sharp_reversal_splits() {
        let c = InkConstants::default();
        let mut pts = line(11, 2.0);
        pts.extend((0..10).rev().map(|i| StrokePoint::new(vec2(i as f32 * 2.0, 0.5), 2.0)));
        let o = stroke_outline(&pts, &Brush::ballpoint(&c), &c);
        assert!(o.contours.len() >= 2);
        for ct in &o.contours {
            assert!(signed_area(ct) > 0.0);
        }
    }

    #[test]
    fn single_point_is_dot() {
        let c = InkConstants::default();
        let o = stroke_outline(&[StrokePoint::new(vec2(5.0, 5.0), 3.0)], &Brush::ballpoint(&c), &c);
        assert_eq!(o.contours.len(), 1);
        let a = signed_area(&o.contours[0]);
        assert!((a - PI * 2.25).abs() < 0.1, "{a}");
    }

    /// Couverture du contour (règle non nulle) comparée à la somme de Minkowski exacte
    /// (union des plumes posées le long du chemin, échantillonnée finement).
    fn minkowski_mismatch(points: &[StrokePoint], brush: &Brush) -> (usize, usize, Vec<Vec2>) {
        let c = InkConstants::default();
        let o = stroke_outline(points, brush, &c);
        let nib = nib_for(brush, &c);
        let dense = resample(points, 0.08);
        let r = crate::stroke::points_bounds(points);
        let winding = |q: Vec2| -> i32 {
            let mut w = 0;
            for ct in &o.contours {
                for i in 0..ct.len() {
                    let a = ct[i].pos;
                    let b = ct[(i + 1) % ct.len()].pos;
                    if a.y <= q.y {
                        if b.y > q.y && (b - a).cross(q - a) > 0.0 {
                            w += 1;
                        }
                    } else if b.y <= q.y && (b - a).cross(q - a) < 0.0 {
                        w -= 1;
                    }
                }
            }
            w
        };
        // Distance « plume » : < 1 dedans.
        let inside = |q: Vec2, margin: f32| -> bool {
            dense.iter().any(|p| {
                let rr = p.width * 0.5 + margin;
                let d = q - p.pos;
                let (a, b) = (rr, (p.width * 0.5 * nib.ratio + margin).max(1e-3));
                let du = d.dot(nib.u);
                let dv = d.dot(nib.v);
                du * du / (a * a) + dv * dv / (b * b) <= 1.0
            })
        };
        let (mut holes, mut extra, mut where_) = (0, 0, Vec::new());
        let step = 0.15;
        let mut y = r.min.y;
        while y <= r.max.y {
            let mut x = r.min.x;
            while x <= r.max.x {
                let q = vec2(x, y);
                let covered = winding(q) != 0;
                if !covered && inside(q, -0.12) {
                    holes += 1;
                    where_.push(q);
                } else if covered && !inside(q, 0.12) {
                    extra += 1;
                    where_.push(q);
                }
                x += step;
            }
            y += step;
        }
        (holes, extra, where_)
    }

    fn spiral_points(w: f32) -> Vec<StrokePoint> {
        (0..400)
            .map(|i| {
                let u = i as f32 / 399.0;
                let a = u * 3.0 * 2.0 * PI;
                StrokePoint::new(vec2(a.cos(), a.sin()) * (12.0 * u), w)
            })
            .collect()
    }

    #[test]
    fn outline_equals_minkowski_sum() {
        let c = InkConstants::default();
        let cases: Vec<(&str, Vec<StrokePoint>, Brush)> = vec![
            ("spirale bille", spiral_points(3.0), Brush::ballpoint(&c)),
            ("spirale calligraphie", spiral_points(5.0), Brush::calligraphy(&c)),
            ("zigzag", (0..40).map(|i| StrokePoint::new(vec2(i as f32 * 1.5, if i % 2 == 0 { 0.0 } else { 6.0 }), 2.5)).collect(), Brush::ballpoint(&c)),
            ("zigzag calligraphie", (0..40).map(|i| StrokePoint::new(vec2(i as f32 * 1.5, if i % 2 == 0 { 0.0 } else { 6.0 }), 5.0)).collect(), Brush::calligraphy(&c)),
        ];
        for (name, pts, b) in cases {
            let (holes, extra, w) = minkowski_mismatch(&pts, &b);
            assert!(holes == 0 && extra == 0, "{name} : {holes} trous, {extra} débords, ex. {:?}", &w[..w.len().min(5)]);
        }
    }
}
