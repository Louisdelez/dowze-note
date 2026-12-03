//! # nb-plot — traceur de fonctions de Dowze Note
//!
//! Écran 37 (`docs/specs/ecrans/37-editeur-graphe.md`) : jusqu'à **deux fonctions de x**,
//! saisies au clavier ou issues de la reconnaissance (`Convertir → Graphique`), bornes
//! automatiques ou imposées, points remarquables (minimum et maximum pour une fonction,
//! intersections pour deux, racines), garde d'asymptote verticale, échantillonnage adapté à la
//! courbure, unités en π, mode « courbe seule ».
//!
//! La sortie ([`Graph`]) est de la géométrie simple que `nb-render` (ou n'importe quel
//! moteur) sait dessiner : polylignes colorées (courbes, axes, graduations, quadrillage,
//! marqueurs) et étiquettes positionnées. Repère : points (pt), origine en haut à gauche du
//! graphe, y vers le bas — celui des blocs de la page.
//!
//! * [`expr`] : analyseur maison (multiplication implicite, Unicode, `sin x`, `|x|`) ;
//! * [`latex`] : LaTeX de la reconnaissance → expression ;
//! * [`analysis`] : échantillonnage adaptatif, racines, extremums, intersections, asymptotes.
//!
//! Rust pur, sans dépendance hors `serde` : compile pour `wasm32-unknown-unknown`.

pub mod analysis;
pub mod expr;
pub mod latex;
#[cfg(feature = "model")]
pub mod model;

use analysis::{Extremum, SampleOptions, View};
use expr::{parse_function, Function, ParseError};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Couleur RGBA 8 bits.
pub type Rgba = [u8; 4];

/// Couleurs par défaut des deux fonctions (bleu, rouge-orangé).
pub const DEFAULT_COLORS: [Rgba; 2] = [[0x1F, 0x6F, 0xEB, 0xFF], [0xE5, 0x48, 0x2D, 0xFF]];

/// Paramètres d'un graphe : ce qui est **stocké** pour permettre la réédition (écran 37 §7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphSpec {
    /// Une ou deux fonctions (`"x^2"`, `"y = 2x + 1"`, `"g(x) = sin x"`).
    pub functions: Vec<FunctionSpec>,
    /// Bornes X imposées (sinon automatiques).
    pub x_range: Option<(f64, f64)>,
    /// Bornes Y imposées (sinon automatiques).
    pub y_range: Option<(f64, f64)>,
    pub x_label: String,
    pub y_label: String,
    /// Graduations de l'axe X en multiples de π.
    pub pi_units: bool,
    /// Courbes seules, sans axes ni graduations.
    pub graph_only: bool,
    /// Quadrillage léger.
    pub grid: bool,
    /// Points remarquables (racines, extremums, intersections).
    pub key_points: bool,
    /// Taille du graphe placé (pt).
    pub width: f32,
    pub height: f32,
}

impl Default for GraphSpec {
    fn default() -> Self {
        GraphSpec {
            functions: Vec::new(),
            x_range: None,
            y_range: None,
            x_label: String::new(),
            y_label: String::new(),
            pi_units: false,
            graph_only: false,
            grid: true,
            key_points: true,
            width: 360.0,
            height: 270.0,
        }
    }
}

impl GraphSpec {
    /// Graphe d'une ou deux expressions avec les réglages par défaut.
    pub fn of(sources: &[&str]) -> Self {
        GraphSpec {
            functions: sources.iter().take(2).enumerate().map(|(i, s)| FunctionSpec { source: (*s).to_owned(), color: DEFAULT_COLORS[i] }).collect(),
            ..Default::default()
        }
    }
}

/// Une fonction du graphe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FunctionSpec {
    pub source: String,
    pub color: Rgba,
}

/// Erreur de tracé.
#[derive(Clone, Debug, PartialEq)]
pub enum PlotError {
    /// Aucune fonction.
    Empty,
    /// Plus de deux fonctions (non pris en charge, écran 37 §6).
    TooMany,
    /// Expression invalide (rang de la fonction, erreur).
    Parse(usize, ParseError),
    /// Bornes invalides (min ≥ max ou non finies).
    BadRange,
}

impl std::fmt::Display for PlotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlotError::Empty => write!(f, "aucune fonction"),
            PlotError::TooMany => write!(f, "deux fonctions au maximum"),
            PlotError::Parse(i, e) => write!(f, "fonction {} : {e}", i + 1),
            PlotError::BadRange => write!(f, "bornes invalides"),
        }
    }
}

impl std::error::Error for PlotError {}

/// Rôle d'une polyligne (le moteur de rendu peut styler par rôle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Grid,
    Axis,
    Tick,
    /// Courbe de la fonction `i`.
    Curve(u8),
    /// Marqueur de point remarquable.
    Marker,
}

/// Polyligne à dessiner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Polyline {
    pub points: Vec<[f32; 2]>,
    pub color: Rgba,
    pub width: f32,
    pub closed: bool,
    pub role: Role,
}

/// Ancrage horizontal d'une étiquette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HAnchor {
    Start,
    Middle,
    End,
}

/// Ancrage vertical d'une étiquette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VAnchor {
    Top,
    Middle,
    Bottom,
}

/// Étiquette (graduation, nom d'axe, coordonnées d'un point remarquable).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Label {
    pub text: String,
    pub pos: [f32; 2],
    pub h: HAnchor,
    pub v: VAnchor,
    pub size: f32,
    pub color: Rgba,
}

/// Type de point remarquable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyKind {
    Root,
    Minimum,
    Maximum,
    Intersection,
}

/// Point remarquable (coordonnées données).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeyPoint {
    pub kind: KeyKind,
    /// Fonction concernée (`None` : intersection).
    pub function: Option<u8>,
    pub x: f64,
    pub y: f64,
}

/// Graphe calculé.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub width: f32,
    pub height: f32,
    /// Zone de tracé (pt) : x, y, largeur, hauteur.
    pub plot_area: [f32; 4],
    pub x_range: (f64, f64),
    pub y_range: (f64, f64),
    pub polylines: Vec<Polyline>,
    pub labels: Vec<Label>,
    pub key_points: Vec<KeyPoint>,
    /// Asymptotes verticales détectées (x), par fonction.
    pub asymptotes: Vec<(u8, f64)>,
    /// Expressions normalisées (affichage, débogage).
    pub normalized: Vec<String>,
}

const AXIS_COLOR: Rgba = [0x33, 0x33, 0x33, 0xFF];
const GRID_COLOR: Rgba = [0xD8, 0xDC, 0xE2, 0xFF];
const LABEL_COLOR: Rgba = [0x44, 0x44, 0x44, 0xFF];
const LABEL_SIZE: f32 = 9.0;

/// Pas « rond » (1, 2, 5 × 10ⁿ) donnant environ `target` intervalles.
pub fn nice_step(span: f64, target: f64) -> f64 {
    let raw = span / target.max(1.0);
    let mag = 10f64.powf(raw.log10().floor());
    let r = raw / mag;
    let k = if r < 1.5 {
        1.0
    } else if r < 3.0 {
        2.0
    } else if r < 7.0 {
        5.0
    } else {
        10.0
    };
    k * mag
}

/// Graduations dans `[a, b]` au pas `step`.
pub fn ticks(a: f64, b: f64, step: f64) -> Vec<f64> {
    let first = (a / step).ceil() as i64;
    let last = (b / step).floor() as i64;
    (first..=last).map(|k| k as f64 * step).map(|v| if v.abs() < step * 1e-9 { 0.0 } else { v }).collect()
}

/// Nombre court : « 2 », « 0.5 », « -1.25 », « 1e+06 ».
pub fn format_number(v: f64, step: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if v.abs() >= 1e6 || v.abs() < 1e-4 {
        return format!("{v:.1e}");
    }
    let decimals = if step >= 1.0 { 0 } else { (-step.log10()).ceil().clamp(0.0, 6.0) as usize };
    let s = format!("{v:.decimals$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        s
    }
}

/// Étiquette en multiples de π : « π/2 », « -π », « 3π/2 », « 2π ».
pub fn format_pi(v: f64, denom: i64) -> String {
    let k = (v / PI * denom as f64).round() as i64;
    if k == 0 {
        return "0".into();
    }
    let g = gcd(k.unsigned_abs() as i64, denom);
    let (n, d) = (k / g, denom / g);
    let sign = if n < 0 { "-" } else { "" };
    let num = match n.abs() {
        1 => "π".to_owned(),
        a => format!("{a}π"),
    };
    if d == 1 {
        format!("{sign}{num}")
    } else {
        format!("{sign}{num}/{d}")
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.max(1)
    } else {
        gcd(b, a % b)
    }
}

/// Coordonnée d'un point remarquable, arrondie à deux décimales.
pub fn format_point(x: f64, y: f64) -> String {
    let r = |v: f64| {
        let s = format!("{:.2}", if v.abs() < 5e-3 { 0.0 } else { v });
        let s = s.trim_end_matches('0').trim_end_matches('.').to_owned();
        if s == "-0" {
            "0".to_owned()
        } else {
            s
        }
    };
    format!("({}, {})", r(x), r(y))
}

fn auto_x(funcs: &[Function], pi_units: bool) -> (f64, f64) {
    let base = if pi_units { 2.0 * PI } else { 10.0 };
    // Élargir pour montrer les points remarquables proches (jusqu'à ±100).
    let mut lo: f64 = -base;
    let mut hi: f64 = base;
    for f in funcs {
        let e = |x: f64| f.expr.eval(x);
        let mut xs: Vec<f64> = analysis::roots(&e, -100.0, 100.0);
        xs.extend(analysis::extrema(&e, -100.0, 100.0).iter().map(|p| p.x));
        // Seulement si ces points sont peu nombreux (pas une fonction périodique).
        if xs.len() <= 6 {
            for x in xs {
                lo = lo.min(x - 0.15 * x.abs().max(1.0));
                hi = hi.max(x + 0.15 * x.abs().max(1.0));
            }
        }
    }
    if funcs.len() == 2 {
        let (f, g) = (&funcs[0].expr, &funcs[1].expr);
        let i = analysis::intersections(&|x| f.eval(x), &|x| g.eval(x), -100.0, 100.0);
        if i.len() <= 6 {
            for (x, _) in i {
                lo = lo.min(x - 0.15 * x.abs().max(1.0));
                hi = hi.max(x + 0.15 * x.abs().max(1.0));
            }
        }
    }
    // Symétrique si l'élargissement est faible, sinon on garde l'asymétrie.
    (lo, hi)
}

fn auto_y(funcs: &[Function], x0: f64, x1: f64, extra: &[f64]) -> (f64, f64) {
    let mut vals: Vec<f64> = Vec::new();
    for f in funcs {
        for i in 0..=1000 {
            let x = x0 + (x1 - x0) * i as f64 / 1000.0;
            let y = f.expr.eval(x);
            if y.is_finite() {
                vals.push(y);
            }
        }
    }
    if vals.is_empty() {
        return (-10.0, 10.0);
    }
    vals.sort_by(|a, b| a.total_cmp(b));
    // Percentiles robustes : les branches qui filent vers l'infini (asymptotes, exp) ne
    // doivent pas écraser le reste.
    let q = |p: f64| vals[((vals.len() - 1) as f64 * p).round() as usize];
    let (mut lo, mut hi) = (q(0.02), q(0.98));
    let full = (vals[0], vals[vals.len() - 1]);
    // Si les extrêmes restent modérés, on les prend en entier.
    let span = (hi - lo).max(1e-9);
    if full.0 >= lo - 0.5 * span {
        lo = full.0;
    }
    if full.1 <= hi + 0.5 * span {
        hi = full.1;
    }
    for &y in extra {
        if y.is_finite() && y > lo - 2.0 * span && y < hi + 2.0 * span {
            lo = lo.min(y);
            hi = hi.max(y);
        }
    }
    if (hi - lo).abs() < 1e-9 {
        let c = lo;
        let d = c.abs().max(1.0);
        return (c - d, c + d);
    }
    // Montrer l'axe des x s'il est proche.
    let span = hi - lo;
    if lo > 0.0 && lo < 0.35 * span {
        lo = 0.0;
    }
    if hi < 0.0 && -hi < 0.35 * span {
        hi = 0.0;
    }
    let pad = 0.08 * (hi - lo);
    (lo - pad, hi + pad)
}

/// Découpe une polyligne (coordonnées écran, coupures `None`) au rectangle de tracé.
fn clip_polyline(pts: &[Option<(f64, f64)>], w: f64, h: f64) -> Vec<Vec<(f64, f64)>> {
    let (xmin, ymin, xmax, ymax) = (0.0, -0.5, w, h + 0.5);
    let mut out: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut cur: Vec<(f64, f64)> = Vec::new();
    let flush = |cur: &mut Vec<(f64, f64)>, out: &mut Vec<Vec<(f64, f64)>>| {
        if cur.len() >= 2 {
            out.push(core::mem::take(cur));
        } else {
            cur.clear();
        }
    };
    for w2 in pts.windows(2) {
        let (Some(a), Some(b)) = (w2[0], w2[1]) else {
            flush(&mut cur, &mut out);
            continue;
        };
        // Liang–Barsky.
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let mut t0: f64 = 0.0;
        let mut t1: f64 = 1.0;
        let mut ok = true;
        for (p, q) in [(-dx, a.0 - xmin), (dx, xmax - a.0), (-dy, a.1 - ymin), (dy, ymax - a.1)] {
            if p == 0.0 {
                if q < 0.0 {
                    ok = false;
                    break;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    t0 = t0.max(r);
                } else {
                    t1 = t1.min(r);
                }
            }
        }
        if !ok || t0 > t1 {
            flush(&mut cur, &mut out);
            continue;
        }
        let p0 = (a.0 + t0 * dx, a.1 + t0 * dy);
        let p1 = (a.0 + t1 * dx, a.1 + t1 * dy);
        if cur.last().is_none_or(|l| (l.0 - p0.0).abs() > 1e-6 || (l.1 - p0.1).abs() > 1e-6) {
            flush(&mut cur, &mut out);
            cur.push(p0);
        }
        cur.push(p1);
        if t1 < 1.0 {
            flush(&mut cur, &mut out);
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn line(a: (f64, f64), b: (f64, f64), color: Rgba, width: f32, role: Role) -> Polyline {
    Polyline { points: vec![[a.0 as f32, a.1 as f32], [b.0 as f32, b.1 as f32]], color, width, closed: false, role }
}

fn circle(c: (f64, f64), r: f64, color: Rgba) -> Polyline {
    let pts = (0..16).map(|i| {
        let a = i as f64 / 16.0 * std::f64::consts::TAU;
        [(c.0 + r * a.cos()) as f32, (c.1 + r * a.sin()) as f32]
    });
    Polyline { points: pts.collect(), color, width: 1.5, closed: true, role: Role::Marker }
}

/// Boîte estimée d'une étiquette `[x0, y0, x1, y1]` (chasse moyenne 0,56 corps, hauteur 1,2).
pub fn label_box(l: &Label) -> [f32; 4] {
    let w = 0.56 * l.size * l.text.chars().count() as f32;
    let h = 1.2 * l.size;
    let x = match l.h {
        HAnchor::Start => l.pos[0],
        HAnchor::Middle => l.pos[0] - 0.5 * w,
        HAnchor::End => l.pos[0] - w,
    };
    let y = match l.v {
        VAnchor::Top => l.pos[1],
        VAnchor::Middle => l.pos[1] - 0.5 * h,
        VAnchor::Bottom => l.pos[1] - h,
    };
    [x, y, x + w, y + h]
}

fn overlaps(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Analyse les fonctions de `spec` (erreurs rapportées par fonction).
pub fn parse_spec(spec: &GraphSpec) -> Result<Vec<Function>, PlotError> {
    if spec.functions.is_empty() {
        return Err(PlotError::Empty);
    }
    if spec.functions.len() > 2 {
        return Err(PlotError::TooMany);
    }
    spec.functions.iter().enumerate().map(|(i, f)| parse_function(&f.source).map_err(|e| PlotError::Parse(i, e))).collect()
}

/// Calcule le graphe.
pub fn plot(spec: &GraphSpec) -> Result<Graph, PlotError> {
    let funcs = parse_spec(spec)?;
    let (x0, x1) = match spec.x_range {
        Some(r) => r,
        None => auto_x(&funcs, spec.pi_units),
    };
    if !(x0.is_finite() && x1.is_finite() && x0 < x1) {
        return Err(PlotError::BadRange);
    }

    // Points remarquables.
    let mut keys: Vec<KeyPoint> = Vec::new();
    let mut asymptotes = Vec::new();
    for (i, f) in funcs.iter().enumerate() {
        let e = |x: f64| f.expr.eval(x);
        for x in analysis::vertical_asymptotes(&e, x0, x1) {
            asymptotes.push((i as u8, x));
        }
        if !f.expr.uses_x() {
            continue;
        }
        if spec.key_points && !f.expr.has_steps() {
            for x in analysis::roots(&e, x0, x1) {
                keys.push(KeyPoint { kind: KeyKind::Root, function: Some(i as u8), x, y: 0.0 });
            }
            if funcs.len() == 1 {
                for Extremum { x, y, max } in analysis::extrema(&e, x0, x1) {
                    keys.push(KeyPoint { kind: if max { KeyKind::Maximum } else { KeyKind::Minimum }, function: Some(i as u8), x, y });
                }
            }
        }
    }
    if spec.key_points && funcs.len() == 2 {
        let (f, g) = (&funcs[0].expr, &funcs[1].expr);
        for (x, y) in analysis::intersections(&|x| f.eval(x), &|x| g.eval(x), x0, x1) {
            keys.push(KeyPoint { kind: KeyKind::Intersection, function: None, x, y });
        }
    }
    let (y0, y1) = match spec.y_range {
        Some(r) => r,
        None => auto_y(&funcs, x0, x1, &keys.iter().map(|k| k.y).collect::<Vec<_>>()),
    };
    if !(y0.is_finite() && y1.is_finite() && y0 < y1) {
        return Err(PlotError::BadRange);
    }
    // Trop de points (fonction périodique) : on n'en garde que 12 pour la lisibilité, et
    // seulement ceux visibles.
    keys.retain(|k| k.y >= y0 && k.y <= y1);
    if keys.len() > 12 {
        keys.retain(|k| k.kind == KeyKind::Intersection);
        keys.truncate(12);
    }

    // Mise en page : marges pour les étiquettes.
    let (w, h) = (spec.width as f64, spec.height as f64);
    let (ml, mr, mt, mb) = if spec.graph_only { (2.0, 2.0, 2.0, 2.0) } else { (28.0, 10.0, 10.0, 20.0) };
    let (pw, ph) = ((w - ml - mr).max(10.0), (h - mt - mb).max(10.0));
    let view = View { x0, x1, y0, y1, width: pw, height: ph };
    let to = |x: f64, y: f64| (ml + view.sx(x), mt + view.sy(y));

    let mut polylines = Vec::new();
    let mut labels = Vec::new();

    if !spec.graph_only {
        let xstep_pi = spec.pi_units;
        let (xt, xden) = if xstep_pi {
            // Pas en π/k : ~8 graduations.
            let span = (x1 - x0) / PI;
            let den = if span <= 3.0 { 4 } else if span <= 8.0 { 2 } else { 1 };
            let mult = (span * den as f64 / 10.0).ceil().max(1.0);
            (ticks(x0, x1, PI / den as f64 * mult), den)
        } else {
            (ticks(x0, x1, nice_step(x1 - x0, 8.0)), 1)
        };
        let ystep = nice_step(y1 - y0, 6.0);
        let yt = ticks(y0, y1, ystep);
        let xstep = if xt.len() > 1 { xt[1] - xt[0] } else { 1.0 };
        if spec.grid {
            for &x in &xt {
                polylines.push(line(to(x, y0), to(x, y1), GRID_COLOR, 0.5, Role::Grid));
            }
            for &y in &yt {
                polylines.push(line(to(x0, y), to(x1, y), GRID_COLOR, 0.5, Role::Grid));
            }
        }
        // Axes : à 0 s'il est visible, sinon au bord.
        let ax_y = if y0 <= 0.0 && 0.0 <= y1 { 0.0 } else if y1 < 0.0 { y1 } else { y0 };
        let ax_x = if x0 <= 0.0 && 0.0 <= x1 { 0.0 } else if x1 < 0.0 { x1 } else { x0 };
        polylines.push(line(to(x0, ax_y), to(x1, ax_y), AXIS_COLOR, 1.0, Role::Axis));
        polylines.push(line(to(ax_x, y0), to(ax_x, y1), AXIS_COLOR, 1.0, Role::Axis));
        for &x in &xt {
            let p = to(x, ax_y);
            polylines.push(line((p.0, p.1 - 3.0), (p.0, p.1 + 3.0), AXIS_COLOR, 1.0, Role::Tick));
            if x != 0.0 || ax_x != 0.0 {
                let text = if xstep_pi { format_pi(x, xden) } else { format_number(x, xstep) };
                labels.push(Label { text, pos: [p.0 as f32, (p.1 + 5.0).min(h - 1.0) as f32], h: HAnchor::Middle, v: VAnchor::Top, size: LABEL_SIZE, color: LABEL_COLOR });
            }
        }
        for &y in &yt {
            let p = to(ax_x, y);
            polylines.push(line((p.0 - 3.0, p.1), (p.0 + 3.0, p.1), AXIS_COLOR, 1.0, Role::Tick));
            if y != 0.0 || ax_y != 0.0 {
                labels.push(Label { text: format_number(y, ystep), pos: [(p.0 - 5.0).max(1.0) as f32, p.1 as f32], h: HAnchor::End, v: VAnchor::Middle, size: LABEL_SIZE, color: LABEL_COLOR });
            }
        }
        if !spec.x_label.is_empty() {
            let p = to(x1, ax_y);
            labels.push(Label { text: spec.x_label.clone(), pos: [p.0 as f32, (p.1 - 4.0) as f32], h: HAnchor::End, v: VAnchor::Bottom, size: LABEL_SIZE + 1.0, color: AXIS_COLOR });
        }
        if !spec.y_label.is_empty() {
            let p = to(ax_x, y1);
            labels.push(Label { text: spec.y_label.clone(), pos: [(p.0 + 5.0) as f32, p.1 as f32], h: HAnchor::Start, v: VAnchor::Top, size: LABEL_SIZE + 1.0, color: AXIS_COLOR });
        }
    }

    // Courbes.
    for (i, f) in funcs.iter().enumerate() {
        let e = |x: f64| f.expr.eval(x);
        let opt = SampleOptions { steps: f.expr.has_steps(), ..SampleOptions::default() };
        let samples = analysis::sample(&e, view, opt);
        let screen: Vec<Option<(f64, f64)>> = samples.iter().map(|s| s.map(|(x, y)| (view.sx(x), view.sy(y.clamp(-1e12, 1e12))))).collect();
        for part in clip_polyline(&screen, pw, ph) {
            polylines.push(Polyline {
                points: part.iter().map(|&(x, y)| [(x + ml) as f32, (y + mt) as f32]).collect(),
                color: spec.functions[i].color,
                width: 2.0,
                closed: false,
                role: Role::Curve(i as u8),
            });
        }
    }

    // Marqueurs, puis étiquettes des points remarquables placées sans chevauchement :
    // intersections d'abord, puis extremums, puis racines ; huit positions candidates autour du
    // point ; une étiquette qui ne trouve aucune place libre dans le cadre est omise (le
    // marqueur reste).
    let mut occupied: Vec<[f32; 4]> = labels.iter().map(label_box).collect();
    let mut ordered: Vec<&KeyPoint> = keys.iter().filter(|k| k.x >= x0 && k.x <= x1).collect();
    ordered.sort_by_key(|k| match k.kind {
        KeyKind::Intersection => 0,
        KeyKind::Maximum | KeyKind::Minimum => 1,
        KeyKind::Root => 2,
    });
    for k in &ordered {
        let p = to(k.x, k.y);
        let color = match k.function {
            Some(i) => spec.functions[i as usize].color,
            None => AXIS_COLOR,
        };
        polylines.push(circle(p, 3.0, color));
        occupied.push([p.0 as f32 - 3.5, p.1 as f32 - 3.5, p.0 as f32 + 3.5, p.1 as f32 + 3.5]);
    }
    if !spec.graph_only {
        for k in &ordered {
            let p = to(k.x, k.y);
            let (px, py) = (p.0 as f32, p.1 as f32);
            let color = match k.function {
                Some(i) => spec.functions[i as usize].color,
                None => AXIS_COLOR,
            };
            let text = format_point(k.x, k.y);
            let below_first = k.kind == KeyKind::Minimum;
            let d = 5.0f32;
            let mut cands = vec![
                ([px, py - d], HAnchor::Middle, VAnchor::Bottom),
                ([px, py + d], HAnchor::Middle, VAnchor::Top),
                ([px + d, py], HAnchor::Start, VAnchor::Middle),
                ([px - d, py], HAnchor::End, VAnchor::Middle),
                ([px + d, py - d], HAnchor::Start, VAnchor::Bottom),
                ([px - d, py - d], HAnchor::End, VAnchor::Bottom),
                ([px + d, py + d], HAnchor::Start, VAnchor::Top),
                ([px - d, py + d], HAnchor::End, VAnchor::Top),
            ];
            if below_first {
                cands.swap(0, 1);
            }
            let frame = [0.0, 0.0, spec.width, spec.height];
            let chosen = cands.into_iter().map(|(pos, h, v)| Label { text: text.clone(), pos, h, v, size: LABEL_SIZE, color }).find(|l| {
                let b = label_box(l);
                b[0] >= frame[0] && b[1] >= frame[1] && b[2] <= frame[2] && b[3] <= frame[3] && !occupied.iter().any(|o| overlaps(o, &b))
            });
            if let Some(l) = chosen {
                occupied.push(label_box(&l));
                labels.push(l);
            }
        }
    }

    Ok(Graph {
        width: spec.width,
        height: spec.height,
        plot_area: [ml as f32, mt as f32, pw as f32, ph as f32],
        x_range: (x0, x1),
        y_range: (y0, y1),
        polylines,
        labels,
        key_points: keys,
        asymptotes,
        normalized: funcs.iter().map(|f| f.expr.to_string()).collect(),
    })
}

/// Expression du graphe à partir d'une formule reconnue (LaTeX ou texte) : essaie le texte
/// tel quel, puis la conversion LaTeX.
pub fn function_from_recognized(s: &str) -> Result<String, ParseError> {
    if parse_function(s).is_ok() {
        return Ok(s.trim().to_owned());
    }
    let conv = latex::latex_to_expr(s);
    parse_function(&conv).map(|_| conv)
}
