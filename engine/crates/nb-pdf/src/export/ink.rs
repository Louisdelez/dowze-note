//! Encre et formes en chemins vectoriels.
//!
//! Le contour d'un trait est celui que dessine `nb-render` : ligne centrale décodée
//! (`EncodedCenterPath`), modèle de plume de `nb-ink`, contour à largeur variable. Tous les
//! contours d'un trait sont remplis **en un seul chemin** (règle non nulle) : leur union est
//! exacte et un surligneur translucide ne se fonce pas sur lui-même.

use nb_ink::{Brush, EncodedStroke, InkConstants, Nib, Rgba8};
use nb_model::entities::{InkEntity, ShapeState};
use nb_model::values::{Color, Point, ShapeGeometry, StrokeStyle, Tool};

use crate::geom::{Affine, RectF};

/// Contours d'un trait (repère de la page, transformation de placement appliquée).
#[derive(Clone, Debug, Default)]
pub struct InkPaths {
    /// Contours fermés (à remplir ensemble, règle non nulle).
    pub contours: Vec<Vec<(f32, f32)>>,
    /// Couleur.
    pub color: Color,
    /// Opacité 0..1 (couleur × opacité moyenne du crayon).
    pub opacity: f32,
    /// Surligneur : mélange « multiplier », sous l'encre.
    pub highlighter: bool,
    /// Ruban d'étude : au-dessus de l'encre.
    pub tape: bool,
}

impl InkPaths {
    /// Boîte englobante.
    pub fn bounds(&self) -> Option<RectF> {
        let mut it = self.contours.iter().flatten();
        let &(x, y) = it.next()?;
        let mut r = RectF::new(x, y, x, y);
        for &(x, y) in it {
            r = r.union(&RectF::new(x, y, x, y));
        }
        Some(r)
    }
}

fn tool(t: Tool) -> nb_ink::Tool {
    match t {
        Tool::Pen => nb_ink::Tool::Pen,
        Tool::Pencil => nb_ink::Tool::Pencil,
        Tool::Highlighter => nb_ink::Tool::Highlighter,
        Tool::Tape => nb_ink::Tool::Tape,
        Tool::WholeEraser => nb_ink::Tool::WholeEraser,
        Tool::PartialEraser => nb_ink::Tool::PartialEraser,
        Tool::Selection => nb_ink::Tool::Selection,
        Tool::Laser => nb_ink::Tool::Laser,
    }
}

fn style(s: StrokeStyle) -> nb_ink::StrokeStyle {
    match s {
        StrokeStyle::VariableWidth => nb_ink::StrokeStyle::VariableWidth,
        StrokeStyle::FixedWidth => nb_ink::StrokeStyle::FixedWidth,
        StrokeStyle::Dash => nb_ink::StrokeStyle::Dash,
        StrokeStyle::Dots => nb_ink::StrokeStyle::Dots,
    }
}

/// Pinceau `nb-ink` d'un trait du modèle.
pub fn brush_of(ink: &InkEntity, c: &InkConstants) -> Brush {
    let s = &ink.state;
    let col = s.color.value;
    let map0 = s.style_map.value.first().copied().unwrap_or_default();
    let nib = match (s.nib_angle.value, s.nib_flatness.value) {
        (Some(a), Some(f)) => Some(Nib::from_model(a as i16, f as i16)),
        _ => None,
    };
    let mut b = Brush::ballpoint(c);
    b.tool = tool(s.tool.value);
    b.style = style(s.style.value);
    b.color = Rgba8 { r: col.r, g: col.g, b: col.b, a: col.a };
    b.width = s.width.value;
    b.nib = nib;
    b.seed = map0.pencil_seed as u32;
    b.dash_period = map0.dash_period;
    b.dash_phase = map0.dash_phase;
    b
}

/// Contours d'un trait. `placement` : repère du trait → page (origine, rotation, échelle).
pub fn ink_paths(ink: &InkEntity, placement: &Affine, c: &InkConstants) -> Option<InkPaths> {
    let brush = brush_of(ink, c);
    let path = ink.full_path().ok()?;
    // Les éléments sont relatifs à l'origine du trait : on décode à l'origine (0, 0) et on
    // applique le placement complet ensuite.
    let enc = EncodedStroke { brush, origin: nb_ink::vec2(0.0, 0.0), path };
    let strokes = enc.decode_all(c).ok()?;
    let mut out = InkPaths {
        color: ink.state.color.value,
        opacity: 1.0,
        highlighter: brush.tool == nb_ink::Tool::Highlighter,
        tape: brush.tool == nb_ink::Tool::Tape,
        ..Default::default()
    };
    let mut op_sum = 0.0;
    let mut op_n = 0.0;
    for st in strokes {
        let o = nb_ink::stroke_outline(&st.points, &st.brush, c);
        for contour in o.contours {
            if contour.len() < 3 {
                continue;
            }
            for v in &contour {
                op_sum += v.opacity;
                op_n += 1.0;
            }
            out.contours.push(contour.iter().map(|v| placement.apply_f32(v.pos.x, v.pos.y)).collect());
        }
    }
    if out.contours.is_empty() {
        return None;
    }
    let pencil_opacity = if op_n > 0.0 { op_sum / op_n } else { 1.0 };
    out.opacity = (col_alpha(out.color) * pencil_opacity).clamp(0.0, 1.0);
    if out.tape {
        out.opacity = 1.0;
    }
    Some(out)
}

fn col_alpha(c: Color) -> f32 {
    c.a as f32 / 255.0
}

/// Repère d'une entité placée : `page = origine + R(rotation) · S(échelle) · local`.
pub fn placement_affine(origin: Point, rotation: f32, scale: (f32, f32)) -> Affine {
    Affine::scale(scale.0 as f64, scale.1 as f64).then(&Affine::rotate(rotation as f64)).then(&Affine::translate(origin.x as f64, origin.y as f64))
}

/// Élément de chemin d'une forme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    /// Début de sous-chemin.
    Move(f32, f32),
    /// Segment.
    Line(f32, f32),
    /// Cubique.
    Cubic(f32, f32, f32, f32, f32, f32),
    /// Fermeture.
    Close,
}

/// Forme géométrique prête à dessiner (repère de la page).
#[derive(Clone, Debug)]
pub struct ShapePaths {
    /// Contour (trait).
    pub outline: Vec<Seg>,
    /// Pointe de flèche pleine (triangle), si demandée.
    pub arrow: Option<Vec<Seg>>,
    /// Chemin fermé (remplissage possible).
    pub closed: bool,
}

/// Géométrie d'une forme dans la page.
pub fn shape_paths(shape: &ShapeState, placement: &Affine) -> ShapePaths {
    let p = |x: f32, y: f32| placement.apply_f32(x, y);
    let w = shape.border_width.value.max(0.1);
    match &shape.geometry.value {
        ShapeGeometry::Line { start, control1, control2, end, arrow_head } => {
            let (sx, sy) = p(start.x, start.y);
            let (ex, ey) = p(end.x, end.y);
            let mut outline = vec![Seg::Move(sx, sy)];
            let (tx, ty) = match (control1, control2) {
                (Some(c1), Some(c2)) => {
                    let (a, b) = p(c1.x, c1.y);
                    let (c, d) = p(c2.x, c2.y);
                    outline.push(Seg::Cubic(a, b, c, d, ex, ey));
                    (ex - c, ey - d)
                }
                (Some(c1), None) | (None, Some(c1)) => {
                    let (a, b) = p(c1.x, c1.y);
                    outline.push(Seg::Cubic(a, b, a, b, ex, ey));
                    (ex - a, ey - b)
                }
                (None, None) => {
                    outline.push(Seg::Line(ex, ey));
                    (ex - sx, ey - sy)
                }
            };
            let arrow = arrow_head.then(|| arrow_at(ex, ey, tx, ty, w));
            ShapePaths { outline, arrow, closed: false }
        }
        ShapeGeometry::Polygon { points } => {
            let mut outline = Vec::with_capacity(points.len() + 1);
            for (i, q) in points.iter().enumerate() {
                let (x, y) = p(q.x, q.y);
                outline.push(if i == 0 { Seg::Move(x, y) } else { Seg::Line(x, y) });
            }
            outline.push(Seg::Close);
            ShapePaths { outline, arrow: None, closed: true }
        }
        ShapeGeometry::Ellipse { size } => {
            // Quatre cubiques ; l'ellipse est inscrite dans (0, 0, largeur, hauteur).
            let (rx, ry) = (size.width * 0.5, size.height * 0.5);
            let (cx, cy) = (rx, ry);
            let k = 0.552_284_8;
            let pts = [
                (cx + rx, cy),
                (cx + rx, cy + k * ry),
                (cx + k * rx, cy + ry),
                (cx, cy + ry),
                (cx - k * rx, cy + ry),
                (cx - rx, cy + k * ry),
                (cx - rx, cy),
                (cx - rx, cy - k * ry),
                (cx - k * rx, cy - ry),
                (cx, cy - ry),
                (cx + k * rx, cy - ry),
                (cx + rx, cy - k * ry),
                (cx + rx, cy),
            ];
            let t: Vec<(f32, f32)> = pts.iter().map(|(x, y)| p(*x, *y)).collect();
            let mut outline = vec![Seg::Move(t[0].0, t[0].1)];
            for i in 0..4 {
                let (a, b, c) = (t[1 + 3 * i], t[2 + 3 * i], t[3 + 3 * i]);
                outline.push(Seg::Cubic(a.0, a.1, b.0, b.1, c.0, c.1));
            }
            outline.push(Seg::Close);
            ShapePaths { outline, arrow: None, closed: true }
        }
    }
}

/// Pointe de flèche triangulaire (longueur 3·w + 4, demi-ouverture 30°).
pub fn arrow_at(x: f32, y: f32, dx: f32, dy: f32, w: f32) -> Vec<Seg> {
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    let (ux, uy) = (dx / len, dy / len);
    let l = 3.0 * w + 4.0;
    let h = l * 0.577;
    let (bx, by) = (x - ux * l, y - uy * l);
    vec![Seg::Move(x, y), Seg::Line(bx - uy * h, by + ux * h), Seg::Line(bx + uy * h, by - ux * h), Seg::Close]
}

/// Boîte d'une liste de segments (points de contrôle compris).
pub fn segs_bounds(segs: &[Seg]) -> Option<RectF> {
    let mut r: Option<RectF> = None;
    let mut add = |x: f32, y: f32| {
        let p = RectF::new(x, y, x, y);
        r = Some(r.map_or(p, |q| q.union(&p)));
    };
    for s in segs {
        match *s {
            Seg::Move(x, y) | Seg::Line(x, y) => add(x, y),
            Seg::Cubic(a, b, c, d, e, f) => {
                add(a, b);
                add(c, d);
                add(e, f);
            }
            Seg::Close => {}
        }
    }
    r
}
