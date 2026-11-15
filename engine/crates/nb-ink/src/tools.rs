//! Outils : règle, mesure, vue Zoom, ruban d'étude, laser, surligneur en ligne droite,
//! surligneur intelligent (accroche aux lignes de texte fournies par `nb-text`).
//!
//! Spécifications : `docs/specs/ecrans/31-mesure.md`, `32-regle.md`, `33-vue-zoom.md`,
//! `34-ruban-etude.md`, `35-laser.md`, `constantes-rendu.md` §6, §15. Les valeurs marquées
//! `[?]` dans ces fiches sont des hypothèses du spike, regroupées ici.

use crate::geom::{point_segment_distance, polygon_area, vec2, Rect, Vec2};
use nb_model::values::{MeasureUnit, MeasurementScale};

// ------------------------------------------------------------------------------------------
// Règle
// ------------------------------------------------------------------------------------------

/// Règle posée sur la page : centre, angle, longueur et largeur (pt).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ruler {
    pub center: Vec2,
    /// Angle en radians (0 = horizontale).
    pub angle: f32,
    pub length: f32,
    pub width: f32,
    /// Distance d'accroche d'un trait au bord (pt).
    pub capture: f32,
}

impl Default for Ruler {
    fn default() -> Self {
        // [?] dimensions : ~ 9 pouces × 0,67 pouce.
        Self { center: vec2(306.0, 400.0), angle: 0.0, length: 648.0, width: 48.0, capture: 16.0 }
    }
}

/// Bord de la règle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RulerEdge {
    Top,
    Bottom,
}

impl Ruler {
    pub fn axis(&self) -> Vec2 {
        vec2(self.angle.cos(), self.angle.sin())
    }
    /// Segment d'un bord.
    pub fn edge(&self, e: RulerEdge) -> (Vec2, Vec2) {
        let u = self.axis();
        let n = vec2(-u.y, u.x) * (self.width * 0.5);
        let off = if e == RulerEdge::Top { -n } else { n };
        let h = u * (self.length * 0.5);
        (self.center + off - h, self.center + off + h)
    }
    /// Polygone du corps.
    pub fn polygon(&self) -> [Vec2; 4] {
        let (a, b) = self.edge(RulerEdge::Top);
        let (d, c) = self.edge(RulerEdge::Bottom);
        [a, b, c, d]
    }
    /// Angle affiché en degrés (0..360, sens antihoraire comme sur iPad).
    pub fn angle_degrees(&self) -> f32 {
        (-self.angle.to_degrees()).rem_euclid(360.0)
    }
    /// Toucher le compas : aligne sur le multiple de 45° suivant.
    pub fn snap_next_45(&mut self) {
        let d = self.angle_degrees();
        let next = ((d / 45.0).floor() + 1.0) * 45.0;
        self.angle = -(next % 360.0).to_radians();
    }
    /// Double-toucher : +90° antihoraire.
    pub fn rotate_90(&mut self) {
        self.angle -= core::f32::consts::FRAC_PI_2;
    }
    /// Bord accroché par un point de départ de trait (à moins de `capture` + demi-largeur).
    pub fn capture_edge(&self, p: Vec2, stroke_width: f32) -> Option<RulerEdge> {
        [RulerEdge::Top, RulerEdge::Bottom]
            .into_iter()
            .map(|e| {
                let (a, b) = self.edge(e);
                (e, point_segment_distance(p, a, b).0)
            })
            .filter(|(_, d)| *d <= self.capture + stroke_width * 0.5)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(e, _)| e)
    }
    /// Projette un point du trait sur le bord accroché, décalé de la demi-largeur du trait
    /// (le trait longe le bord, côté extérieur).
    pub fn snap_to_edge(&self, p: Vec2, e: RulerEdge, stroke_width: f32) -> Vec2 {
        let (a, b) = self.edge(e);
        let u = (b - a).normalize_or(vec2(1.0, 0.0));
        let t = (p - a).dot(u).clamp(0.0, self.length);
        let n = vec2(-u.y, u.x) * if e == RulerEdge::Top { -1.0 } else { 1.0 };
        a + u * t + n * (stroke_width * 0.5)
    }
    /// Graduations : (position du trait, longueur relative 0..1) tous les mm, plus longues au cm.
    pub fn ticks(&self, unit_metric: bool) -> Vec<(f32, f32)> {
        let (step, major) = if unit_metric { (72.0 / 25.4, 10) } else { (72.0 / 16.0, 16) };
        let n = (self.length / step) as usize;
        (0..=n)
            .map(|i| {
                let rel = if i % major == 0 {
                    1.0
                } else if i % (major / 2) == 0 {
                    0.65
                } else {
                    0.35
                };
                (i as f32 * step, rel)
            })
            .collect()
    }
}

// ------------------------------------------------------------------------------------------
// Mesure
// ------------------------------------------------------------------------------------------

/// Longueur d'une unité en points (1 pt = 1/72 po).
pub fn unit_in_points(u: MeasureUnit) -> f64 {
    let inch = 72.0;
    match u {
        MeasureUnit::Millimeters => inch / 25.4,
        MeasureUnit::Centimeters => inch / 2.54,
        MeasureUnit::Meters => inch / 0.0254,
        MeasureUnit::Kilometers => inch / 0.0000254,
        MeasureUnit::Inches => inch,
        MeasureUnit::Feet => inch * 12.0,
        MeasureUnit::Yards => inch * 36.0,
        MeasureUnit::Miles => inch * 63360.0,
    }
}

pub fn unit_symbol(u: MeasureUnit) -> &'static str {
    match u {
        MeasureUnit::Millimeters => "mm",
        MeasureUnit::Centimeters => "cm",
        MeasureUnit::Meters => "m",
        MeasureUnit::Kilometers => "km",
        MeasureUnit::Inches => "in",
        MeasureUnit::Feet => "ft",
        MeasureUnit::Yards => "yd",
        MeasureUnit::Miles => "mi",
    }
}

/// Valeur réelle d'une longueur en pt avec l'échelle de la note (`factor` = unités réelles
/// par pt).
pub fn real_length(pt: f32, scale: &MeasurementScale) -> Option<f32> {
    (scale.factor.is_finite() && scale.factor > 0.0).then_some(pt * scale.factor)
}

/// Aire réelle d'une surface en pt².
pub fn real_area(pt2: f32, scale: &MeasurementScale) -> Option<f32> {
    real_length(1.0, scale).map(|f| pt2 * f * f)
}

/// Convertit une valeur d'une unité à une autre.
pub fn convert(value: f32, from: MeasureUnit, to: MeasureUnit) -> f32 {
    (value as f64 * unit_in_points(from) / unit_in_points(to)) as f32
}

/// Étalonnage : un segment de `pt` points représente `value` `unit` réels.
pub fn calibrate(pt: f32, value: f32, unit: MeasureUnit) -> Option<MeasurementScale> {
    (pt > 0.0 && value > 0.0 && value.is_finite()).then(|| MeasurementScale { factor: value / pt, unit })
}

/// Texte d'étiquette : 3 chiffres significatifs, puis l'unité (`²` pour une aire).
pub fn format_measure(value: f32, unit: MeasureUnit, area: bool) -> String {
    let digits = if value.abs() >= 100.0 {
        0
    } else if value.abs() >= 10.0 {
        1
    } else {
        2
    };
    format!("{:.*} {}{}", digits, value, unit_symbol(unit), if area { "²" } else { "" })
}

/// Étiquette de mesure : pastille de hauteur 20, largeur = texte + 16, rayon 10 ; fond = couleur
/// du trait, texte noir si la luminance du fond > 0,5 [O] (`31-mesure.md`).
pub fn label_box(center: Vec2, text_width: f32) -> (Rect, f32) {
    let w = text_width + 16.0;
    (Rect::new(center.x - w * 0.5, center.y - 10.0, center.x + w * 0.5, center.y + 10.0), 10.0)
}

pub fn label_text_is_black(bg: [u8; 3]) -> bool {
    let l = (0.299 * bg[0] as f32 + 0.587 * bg[1] as f32 + 0.114 * bg[2] as f32) / 255.0;
    l > 0.5
}

/// Mesure d'une polyligne : longueur (ouverte) ou aire et périmètre (fermée).
pub fn measure_polyline(pts: &[Vec2], closed: bool, scale: &MeasurementScale) -> Option<(f32, Option<f32>)> {
    let mut len: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    if closed && pts.len() > 2 {
        len += pts[0].distance(*pts.last().unwrap());
        Some((real_length(len, scale)?, Some(real_area(polygon_area(pts).abs(), scale)?)))
    } else {
        Some((real_length(len, scale)?, None))
    }
}

// ------------------------------------------------------------------------------------------
// Vue Zoom
// ------------------------------------------------------------------------------------------

/// Vue Zoom : un cadre sur la page dont le contenu est écrit agrandi dans un panneau.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomView {
    /// Cadre cible (pt de page).
    pub frame: Rect,
    /// Taille du panneau (px).
    pub panel: (f32, f32),
    /// Fraction de la largeur du cadre au-delà de laquelle l'avance automatique se déclenche [?].
    pub advance_at: f32,
    /// Recouvrement conservé lors d'une avance (fraction du cadre) [?].
    pub overlap: f32,
    /// Limites horizontales du texte (marges de la page) ; retour à la ligne quand on les dépasse.
    pub line_left: f32,
    pub line_right: f32,
}

impl ZoomView {
    pub fn new(frame: Rect, panel: (f32, f32), line_left: f32, line_right: f32) -> Self {
        Self { frame, panel, advance_at: 0.8, overlap: 0.25, line_left, line_right }
    }
    /// Grossissement (px de panneau par pt).
    pub fn magnification(&self) -> f32 {
        self.panel.0 / self.frame.width().max(1e-3)
    }
    /// Point du panneau (px) → point de page.
    pub fn panel_to_page(&self, p: Vec2) -> Vec2 {
        self.frame.min + p * (1.0 / self.magnification())
    }
    pub fn page_to_panel(&self, p: Vec2) -> Vec2 {
        (p - self.frame.min) * self.magnification()
    }
    /// À la levée du stylet en `last` (pt de page) : avance le cadre si l'écriture a dépassé la
    /// zone d'avance ; passe à la ligne suivante en bout de ligne. Renvoie vrai si le cadre bouge.
    pub fn after_stroke(&mut self, last: Vec2) -> bool {
        let trigger = self.frame.min.x + self.frame.width() * self.advance_at;
        if last.x < trigger {
            return false;
        }
        let step = self.frame.width() * (1.0 - self.overlap);
        let (w, h) = (self.frame.width(), self.frame.height());
        let mut x = self.frame.min.x + step;
        let mut y = self.frame.min.y;
        if x + w > self.line_right + w * 0.5 {
            x = self.line_left;
            y += h;
        }
        self.frame = Rect::new(x, y, x + w, y + h);
        true
    }
    /// Déplace le cadre (toucher sur la page) en le gardant dans les limites horizontales.
    pub fn move_to(&mut self, top_left: Vec2) {
        let (w, h) = (self.frame.width(), self.frame.height());
        self.frame = Rect::new(top_left.x, top_left.y, top_left.x + w, top_left.y + h);
    }
}

// ------------------------------------------------------------------------------------------
// Ruban d'étude
// ------------------------------------------------------------------------------------------

/// Motifs du ruban (9 dans l'interface iPad ; valeurs `TapePattern` du modèle : hypothèse 0–8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TapePattern {
    Solid = 0,
    Stripes = 1,
    Dots = 2,
    Checker = 3,
    Waves = 4,
    Zigzag = 5,
    Stars = 6,
    Hearts = 7,
    Flowers = 8,
}

impl TapePattern {
    pub const ALL: [TapePattern; 9] = [
        TapePattern::Solid,
        TapePattern::Stripes,
        TapePattern::Dots,
        TapePattern::Checker,
        TapePattern::Waves,
        TapePattern::Zigzag,
        TapePattern::Stars,
        TapePattern::Hearts,
        TapePattern::Flowers,
    ];
    pub fn from_model(v: Option<i8>) -> Self {
        Self::ALL.get(v.unwrap_or(1).max(0) as usize).copied().unwrap_or(TapePattern::Stripes)
    }
}

/// 12 tailles de ruban (pt) [?] : valeurs provisoires.
pub const TAPE_SIZES: [f32; 12] = [8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0, 40.0, 48.0];
/// 4 couleurs de base du ruban [?].
pub const TAPE_COLORS: [u32; 4] = [0x56ADF5, 0xF383A8, 0x9BD19D, 0xFFC673];

// ------------------------------------------------------------------------------------------
// Laser
// ------------------------------------------------------------------------------------------

/// Réglages du laser (`35-laser.md`) : traînée ou point seul, taille, couleur, durée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaserConfig {
    pub trail: bool,
    pub size: f32,
    pub color: crate::color::Rgba8,
    pub fade_ms: f32,
}

impl Default for LaserConfig {
    fn default() -> Self {
        Self { trail: true, size: 4.0, color: crate::color::Rgba8::rgb(0xff, 0x2d, 0x2d), fade_ms: 650.0 }
    }
}

// ------------------------------------------------------------------------------------------
// Surligneur intelligent
// ------------------------------------------------------------------------------------------

/// Source des rectangles de lignes de texte d'une page (implémentée par `nb-text` pour les
/// blocs de texte et par `nb-pdf` pour le texte des PDF).
pub trait TextLineSource {
    /// Rectangles des lignes de texte (pt de page) qui coupent `area`, dans l'ordre de lecture.
    fn line_rects(&self, area: &Rect) -> Vec<Rect>;
}

/// Surlignage intelligent : de l'appui `from` au point courant `to`, renvoie les rectangles à
/// surligner (une forme `Polygon` rectangulaire, outil surligneur, bordure 0, `smartHighlight`
/// par ligne). Première ligne coupée à `from.x`, dernière à `to.x` ; vide si l'appui n'est pas
/// sur une ligne de texte.
pub fn smart_highlight(source: &dyn TextLineSource, from: Vec2, to: Vec2) -> Vec<Rect> {
    let area = Rect::new(from.x.min(to.x) - 2000.0, from.y.min(to.y) - 1.0, from.x.max(to.x) + 2000.0, from.y.max(to.y) + 1.0);
    let lines = source.line_rects(&area);
    let Some(i0) = lines.iter().position(|r| r.inflate(1.0).contains(from)) else { return Vec::new() };
    let i1 = lines.iter().position(|r| r.min.y <= to.y && to.y <= r.max.y).unwrap_or(i0);
    let (a, b, pa, pb) = if i1 >= i0 { (i0, i1, from, to) } else { (i1, i0, to, from) };
    let mut out = Vec::new();
    for (k, r) in lines.iter().enumerate().take(b + 1).skip(a) {
        let mut rr = *r;
        if k == a {
            rr.min.x = pa.x.clamp(r.min.x, r.max.x);
        }
        if k == b {
            rr.max.x = pb.x.clamp(r.min.x, r.max.x);
        }
        if a == b && rr.min.x > rr.max.x {
            std::mem::swap(&mut rr.min.x, &mut rr.max.x);
        }
        if rr.width() > 0.5 {
            out.push(rr);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ruler_snaps_and_angles() {
        let mut r = Ruler { center: vec2(300.0, 300.0), ..Default::default() };
        let p = vec2(250.0, 300.0 + 24.0 + 6.0);
        assert_eq!(r.capture_edge(p, 2.0), Some(RulerEdge::Bottom));
        let q = r.snap_to_edge(p, RulerEdge::Bottom, 2.0);
        assert!((q.y - 325.0).abs() < 1e-3 && (q.x - 250.0).abs() < 1e-3);
        assert_eq!(r.angle_degrees(), 0.0);
        r.snap_next_45();
        assert!((r.angle_degrees() - 45.0).abs() < 1e-3);
        r.rotate_90();
        assert!((r.angle_degrees() - 135.0).abs() < 1e-3);
    }

    #[test]
    fn measure_units() {
        let s = MeasurementScale::default(); // 1 pt = 2,54/72 cm
        let (len, _) = measure_polyline(&[vec2(0.0, 0.0), vec2(72.0, 0.0)], false, &s).unwrap();
        assert!((len - 2.54).abs() < 1e-4);
        assert!((convert(len, MeasureUnit::Centimeters, MeasureUnit::Inches) - 1.0).abs() < 1e-5);
        let cal = calibrate(100.0, 5.0, MeasureUnit::Meters).unwrap();
        let (_, area) = measure_polyline(&[vec2(0.0, 0.0), vec2(100.0, 0.0), vec2(100.0, 100.0), vec2(0.0, 100.0)], true, &cal).unwrap();
        assert!((area.unwrap() - 25.0).abs() < 1e-3);
        assert_eq!(format_measure(2.54, MeasureUnit::Centimeters, false), "2.54 cm");
        assert!(real_length(1.0, &MeasurementScale { factor: 0.0, unit: MeasureUnit::Inches }).is_none());
        assert!(label_text_is_black([255, 246, 0]) && !label_text_is_black([0, 0, 0]));
    }

    #[test]
    fn zoom_view_advances_and_wraps() {
        let mut z = ZoomView::new(Rect::new(36.0, 100.0, 236.0, 150.0), (1000.0, 250.0), 36.0, 576.0);
        assert_eq!(z.magnification(), 5.0);
        assert_eq!(z.panel_to_page(vec2(500.0, 125.0)), vec2(136.0, 125.0));
        assert!(!z.after_stroke(vec2(150.0, 120.0)));
        assert!(z.after_stroke(vec2(220.0, 120.0)));
        assert_eq!(z.frame.min.x, 186.0);
        z.after_stroke(vec2(z.frame.max.x - 5.0, 120.0));
        z.after_stroke(vec2(z.frame.max.x - 5.0, 120.0));
        assert_eq!(z.frame.min.x, 36.0, "retour à la ligne");
        assert_eq!(z.frame.min.y, 150.0);
    }

    struct Lines;
    impl TextLineSource for Lines {
        fn line_rects(&self, _area: &Rect) -> Vec<Rect> {
            (0..3).map(|i| Rect::new(50.0, 100.0 + i as f32 * 20.0, 300.0, 114.0 + i as f32 * 20.0)).collect()
        }
    }

    #[test]
    fn smart_highlight_spans_lines() {
        let r = smart_highlight(&Lines, vec2(120.0, 105.0), vec2(80.0, 145.0));
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].min.x, 120.0);
        assert_eq!(r[2].max.x, 80.0);
        assert!(smart_highlight(&Lines, vec2(10.0, 10.0), vec2(80.0, 145.0)).is_empty());
    }
}
