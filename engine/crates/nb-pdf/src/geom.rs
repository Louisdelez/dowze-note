//! Géométrie : transformations affines, rectangles, quarts de tour et placement d'une page PDF
//! dans une page de note selon `LayoutBehavior`.

use nb_model::values::{PageBackground, PdfLayout, Rect, Size};

use crate::backend::PageInfo;

/// Rectangle aligné sur les axes (`x0 ≤ x1`, `y0 ≤ y1`), en points sauf mention contraire.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RectF {
    /// Gauche.
    pub x0: f32,
    /// Haut (y vers le bas) ou bas (y vers le haut) selon l'espace.
    pub y0: f32,
    /// Droite.
    pub x1: f32,
    /// Bas ou haut.
    pub y1: f32,
}

impl RectF {
    /// Construit un rectangle normalisé.
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        RectF { x0: x0.min(x1), y0: y0.min(y1), x1: x0.max(x1), y1: y0.max(y1) }
    }
    /// Rectangle origine + taille.
    pub fn from_xywh(x: f32, y: f32, w: f32, h: f32) -> Self {
        RectF::new(x, y, x + w, y + h)
    }
    /// Largeur.
    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }
    /// Hauteur.
    pub fn height(&self) -> f32 {
        self.y1 - self.y0
    }
    /// Centre.
    pub fn center(&self) -> (f32, f32) {
        ((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5)
    }
    /// Vrai si vide.
    pub fn is_empty(&self) -> bool {
        self.x1 <= self.x0 || self.y1 <= self.y0
    }
    /// Contient le point.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }
    /// Intersection (éventuellement vide).
    pub fn intersect(&self, o: &RectF) -> RectF {
        RectF { x0: self.x0.max(o.x0), y0: self.y0.max(o.y0), x1: self.x1.min(o.x1), y1: self.y1.min(o.y1) }
    }
    /// Vrai si les rectangles se chevauchent.
    pub fn intersects(&self, o: &RectF) -> bool {
        !self.intersect(o).is_empty()
    }
    /// Union.
    pub fn union(&self, o: &RectF) -> RectF {
        RectF { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }
    /// Agrandit de `d` de chaque côté.
    pub fn inflate(&self, d: f32) -> RectF {
        RectF { x0: self.x0 - d, y0: self.y0 - d, x1: self.x1 + d, y1: self.y1 + d }
    }
    /// Conversion depuis le `Rect` du modèle.
    pub fn from_model(r: &Rect) -> Self {
        RectF::from_xywh(r.origin.x, r.origin.y, r.size.width, r.size.height)
    }
    /// Conversion vers le `Rect` du modèle.
    pub fn to_model(&self) -> Rect {
        Rect {
            origin: nb_model::values::Point::new(self.x0, self.y0),
            size: Size::new(self.width(), self.height()),
        }
    }
}

/// Transformation affine `[a b c d e f]` : `x' = a·x + c·y + e`, `y' = b·x + d·y + f`
/// (convention PDF).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine(pub [f64; 6]);

impl Default for Affine {
    fn default() -> Self {
        Affine::IDENTITY
    }
}

impl Affine {
    /// Identité.
    pub const IDENTITY: Affine = Affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// Translation.
    pub fn translate(tx: f64, ty: f64) -> Self {
        Affine([1.0, 0.0, 0.0, 1.0, tx, ty])
    }
    /// Mise à l'échelle.
    pub fn scale(sx: f64, sy: f64) -> Self {
        Affine([sx, 0.0, 0.0, sy, 0.0, 0.0])
    }
    /// Rotation (radians, sens trigonométrique dans un repère y vers le haut).
    pub fn rotate(a: f64) -> Self {
        let (s, c) = a.sin_cos();
        Affine([c, s, -s, c, 0.0, 0.0])
    }
    /// `self ∘ other` : applique `other` puis `self`.
    pub fn then_after(&self, other: &Affine) -> Affine {
        let [a, b, c, d, e, f] = self.0;
        let [a2, b2, c2, d2, e2, f2] = other.0;
        Affine([
            a * a2 + c * b2,
            b * a2 + d * b2,
            a * c2 + c * d2,
            b * c2 + d * d2,
            a * e2 + c * f2 + e,
            b * e2 + d * f2 + f,
        ])
    }
    /// Applique `self` puis `next`.
    pub fn then(&self, next: &Affine) -> Affine {
        next.then_after(self)
    }
    /// Image d'un point.
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }
    /// Image d'un point `f32`.
    pub fn apply_f32(&self, x: f32, y: f32) -> (f32, f32) {
        let (x, y) = self.apply(x as f64, y as f64);
        (x as f32, y as f32)
    }
    /// Inverse (si inversible).
    pub fn invert(&self) -> Option<Affine> {
        let [a, b, c, d, e, f] = self.0;
        let det = a * d - b * c;
        if det.abs() < 1e-12 {
            return None;
        }
        let ia = d / det;
        let ib = -b / det;
        let ic = -c / det;
        let id = a / det;
        Some(Affine([ia, ib, ic, id, -(ia * e + ic * f), -(ib * e + id * f)]))
    }
    /// Boîte englobante de l'image d'un rectangle.
    pub fn map_rect(&self, r: &RectF) -> RectF {
        let pts = [
            self.apply_f32(r.x0, r.y0),
            self.apply_f32(r.x1, r.y0),
            self.apply_f32(r.x0, r.y1),
            self.apply_f32(r.x1, r.y1),
        ];
        let mut out = RectF { x0: f32::MAX, y0: f32::MAX, x1: f32::MIN, y1: f32::MIN };
        for (x, y) in pts {
            out.x0 = out.x0.min(x);
            out.y0 = out.y0.min(y);
            out.x1 = out.x1.max(x);
            out.y1 = out.y1.max(y);
        }
        out
    }
    /// Facteur d'échelle moyen (racine du déterminant).
    pub fn scale_factor(&self) -> f64 {
        let [a, b, c, d, _, _] = self.0;
        (a * d - b * c).abs().sqrt()
    }
    /// Décompose une transformation « quart de tour + échelle uniforme + translation »
    /// (sans miroir) : `(quarts de tour dans le sens horaire, échelle, tx, ty)`.
    pub fn as_quarter_turn(&self) -> Option<(u8, f64, f64, f64)> {
        let [a, b, c, d, e, f] = self.0;
        let eps = 1e-6 * (a.abs() + b.abs() + c.abs() + d.abs()).max(1e-9);
        if b.abs() < eps && c.abs() < eps && (a - d).abs() < eps && a > 0.0 {
            Some((0, a, e, f))
        } else if a.abs() < eps && d.abs() < eps && (b - (-c)).abs() < eps && b > 0.0 {
            // (x, y) → (−s·y, s·x) : quart de tour horaire en repère y vers le bas.
            Some((1, b, e, f))
        } else if b.abs() < eps && c.abs() < eps && (a - d).abs() < eps && a < 0.0 {
            Some((2, -a, e, f))
        } else if a.abs() < eps && d.abs() < eps && (b - (-c)).abs() < eps && b < 0.0 {
            Some((3, -b, e, f))
        } else {
            None
        }
    }
}

/// Transformation d'un quart de tour horaire `q` (0..=3) d'un rectangle `w × h` (repère y vers le
/// bas) vers son rectangle tourné (taille échangée si `q` est impair).
pub fn quarter_turn(q: u8, w: f32, h: f32) -> Affine {
    let (w, h) = (w as f64, h as f64);
    match q % 4 {
        0 => Affine::IDENTITY,
        // (x, y) → (h − y, x)
        1 => Affine([0.0, 1.0, -1.0, 0.0, h, 0.0]),
        // (x, y) → (w − x, h − y)
        2 => Affine([-1.0, 0.0, 0.0, -1.0, w, h]),
        // (x, y) → (y, w − x)
        _ => Affine([0.0, -1.0, 1.0, 0.0, 0.0, w]),
    }
}

/// Taille affichée d'une page de note : la taille stockée, échangée pour un quart de tour impair.
pub fn displayed_size(bg: &PageBackground) -> Size {
    if bg.quarter_turns % 2 == 1 {
        Size::new(bg.size.height, bg.size.width)
    } else {
        bg.size
    }
}

/// Placement d'une page PDF dans une page de note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Espace de page rendue (pt) → espace de la page de note affichée (pt).
    pub transform: Affine,
    /// Partie visible de la page PDF, dans l'espace de la page de note affichée.
    pub clip: RectF,
    /// Taille affichée de la page de note.
    pub page_size: Size,
}

/// Boîte de référence (espace de page rendue) ajustée dans la page de note : la MediaBox pour
/// `DownscaleMaxBox`, la CropBox visible sinon.
///
/// `PdfPageSource::crop_boxes` (une **taille** par page consommée, comme `CropBoxes` de `.ntb`)
/// sert à dimensionner les pages sans ouvrir le PDF ; la boîte effective est relue dans le PDF
/// au rendu.
pub fn reference_box(layout: PdfLayout, info: &PageInfo) -> RectF {
    let (w, h) = info.rendered_size();
    match layout {
        PdfLayout::DownscaleMaxBox => info.media_box_rendered(),
        PdfLayout::FitCropBox | PdfLayout::DownscaleCropBox => RectF::from_xywh(0.0, 0.0, w, h),
    }
}

/// Taille de page de note conseillée pour une page PDF (taille de la boîte de référence).
pub fn natural_page_size(layout: PdfLayout, info: &PageInfo) -> Size {
    let b = reference_box(layout, info);
    Size::new(b.width(), b.height())
}

/// Calcule le placement d'une page PDF dans une page de note.
///
/// * `FitCropBox` (défaut) : la boîte de référence est mise à l'échelle pour tenir dans la page
///   (proportions gardées), puis centrée ;
/// * `DownscaleCropBox`, `DownscaleMaxBox` : même chose, mais sans jamais agrandir (échelle ≤ 1).
///
/// La rotation de la page de note (`quarter_turns`) s'applique ensuite à l'ensemble.
pub fn placement(bg: &PageBackground, info: &PageInfo) -> Option<Placement> {
    let src = bg.pdf.as_ref()?;
    let rendered = info.rendered_size();
    let b = reference_box(src.layout, info);
    let (pw, ph) = (bg.size.width.max(1e-3), bg.size.height.max(1e-3));
    let fit = (pw / b.width().max(1e-3)).min(ph / b.height().max(1e-3));
    let s = match src.layout {
        PdfLayout::FitCropBox => fit,
        PdfLayout::DownscaleCropBox | PdfLayout::DownscaleMaxBox => fit.min(1.0),
    };
    let tx = (pw - b.width() * s) * 0.5 - b.x0 * s;
    let ty = (ph - b.height() * s) * 0.5 - b.y0 * s;
    let inner = Affine([s as f64, 0.0, 0.0, s as f64, tx as f64, ty as f64]);
    let rot = quarter_turn(bg.quarter_turns, pw, ph);
    let transform = inner.then(&rot);
    let visible = RectF::from_xywh(0.0, 0.0, rendered.0, rendered.1).intersect(&b);
    let page_size = displayed_size(bg);
    let clip = transform.map_rect(&visible).intersect(&RectF::from_xywh(0.0, 0.0, page_size.width, page_size.height));
    Some(Placement { transform, clip, page_size })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_model::values::{AssetMeta, PdfPageSource};

    fn bg(layout: PdfLayout, size: Size, q: u8) -> PageBackground {
        PageBackground {
            paper: None,
            pdf: Some(PdfPageSource { meta: AssetMeta::default(), layout, ..Default::default() }),
            quarter_turns: q,
            size,
            margins: Default::default(),
        }
    }

    fn info(w: f32, h: f32) -> PageInfo {
        PageInfo { media_box: RectF::new(0.0, 0.0, w, h), crop_box: RectF::new(0.0, 0.0, w, h), rotate: 0 }
    }

    #[test]
    fn affine_compose_and_invert() {
        let a = Affine::scale(2.0, 3.0).then(&Affine::translate(5.0, 7.0));
        assert_eq!(a.apply(1.0, 1.0), (7.0, 10.0));
        let i = a.invert().unwrap();
        let (x, y) = i.apply(7.0, 10.0);
        assert!((x - 1.0).abs() < 1e-9 && (y - 1.0).abs() < 1e-9);
    }

    #[test]
    fn quarter_turns_map_corners() {
        let r = quarter_turn(1, 100.0, 50.0);
        assert_eq!(r.apply(0.0, 0.0), (50.0, 0.0));
        assert_eq!(r.apply(100.0, 50.0), (0.0, 100.0));
        assert_eq!(r.as_quarter_turn().unwrap().0, 1);
        assert_eq!(quarter_turn(3, 100.0, 50.0).as_quarter_turn().unwrap().0, 3);
        assert_eq!(quarter_turn(2, 100.0, 50.0).as_quarter_turn().unwrap().0, 2);
    }

    #[test]
    fn fit_and_downscale() {
        // Page PDF 300 × 400 dans une page 600 × 800 : FitCropBox agrandit ×2, Downscale non.
        let fit = placement(&bg(PdfLayout::FitCropBox, Size::new(600.0, 800.0), 0), &info(300.0, 400.0)).unwrap();
        assert_eq!(fit.transform.apply(300.0, 400.0), (600.0, 800.0));
        let down = placement(&bg(PdfLayout::DownscaleCropBox, Size::new(600.0, 800.0), 0), &info(300.0, 400.0)).unwrap();
        assert_eq!(down.transform.apply(0.0, 0.0), (150.0, 200.0));
        assert_eq!(down.clip, RectF::new(150.0, 200.0, 450.0, 600.0));
        // Réduction : 1200 × 800 dans 600 × 800 → ×0,5 centré verticalement.
        let red = placement(&bg(PdfLayout::DownscaleCropBox, Size::new(600.0, 800.0), 0), &info(1200.0, 800.0)).unwrap();
        assert_eq!(red.transform.apply(0.0, 0.0), (0.0, 200.0));
    }

    #[test]
    fn max_box_and_rotation() {
        // MediaBox 400 × 400, CropBox (100, 100)–(300, 300) : la page de note fait 400 × 400 et la
        // partie visible est centrée.
        let i = PageInfo { media_box: RectF::new(0.0, 0.0, 400.0, 400.0), crop_box: RectF::new(100.0, 100.0, 300.0, 300.0), rotate: 0 };
        assert_eq!(natural_page_size(PdfLayout::DownscaleMaxBox, &i), Size::new(400.0, 400.0));
        let p = placement(&bg(PdfLayout::DownscaleMaxBox, Size::new(400.0, 400.0), 0), &i).unwrap();
        assert_eq!(p.transform.apply(0.0, 0.0), (100.0, 100.0));
        assert_eq!(p.clip, RectF::new(100.0, 100.0, 300.0, 300.0));
        // Quart de tour : page affichée 400 × 450.
        let r = placement(&bg(PdfLayout::FitCropBox, Size::new(450.0, 400.0), 1), &info(450.0, 400.0)).unwrap();
        assert_eq!((r.page_size.width, r.page_size.height), (400.0, 450.0));
        assert_eq!(r.transform.apply(0.0, 0.0), (400.0, 0.0));
    }
}
