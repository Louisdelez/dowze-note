//! Import Notability `.note` (et `.nbn` fourni sous forme de ZIP), implémenté
//! d'après la spécification de `docs/FORMATS_NOTABILITY.md` (§2 et §3).
//!
//! Le `.note` est un ZIP contenant un dossier paquet. `Session.plist` est une
//! archive à clés (NSKeyedArchiver / GLKeyedArchiver) qui décrit **un seul
//! canevas vertical continu** de largeur `W` ; on le découpe en pages de
//! hauteur `W × 21/16` (ou selon le papier / les fonds PDF), puis on met tout à
//! l'échelle pour que la largeur `W` corresponde à une largeur de page Dowze Note
//! (612 pt pour Lettre US).
//!
//! Ce module contient aussi les briques communes réutilisées par l'importeur
//! `.ntb` (`crate::ntb`) : géométrie de page, conversion des traits, mise en
//! page heuristique du texte fluide, échantillonnage des courbes de Bézier.

use crate::{ImportError, Result};
use dowze_note_core::{
    Asset, Color, Element, ImageEl, InkKind, Note, Page, PageBackground, Paper, PaperColor, PaperSize, PaperStyle, Point,
    Rect, ShapeKind, Stroke, TextBox,
};
use plist::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Cursor, Read};

// ===========================================================================
// Briques communes (.note et .ntb)
// ===========================================================================

/// Nombre d'échantillons par segment de Bézier cubique lors de la conversion
/// en polyligne.
pub(crate) const SAMPLES_PER_SEGMENT: usize = 8;

/// Garde-fou : nombre maximal de pages créées pour une note (coordonnées
/// aberrantes ⇒ on ne crée pas des milliers de pages vides).
const MAX_PAGES: usize = 2000;

/// Décalage horizontal des coordonnées `.note` : `W × 5/192` (§3.5).
pub(crate) fn x_shift(w: f32) -> f32 {
    w * 5.0 / 192.0
}

/// Lit des `f32` petit-boutistes.
pub(crate) fn f32s(b: &[u8]) -> Vec<f32> {
    b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

/// Lit des `i32` petit-boutistes.
pub(crate) fn i32s(b: &[u8]) -> Vec<i32> {
    b.as_chunks::<4>().0.iter().map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

/// Décodage manuel d'un flottant IEEE 754 binary16 (demi-précision).
pub fn f16_to_f32(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = ((h >> 10) & 0x1f) as i32;
    let mant = (h & 0x3ff) as f32;
    let v = match exp {
        0 => mant * 2f32.powi(-24),
        31 => {
            if mant == 0.0 {
                f32::INFINITY
            } else {
                f32::NAN
            }
        }
        e => (1.0 + mant / 1024.0) * 2f32.powi(e - 15),
    };
    sign * v
}

/// Point brut en unités source, avec un multiplicateur de largeur `m`
/// (1 = largeur nominale du trait).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RawPt {
    pub x: f32,
    pub y: f32,
    pub m: f32,
}

impl RawPt {
    pub fn new(x: f32, y: f32, m: f32) -> Self {
        Self { x, y, m }
    }
    fn lerp(&self, o: &RawPt, t: f32) -> RawPt {
        RawPt { x: self.x + (o.x - self.x) * t, y: self.y + (o.y - self.y) * t, m: self.m + (o.m - self.m) * t }
    }
}

/// Évalue une cubique de Bézier.
pub(crate) fn cubic_at(p0: (f32, f32), c1: (f32, f32), c2: (f32, f32), p1: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (a * p0.0 + b * c1.0 + c * c2.0 + d * p1.0, a * p0.1 + b * c1.1 + c * c2.1 + d * p1.1)
}

/// Ajoute à `out` les échantillons `t = 1/n .. 1` d'une cubique (le point de
/// départ est supposé déjà présent). La largeur est interpolée linéairement.
pub(crate) fn sample_cubic(out: &mut Vec<RawPt>, p0: RawPt, c1: (f32, f32), c2: (f32, f32), p1: RawPt) {
    for i in 1..=SAMPLES_PER_SEGMENT {
        let t = i as f32 / SAMPLES_PER_SEGMENT as f32;
        let (x, y) = cubic_at((p0.x, p0.y), c1, c2, (p1.x, p1.y), t);
        out.push(RawPt::new(x, y, p0.m + (p1.m - p0.m) * t));
    }
}

/// Élévation d'une quadratique (P0, C, P1) en cubique : points de contrôle.
pub(crate) fn quad_to_cubic(p0: (f32, f32), c: (f32, f32), p1: (f32, f32)) -> ((f32, f32), (f32, f32)) {
    (
        (p0.0 + 2.0 / 3.0 * (c.0 - p0.0), p0.1 + 2.0 / 3.0 * (c.1 - p0.1)),
        (p1.0 + 2.0 / 3.0 * (c.0 - p1.0), p1.1 + 2.0 / 3.0 * (c.1 - p1.1)),
    )
}

/// Ellipse échantillonnée (centre, demi-axes, rotation en radians).
pub(crate) fn ellipse_pts(cx: f32, cy: f32, rx: f32, ry: f32, rot: f32) -> Vec<RawPt> {
    let n = 64;
    let (s, c) = rot.sin_cos();
    (0..=n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (x, y) = (rx * a.cos(), ry * a.sin());
            RawPt::new(cx + x * c - y * s, cy + x * s + y * c, 1.0)
        })
        .collect()
}

/// Outil Notability → outil Dowze Note.
pub(crate) fn kind_from_note_style(style: u8) -> Option<InkKind> {
    match style {
        4 => Some(InkKind::Highlighter),
        5 => Some(InkKind::Pencil),
        6 => None, // non exporté
        _ => Some(InkKind::Pen),
    }
}

/// Multiplicateur de largeur d'un échantillon (formules indicatives de §3.6).
pub(crate) fn width_multiplier(kind: InkKind, force: f32, frac: f32) -> f32 {
    let force = if force.is_finite() && force > 0.0 { force } else { 1.0 };
    let frac = if frac.is_finite() && frac > 0.0 { frac } else { 1.0 };
    match kind {
        InkKind::Pencil => frac * (0.38 + 0.30 * force.clamp(0.0, 2.5).sqrt()) / 0.68,
        InkKind::Highlighter => 1.0,
        _ => frac * force.clamp(0.2, 2.5).sqrt(),
    }
}

/// Trait intermédiaire, en unités source (avant découpage en pages).
#[derive(Debug, Clone)]
pub(crate) struct RawStroke {
    pub kind: InkKind,
    pub color: Color,
    /// Largeur nominale en unités source (transformations déjà appliquées).
    pub width: f32,
    pub pts: Vec<RawPt>,
    pub dashed: bool,
    pub shape: Option<ShapeKind>,
    /// Ordre de superposition.
    pub z: f64,
    pub created: i64,
}

/// Convertit une polyligne brute en trait Dowze Note. `map` transforme un point
/// source en point de page (points typographiques) et `scale` est le facteur
/// d'échelle source → points.
///
/// La pression Dowze Note (0..1) est choisie pour que la largeur rendue par
/// `dowze_note_core::ink::width_at` reproduise `largeur × m` : pression 0,5 ⇔ m = 1.
pub(crate) fn make_stroke(raw: &RawStroke, pts: &[RawPt], map: impl Fn(f32, f32) -> (f32, f32), scale: f32) -> Stroke {
    let mut s = Stroke::new(raw.kind, raw.color, raw.width * scale);
    s.dashed = raw.dashed;
    s.shape = raw.shape;
    s.created = raw.created;
    if raw.kind == InkKind::Highlighter {
        // Dowze Note applique déjà sa propre opacité de surligneur (0,38), proche
        // de l'alpha Notability (0x6B ≈ 0,42) : on garde une couleur opaque.
        s.color.a = 255;
    }
    let fixed = raw.shape.is_some() || raw.dashed || raw.kind == InkKind::Highlighter;
    let curve = match raw.kind {
        InkKind::Pen => Some((0.32, 1.05)),
        InkKind::Pencil => Some((0.55, 0.7)),
        InkKind::Ballpoint => Some((0.85, 0.3)),
        _ => None,
    };
    let (a, b) = if fixed { (0.0, 0.0) } else { curve.unwrap_or((0.0, 0.0)) };
    let mid = a + b * 0.5;
    if b > 0.0 {
        s.width = raw.width * scale / mid;
    }
    s.width = s.width.max(0.05);
    s.points = pts
        .iter()
        .map(|p| {
            let (x, y) = map(p.x, p.y);
            let pressure = if b > 0.0 { ((p.m * mid - a) / b).clamp(0.0, 1.0) } else { 0.5 };
            Point::with_pressure(x, y, pressure)
        })
        .collect();
    s
}

/// Géométrie d'une page Dowze Note choisie pour une page source `w × h`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PageGeom {
    pub size: PaperSize,
    pub landscape: bool,
    pub width_pt: f32,
    pub height_pt: f32,
}

/// Choisit le format Dowze Note le plus fidèle pour une page source `w × h`
/// (unités quelconques) : même rapport d'aspect, largeur d'un format standard.
///
/// - rapport d'un format standard (±0,5 %) → ce format ;
/// - page native Notability `W × W·21/16` → Lettre US (612 × 803,25 pt, la
///   hauteur effective dépasse légèrement 792 : rien n'est rogné) ;
/// - autre portrait → `Infinite` (612 pt de large, hauteur explicite) ;
/// - paysage → format paysage au rapport le plus proche.
pub(crate) fn page_geometry(w: f32, h: f32) -> PageGeom {
    let (w, h) = if w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite() { (w, h) } else { (612.0, 792.0) };
    let aspect = h / w;
    let std_sizes = [PaperSize::Letter, PaperSize::A4, PaperSize::A5, PaperSize::Legal];
    if h >= w {
        for s in std_sizes {
            let (sw, sh) = s.dimensions();
            if ((sh / sw) / aspect - 1.0).abs() < 0.005 {
                return PageGeom { size: s, landscape: false, width_pt: sw, height_pt: sw * aspect };
            }
        }
        if (1.28..=1.34).contains(&aspect) {
            return PageGeom { size: PaperSize::Letter, landscape: false, width_pt: 612.0, height_pt: 612.0 * aspect };
        }
        PageGeom { size: PaperSize::Infinite, landscape: false, width_pt: 612.0, height_pt: 612.0 * aspect }
    } else {
        let mut cands: Vec<(PaperSize, bool, f32, f32)> =
            std_sizes.iter().map(|s| (*s, true, s.dimensions().1, s.dimensions().0)).collect();
        let (sw, sh) = PaperSize::Slide.dimensions();
        cands.push((PaperSize::Slide, false, sw, sh));
        let best = cands
            .into_iter()
            .min_by(|x, y| {
                let dx = ((x.3 / x.2) / aspect - 1.0).abs();
                let dy = ((y.3 / y.2) / aspect - 1.0).abs();
                dx.partial_cmp(&dy).unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or((PaperSize::Letter, true, 792.0, 612.0));
        PageGeom { size: best.0, landscape: best.1, width_pt: best.2, height_pt: best.2 * aspect }
    }
}

/// Couleur de papier Dowze Note la plus proche d'une couleur RGB.
pub(crate) fn nearest_paper_color(c: Color) -> PaperColor {
    PaperColor::ALL
        .iter()
        .copied()
        .min_by_key(|p| {
            let f = p.fill();
            let d = |a: u8, b: u8| (a as i32 - b as i32).pow(2);
            d(f.r, c.r) + d(f.g, c.g) + d(f.b, c.b)
        })
        .unwrap_or(PaperColor::White)
}

/// Apparence du papier d'une page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PaperLook {
    pub style: PaperStyle,
    pub color: PaperColor,
    /// Espacement des lignes en points Dowze Note (0 = défaut du style).
    pub spacing: f32,
}

impl Default for PaperLook {
    fn default() -> Self {
        Self { style: PaperStyle::Blank, color: PaperColor::White, spacing: 0.0 }
    }
}

/// Bande de canevas correspondant à une page Dowze Note.
#[derive(Debug, Clone)]
pub(crate) struct Band {
    /// Haut de la bande en unités source (cumulées pour le `.ntb`).
    pub top: f32,
    /// Hauteur en unités source.
    pub height: f32,
    /// Échelle unités source → points.
    pub scale: f32,
    pub geom: PageGeom,
    pub look: PaperLook,
    pub background: Option<PageBackground>,
    pub bookmarked: bool,
}

impl Band {
    pub fn bottom(&self) -> f32 {
        self.top + self.height
    }
}

/// Liste de bandes, extensible par des pages « natives » à la demande.
#[derive(Debug, Clone)]
pub(crate) struct Bands {
    pub list: Vec<Band>,
    /// Gabarit d'une page native (hauteur source, géométrie, papier).
    pub native_height: f32,
    pub native_geom: PageGeom,
    pub native_look: PaperLook,
    /// Décalage x ajouté avant la mise à l'échelle (`W × 5/192` en `.note`).
    pub x_shift: f32,
}

impl Bands {
    pub fn new(native_w: f32, native_h: f32, look: PaperLook, x_shift: f32) -> Self {
        let geom = page_geometry(native_w, native_h);
        Self { list: Vec::new(), native_height: native_h.max(1.0), native_geom: geom, native_look: look, x_shift }
    }
    fn native_scale(&self, native_w: f32) -> f32 {
        self.native_geom.width_pt / native_w.max(1.0)
    }
    /// Ajoute une page native.
    pub fn push_native(&mut self, native_w: f32) {
        let top = self.list.last().map(|b| b.bottom()).unwrap_or(0.0);
        self.list.push(Band {
            top,
            height: self.native_height,
            scale: self.native_scale(native_w),
            geom: self.native_geom,
            look: self.native_look,
            background: None,
            bookmarked: false,
        });
    }
    pub fn bottom(&self) -> f32 {
        self.list.last().map(|b| b.bottom()).unwrap_or(0.0)
    }
    /// Index de la bande qui contient `y`. Si `extend`, crée les pages
    /// natives manquantes ; sinon renvoie `None` au-delà de la dernière.
    pub fn index_for(&mut self, y: f32, native_w: f32, extend: bool) -> Option<usize> {
        if !y.is_finite() {
            return None;
        }
        if self.list.is_empty() {
            self.push_native(native_w);
        }
        if extend {
            while y >= self.bottom() && self.list.len() < MAX_PAGES {
                self.push_native(native_w);
            }
        }
        if y < 0.0 {
            return Some(0);
        }
        self.list.iter().position(|b| y < b.bottom()).or(if extend { Some(self.list.len() - 1) } else { None })
    }
    /// Source → page pour la bande `i`.
    pub fn map(&self, i: usize, x: f32, y: f32) -> (f32, f32) {
        let b = &self.list[i];
        ((x + self.x_shift) * b.scale, (y - b.top) * b.scale)
    }
}

/// Découpe une polyligne source aux frontières de pages (le point frontière
/// est dupliqué dans les deux morceaux).
pub(crate) fn split_by_band(pts: &[RawPt], bands: &mut Bands, native_w: f32) -> Vec<(usize, Vec<RawPt>)> {
    let mut out = Vec::new();
    let Some(first) = pts.first() else { return out };
    let Some(mut cur_band) = bands.index_for(first.y, native_w, true) else { return out };
    let mut cur = vec![*first];
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let Some(bb) = bands.index_for(b.y, native_w, true) else { continue };
        if bb != cur_band {
            let band = &bands.list[cur_band];
            let boundary = if bb > cur_band { band.bottom() } else { band.top };
            let dy = b.y - a.y;
            let t = if dy.abs() > 1e-6 { ((boundary - a.y) / dy).clamp(0.0, 1.0) } else { 0.5 };
            let mid = a.lerp(&b, t);
            cur.push(mid);
            out.push((cur_band, std::mem::take(&mut cur)));
            cur.push(mid);
            cur_band = bb;
        }
        cur.push(b);
    }
    out.push((cur_band, cur));
    out
}

/// Style d'un caractère de texte.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CharStyle {
    pub font: String,
    /// Taille en unités source.
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub color: Color,
    pub line_spacing: f32,
    /// Niveau de retrait (listes).
    pub indent: u8,
    /// Décoration de liste : 0 aucune, 1 puce, 2 numérotée.
    pub list: u8,
}

impl Default for CharStyle {
    fn default() -> Self {
        Self {
            font: "Helvetica Neue".into(),
            size: 12.0,
            bold: false,
            italic: false,
            underline: false,
            color: Color::rgb(0, 0, 0),
            line_spacing: 1.0,
            indent: 0,
            list: 0,
        }
    }
}

impl CharStyle {
    /// Applique un nom de police PostScript (`AmericanTypewriter-Bold`) :
    /// famille lisible et drapeaux gras / italique.
    pub fn set_font_name(&mut self, name: &str) {
        let lower = name.to_lowercase();
        if lower.contains("bold") || lower.contains("heavy") || lower.contains("black") {
            self.bold = true;
        }
        if lower.contains("italic") || lower.contains("oblique") {
            self.italic = true;
        }
        self.font = font_family(name);
    }
}

/// `HelveticaNeue-Bold` → `Helvetica Neue` ; `Helvetica Neue` inchangé.
pub(crate) fn font_family(name: &str) -> String {
    let base = name.split('-').next().unwrap_or(name).trim();
    if base.contains(' ') {
        return base.to_string();
    }
    let mut out = String::new();
    let chars: Vec<char> = base.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && c.is_uppercase() && chars[i - 1].is_lowercase() {
            out.push(' ');
        }
        out.push(*c);
    }
    if out.is_empty() {
        "sans-serif".into()
    } else {
        out
    }
}

/// Crée une boîte de texte Dowze Note avec un style.
pub(crate) fn text_box(rect: Rect, text: String, st: &CharStyle, scale: f32) -> TextBox {
    let mut t = TextBox::new(rect.x, rect.y);
    t.rect = rect;
    t.text = text;
    t.font_size = (st.size * scale).max(1.0);
    t.color = st.color;
    t.bold = st.bold;
    t.italic = st.italic;
    t.underline = st.underline;
    t.font = st.font.clone();
    t
}

/// Paramètres de mise en page du texte fluide (unités source).
#[derive(Debug, Clone, Copy)]
pub(crate) struct FlowParams {
    /// Marge gauche (avant le décalage de bande).
    pub left: f32,
    /// Largeur disponible.
    pub width: f32,
    /// Haut du texte dans la première page.
    pub top: f32,
    /// Pas des lignes du papier si le texte s'aligne dessus.
    pub snap: Option<f32>,
    /// Retrait par niveau de liste.
    pub indent: f32,
}

/// Préfixe d'une puce ou d'un numéro de liste (niveau, numéro base 1).
fn list_prefix(kind: u8, level: usize, n: u32) -> String {
    if kind == 1 {
        // « – » plutôt que « ◦ » : présent dans toutes les polices PDF standard.
        return if level.is_multiple_of(2) { "•".into() } else { "–".into() };
    }
    let letter = |base: u8| {
        let mut v = n.max(1) - 1;
        let mut out = Vec::new();
        loop {
            out.push((base + (v % 26) as u8) as char);
            if v < 26 {
                break;
            }
            v = v / 26 - 1;
        }
        out.iter().rev().collect::<String>()
    };
    match level % 3 {
        0 => format!("{n}."),
        1 => format!("{}.", letter(b'A')),
        _ => format!("{}.", letter(b'a')),
    }
}

/// Mise en page heuristique du texte fluide (§3.7) : une boîte par ligne
/// logique, interligne `taille × 1,1641 × interligne` (arrondi au pas des
/// lignes du papier si le texte s'y aligne), retour à la ligne estimé (largeur
/// moyenne d'un caractère ≈ 0,5 × taille), retrait et puces / numéros de
/// liste. Le texte commence à `top` dans la première bande et passe à la page
/// suivante quand une ligne déborde. Renvoie `(bande, boîte)`.
pub(crate) fn layout_flow_text(chars: &[(char, CharStyle)], bands: &mut Bands, native_w: f32, fp: FlowParams) -> Vec<(usize, TextBox)> {
    let mut out = Vec::new();
    let mut y = fp.top;
    let mut counters = [0u32; 16];
    type Line<'c> = (Vec<&'c (char, CharStyle)>, Option<&'c CharStyle>);
    let mut lines: Vec<Line> = Vec::new();
    let mut cur: Vec<&(char, CharStyle)> = Vec::new();
    for item in chars {
        if item.0 == '\n' || item.0 == '\u{2028}' || item.0 == '\u{2029}' {
            lines.push((std::mem::take(&mut cur), Some(&item.1)));
        } else if item.0 != '\r' {
            cur.push(item);
        }
    }
    if !cur.is_empty() {
        lines.push((cur, None));
    }
    for (line, nl_style) in lines {
        let text: String = line.iter().map(|(c, _)| *c).collect();
        let style = line
            .iter()
            .find(|(c, _)| !c.is_whitespace())
            .map(|(_, s)| s.clone())
            .or_else(|| nl_style.cloned())
            .unwrap_or_default();
        let mut lh = style.size.max(1.0) * 1.1641 * style.line_spacing.clamp(0.5, 4.0);
        if let Some(step) = fp.snap.filter(|s| *s > 1.0) {
            lh = (lh / step).ceil().max(1.0) * step;
        }
        let mut trimmed = text.trim_end().to_string();
        let level = (style.indent as usize).min(counters.len() - 1);
        if trimmed.trim().is_empty() {
            counters = [0; 16];
        } else if style.list == 2 || style.list == 1 {
            if style.list == 2 {
                counters[level] += 1;
            }
            for c in counters.iter_mut().skip(level + 1) {
                *c = 0;
            }
            trimmed = format!("{} {}", list_prefix(style.list, level, counters[level]), trimmed.trim_start());
        } else {
            counters = [0; 16];
        }
        let x = fp.left + fp.indent * level as f32;
        let width = (fp.width - fp.indent * level as f32).max(fp.width * 0.2);
        let n_chars = trimmed.chars().count();
        let per_line = ((width / (style.size.max(1.0) * 0.5)).floor() as usize).max(1);
        let n_visual = if n_chars == 0 { 1 } else { n_chars.div_ceil(per_line) };
        let h = lh * n_visual as f32;
        if let Some(mut bi) = bands.index_for(y, native_w, true) {
            // Une ligne qui déborde passe en haut de la page suivante.
            if y + lh > bands.list[bi].bottom() {
                let next_top = bands.list[bi].bottom();
                if let Some(nb) = bands.index_for(next_top + 0.01, native_w, true) {
                    if nb != bi {
                        bi = nb;
                        y = next_top + fp.top;
                    }
                }
            }
            if !trimmed.trim().is_empty() {
                let (x0, y0) = bands.map(bi, x, y);
                let scale = bands.list[bi].scale;
                let rect = Rect::new(x0, y0, width * scale, h * scale);
                out.push((bi, text_box(rect, trimmed, &style, scale)));
            }
        }
        y += h;
    }
    out
}

/// Élément placé en attente de tri : `(bande, couche, z, élément)`.
/// Couches : 0 = médias et texte, 1 = surligneur, 2 = encre.
pub(crate) type Placed = (usize, u8, f64, Element);

pub(crate) fn layer_of(kind: InkKind) -> u8 {
    if kind == InkKind::Highlighter {
        1
    } else {
        2
    }
}

/// Assemble les pages Dowze Note à partir des bandes et des éléments placés.
pub(crate) fn build_pages(bands: &Bands, mut placed: Vec<Placed>) -> Vec<Page> {
    placed.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal)));
    let mut pages: Vec<Page> = bands
        .list
        .iter()
        .map(|b| {
            let paper = Paper {
                style: b.look.style,
                size: b.geom.size,
                color: b.look.color,
                landscape: b.geom.landscape,
                spacing: b.look.spacing,
            };
            let mut p = Page::new(paper);
            p.height = b.geom.height_pt;
            p.background = b.background.clone();
            p.bookmarked = b.bookmarked;
            p
        })
        .collect();
    if pages.is_empty() {
        pages.push(Page::new(Paper { style: PaperStyle::Blank, ..Paper::default() }));
    }
    for (bi, _, _, el) in placed {
        if let Some(p) = pages.get_mut(bi) {
            p.elements.push(el);
        }
    }
    pages
}

/// Pages PDF rastérisées, mises en cache par nom de fichier / empreinte.
/// Pages rendues d'un PDF : (asset PNG, largeur pt, hauteur pt).
type RenderedPdf = Vec<(Asset, f32, f32)>;

pub(crate) struct PdfCache {
    docs: HashMap<String, Option<RenderedPdf>>,
    used: BTreeMap<(String, usize), String>,
}

impl PdfCache {
    pub fn new() -> Self {
        Self { docs: HashMap::new(), used: BTreeMap::new() }
    }
    /// Page `index` (base 0) du PDF `key` : `(id d'asset, largeur pt, hauteur pt)`.
    /// L'asset n'est ajouté à la note qu'à la première utilisation.
    pub fn page(&mut self, key: &str, index: usize, bytes: impl FnOnce() -> Option<Vec<u8>>, note: &mut Note) -> Option<(String, f32, f32)> {
        let entry = self.docs.entry(key.to_string()).or_insert_with(|| {
            let data = bytes()?;
            let rendered = crate::pdf::render_pages(&data, 2.0, |_, _| {}).ok()?;
            let dims: Vec<(f32, f32)> = rendered.iter().map(|r| (r.width_pt, r.height_pt)).collect();
            Some(
                crate::pdf::pages_from_rendered(key, rendered)
                    .into_iter()
                    .zip(dims)
                    .map(|((_, asset), (w, h))| (asset, w, h))
                    .collect(),
            )
        });
        let pages = entry.as_ref()?;
        let (asset, w, h) = pages.get(index)?;
        let id = self.used.entry((key.to_string(), index)).or_insert_with(|| note.add_asset(asset.clone())).clone();
        Some((id, *w, *h))
    }
}

/// Paquet ZIP (`.note`, `.nbn` zippé ou `.ntb`) : lecture des entrées à la demande.
pub(crate) struct Package<'a> {
    zip: zip::ZipArchive<Cursor<&'a [u8]>>,
    pub names: Vec<String>,
    pub root: String,
}

impl<'a> Package<'a> {
    pub fn open(bytes: &'a [u8]) -> Result<Self> {
        let zip = zip::ZipArchive::new(Cursor::new(bytes))?;
        let names = zip.file_names().map(|s| s.to_string()).filter(|n| !n.starts_with("__MACOSX/")).collect();
        Ok(Self { zip, names, root: String::new() })
    }
    /// Lit une entrée par son nom exact dans le ZIP.
    pub fn read_exact(&mut self, name: &str) -> Option<Vec<u8>> {
        let mut f = self.zip.by_name(name).ok()?;
        let mut buf = Vec::with_capacity(f.size().min(256 << 20) as usize);
        f.read_to_end(&mut buf).ok()?;
        Some(buf)
    }
    /// Lit `racine/chemin`, sinon l'unique entrée qui se termine par `/chemin`.
    pub fn read(&mut self, rel: &str) -> Option<Vec<u8>> {
        let rel = rel.trim_start_matches('/');
        let full = format!("{}{}", self.root, rel);
        if self.names.contains(&full) {
            return self.read_exact(&full);
        }
        let suffix = format!("/{rel}");
        let cands: Vec<String> = self.names.iter().filter(|n| n.ends_with(&suffix) || *n == rel).cloned().collect();
        if cands.len() == 1 {
            return self.read_exact(&cands[0]);
        }
        None
    }
}

// ===========================================================================
// Archive à clés (NSKeyedArchiver / GLKeyedArchiver)
// ===========================================================================

/// Vue paresseuse d'une archive à clés : les `UID` sont résolus à la
/// navigation, sans copie des blobs ni risque de récursion infinie.
pub(crate) struct Archive {
    objects: Vec<Value>,
    top: Value,
}

impl Archive {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let v = Value::from_reader(Cursor::new(bytes))?;
        Self::from_value(v)
    }
    pub fn from_value(v: Value) -> Result<Self> {
        let Value::Dictionary(mut d) = v else { return Err(ImportError::Unsupported("archive à clés attendue".into())) };
        let objects = match d.remove("$objects") {
            Some(Value::Array(a)) => a,
            _ => return Err(ImportError::Unsupported("$objects absent".into())),
        };
        // `$top` : `root` (NSKeyedArchiver) ou `$0` (GLKeyedArchiver) — on prend la première valeur.
        let top = match d.remove("$top") {
            Some(Value::Dictionary(t)) => t.get("root").or_else(|| t.get("$0")).or_else(|| t.values().next()).cloned(),
            _ => None,
        }
        .ok_or_else(|| ImportError::Unsupported("$top absent".into()))?;
        Ok(Self { objects, top })
    }
    pub fn root(&self) -> Option<&Value> {
        self.deref(&self.top)
    }
    /// Résout un `UID` ; `UID(0)` et la chaîne `"$null"` valent `None`.
    pub fn deref<'v>(&'v self, v: &'v Value) -> Option<&'v Value> {
        let v = match v {
            Value::Uid(u) => {
                let n = u.get() as usize;
                if n == 0 {
                    return None;
                }
                self.objects.get(n)?
            }
            other => other,
        };
        match v {
            Value::String(s) if s == "$null" => None,
            _ => Some(v),
        }
    }
    /// Champ d'un objet archivé, ou valeur d'un NSDictionary (clés chaînes).
    pub fn get<'v>(&'v self, obj: &'v Value, key: &str) -> Option<&'v Value> {
        let d = self.deref(obj)?.as_dictionary()?;
        if let Some(v) = d.get(key) {
            return self.deref(v);
        }
        self.dict_entries(obj).into_iter().find(|(k, _)| self.string(k).as_deref() == Some(key)).map(|(_, v)| v)
    }
    pub fn path<'v>(&'v self, obj: &'v Value, keys: &[&str]) -> Option<&'v Value> {
        let mut cur = self.deref(obj)?;
        for k in keys {
            cur = self.get(cur, k)?;
        }
        Some(cur)
    }
    pub fn class_name<'v>(&'v self, obj: &'v Value) -> Option<&'v str> {
        let c = self.get(obj, "$class")?;
        c.as_dictionary()?.get("$classname")?.as_string()
    }
    /// NSString direct ou `{ NS.bytes }` / `{ NS.string }`.
    pub fn string(&self, v: &Value) -> Option<String> {
        match self.deref(v)? {
            Value::String(s) => Some(s.clone()),
            Value::Dictionary(d) => {
                if let Some(b) = d.get("NS.bytes").and_then(|b| self.deref(b)).and_then(|b| b.as_data()) {
                    return Some(String::from_utf8_lossy(b).into_owned());
                }
                d.get("NS.string").and_then(|s| self.deref(s)).and_then(|s| s.as_string()).map(|s| s.to_string())
            }
            _ => None,
        }
    }
    pub fn get_string(&self, obj: &Value, key: &str) -> Option<String> {
        self.get(obj, key).and_then(|v| self.string(v))
    }
    /// NSArray moderne (`NS.objects`) ou ancien (`NS.object.N`), ou tableau plist.
    pub fn array<'v>(&'v self, v: &'v Value) -> Vec<&'v Value> {
        let Some(v) = self.deref(v) else { return Vec::new() };
        match v {
            Value::Array(a) => a.iter().filter_map(|x| self.deref(x)).collect(),
            Value::Dictionary(d) => {
                if let Some(Value::Array(a)) = d.get("NS.objects") {
                    if d.get("NS.keys").is_none() {
                        return a.iter().filter_map(|x| self.deref(x)).collect();
                    }
                    return Vec::new();
                }
                let mut out = Vec::new();
                let mut i = 0;
                while let Some(x) = d.get(&format!("NS.object.{i}")) {
                    if let Some(x) = self.deref(x) {
                        out.push(x);
                    }
                    i += 1;
                }
                out
            }
            _ => Vec::new(),
        }
    }
    /// Entrées d'un NSDictionary (forme moderne ou `NS.key.N`).
    pub fn dict_entries<'v>(&'v self, v: &'v Value) -> Vec<(&'v Value, &'v Value)> {
        let Some(Value::Dictionary(d)) = self.deref(v) else { return Vec::new() };
        if let (Some(Value::Array(k)), Some(Value::Array(o))) = (d.get("NS.keys"), d.get("NS.objects")) {
            return k.iter().zip(o.iter()).filter_map(|(k, o)| Some((self.deref(k)?, self.deref(o)?))).collect();
        }
        let mut out = Vec::new();
        let mut i = 0;
        while let (Some(k), Some(o)) = (d.get(&format!("NS.key.{i}")), d.get(&format!("NS.object.{i}"))) {
            if let (Some(k), Some(o)) = (self.deref(k), self.deref(o)) {
                out.push((k, o));
            }
            i += 1;
        }
        out
    }
    pub fn data<'v>(&'v self, v: &'v Value) -> Option<&'v [u8]> {
        match self.deref(v)? {
            Value::Data(d) => Some(d),
            Value::Dictionary(d) => d.get("NS.data").and_then(|x| self.deref(x)).and_then(|x| x.as_data()),
            _ => None,
        }
    }
    pub fn get_data<'v>(&'v self, obj: &'v Value, key: &str) -> Option<&'v [u8]> {
        self.get(obj, key).and_then(|v| self.data(v))
    }
    pub fn get_f64(&self, obj: &Value, key: &str) -> Option<f64> {
        self.get(obj, key).and_then(num)
    }
    pub fn get_bool(&self, obj: &Value, key: &str) -> Option<bool> {
        match self.get(obj, key)? {
            Value::Boolean(b) => Some(*b),
            other => num(other).map(|n| n != 0.0),
        }
    }
    /// NSDate → ms Unix.
    pub fn get_date_ms(&self, obj: &Value, key: &str) -> Option<i64> {
        let t = self.get_f64(self.get(obj, key)?, "NS.time")?;
        Some(((t + 978_307_200.0) * 1000.0) as i64)
    }
}

/// Valeur numérique d'un scalaire plist.
pub(crate) fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Real(r) => Some(*r),
        Value::Integer(i) => i.as_signed().map(|x| x as f64).or_else(|| i.as_unsigned().map(|x| x as f64)),
        Value::Boolean(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

/// Extrait tous les nombres d'une chaîne UIKit (`"{{x, y}, {w, h}}"`, `"r,g,b,a"`).
pub(crate) fn parse_numbers(s: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let flush = |cur: &mut String, out: &mut Vec<f64>| {
        if !cur.is_empty() {
            if let Ok(v) = cur.parse::<f64>() {
                out.push(v);
            }
            cur.clear();
        }
    };
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let exp_sign = (c == '-' || c == '+') && i > 0 && (chars[i - 1] == 'e' || chars[i - 1] == 'E') && !cur.is_empty();
        if c.is_ascii_digit() || c == '.' || exp_sign || ((c == 'e' || c == 'E') && !cur.is_empty()) {
            cur.push(c);
        } else if c == '-' || c == '+' {
            flush(&mut cur, &mut out);
            cur.push(c);
        } else {
            flush(&mut cur, &mut out);
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn parse_pair(s: Option<String>) -> Option<(f32, f32)> {
    let n = parse_numbers(&s?);
    (n.len() >= 2).then(|| (n[0] as f32, n[1] as f32))
}

/// Couleur `"r,g,b,a"` (0..1).
pub(crate) fn color_from_unit(n: &[f64]) -> Option<Color> {
    if n.len() < 3 {
        return None;
    }
    let c = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some(Color::rgba(c(n[0]), c(n[1]), c(n[2]), c(n.get(3).copied().unwrap_or(1.0))))
}

/// UIColor archivé : `UIRed…` (f32/f64), `UIWhite`, ou `NSRGB` textuel.
fn ui_color(ar: &Archive, v: &Value) -> Option<Color> {
    let comp = |k: &str| ar.get_f64(v, &format!("{k}-Double")).or_else(|| ar.get_f64(v, k));
    if let (Some(r), Some(g), Some(b)) = (comp("UIRed"), comp("UIGreen"), comp("UIBlue")) {
        return color_from_unit(&[r, g, b, comp("UIAlpha").unwrap_or(1.0)]);
    }
    if let Some(w) = comp("UIWhite") {
        return color_from_unit(&[w, w, w, comp("UIAlpha").unwrap_or(1.0)]);
    }
    let rgb = ar.get_data(v, "NSRGB").map(|b| String::from_utf8_lossy(b).into_owned()).or_else(|| ar.get_string(v, "NSRGB"))?;
    let mut n = parse_numbers(&rgb);
    if n.len() == 1 {
        n = vec![n[0], n[0], n[0]];
    }
    color_from_unit(&n)
}

/// Rotation stockée : souvent des radians malgré le nom (§3.8) → degrés.
pub(crate) fn rotation_to_degrees(v: f64) -> f32 {
    if v.abs() <= std::f64::consts::TAU + 0.001 {
        v.to_degrees() as f32
    } else {
        v as f32
    }
}

// ===========================================================================
// Encre `.note` : InkedSpatialHash
// ===========================================================================

/// Transformation affine `[a, b, c, d, tx, ty]` : `x' = a·x + c·y + tx`, `y' = b·x + d·y + ty`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Affine(pub [f64; 6]);

impl Affine {
    pub const IDENTITY: Affine = Affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    pub fn apply(&self, x: f32, y: f32) -> (f32, f32) {
        let [a, b, c, d, tx, ty] = self.0;
        let (x, y) = (x as f64, y as f64);
        ((a * x + c * y + tx) as f32, (b * x + d * y + ty) as f32)
    }
    /// `self ∘ inner` : applique `inner` puis `self`.
    pub fn compose(&self, inner: &Affine) -> Affine {
        let [a1, b1, c1, d1, tx1, ty1] = self.0;
        let [a2, b2, c2, d2, tx2, ty2] = inner.0;
        Affine([
            a1 * a2 + c1 * b2,
            b1 * a2 + d1 * b2,
            a1 * c2 + c1 * d2,
            b1 * c2 + d1 * d2,
            a1 * tx2 + c1 * ty2 + tx1,
            b1 * tx2 + d1 * ty2 + ty1,
        ])
    }
    /// Facteur d'échelle moyen appliqué à la largeur des traits.
    pub fn mean_scale(&self) -> f32 {
        let [a, b, c, d, ..] = self.0;
        ((a.hypot(b) + c.hypot(d)) / 2.0) as f32
    }
    fn map_pts(&self, pts: &mut [RawPt]) {
        for p in pts {
            let (x, y) = self.apply(p.x, p.y);
            p.x = x;
            p.y = y;
        }
    }
}

/// Numéro de trait d'origine de chaque courbe : on incrémente quand l'UUID
/// change entre deux courbes consécutives (§3.6, fragments après gommage).
pub fn stroke_index_per_curve(uuids: &[u8], n_curves: usize) -> Vec<usize> {
    if uuids.len() < 16 * n_curves || n_curves == 0 {
        return (0..n_curves).collect();
    }
    let mut out = Vec::with_capacity(n_curves);
    let mut cur = 0;
    for i in 0..n_curves {
        if i > 0 && uuids[i * 16..i * 16 + 16] != uuids[(i - 1) * 16..i * 16] {
            cur += 1;
        }
        out.push(cur);
    }
    out
}

/// Styles par courbe à partir de `curvesstyles` (1 octet par trait d'origine,
/// ou 1 octet / 1 i32 par courbe), stylo (3) par défaut.
pub fn styles_per_curve(styles: &[u8], stroke_of: &[usize]) -> Vec<u8> {
    let n = stroke_of.len();
    let n_strokes = stroke_of.iter().max().map(|m| m + 1).unwrap_or(0);
    (0..n)
        .map(|i| {
            if styles.len() == n && n_strokes != n {
                styles[i]
            } else if styles.len() == n_strokes {
                styles[stroke_of[i]]
            } else if styles.len() == n {
                styles[i]
            } else if styles.len() == 4 * n {
                styles[4 * i]
            } else {
                3
            }
        })
        .collect()
}

/// Nombre d'ancres (échantillons de pression) d'une courbe de `n` points.
pub fn anchors_of(n: usize) -> usize {
    if n > 0 && (n - 1).is_multiple_of(3) {
        (n - 1) / 3 + 1
    } else {
        n
    }
}

/// Polyligne d'une courbe : chaîne de cubiques si `n ≡ 1 (mod 3)`, sinon
/// segments droits. `m` est le multiplicateur de largeur par ancre.
pub(crate) fn curve_polyline(xy: &[(f32, f32)], m: &[f32]) -> Vec<RawPt> {
    let mm = |i: usize| m.get(i).copied().unwrap_or(1.0);
    let n = xy.len();
    if n == 0 {
        return Vec::new();
    }
    if n >= 4 && (n - 1).is_multiple_of(3) {
        let mut out = vec![RawPt::new(xy[0].0, xy[0].1, mm(0))];
        for k in 0..(n - 1) / 3 {
            let i = 3 * k;
            let p0 = RawPt::new(xy[i].0, xy[i].1, mm(k));
            let p1 = RawPt::new(xy[i + 3].0, xy[i + 3].1, mm(k + 1));
            sample_cubic(&mut out, p0, xy[i + 1], xy[i + 2], p1);
        }
        out
    } else {
        xy.iter().enumerate().map(|(i, p)| RawPt::new(p.0, p.1, mm(i))).collect()
    }
}

/// Décode un blob GLPath (§2.2) en sous-chemins échantillonnés.
pub(crate) fn decode_glpath(b: &[u8]) -> Option<Vec<Vec<RawPt>>> {
    if b.len() < 8 || u32::from_le_bytes([b[0], b[1], b[2], b[3]]) != 0x48E5_B325 {
        return None;
    }
    let n = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
    let cmds = b.get(8..8 + n)?;
    let mut pts = b[8 + n..].as_chunks::<16>().0.iter().map(|c| {
        let x = f64::from_le_bytes(c[0..8].try_into().unwrap_or([0; 8]));
        let y = f64::from_le_bytes(c[8..16].try_into().unwrap_or([0; 8]));
        (x as f32, y as f32)
    });
    let mut out: Vec<Vec<RawPt>> = Vec::new();
    let mut cur: Vec<RawPt> = Vec::new();
    let mut start: Option<RawPt> = None;
    for &c in cmds {
        let last = cur.last().copied();
        match c {
            0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                let p = pts.next()?;
                let rp = RawPt::new(p.0, p.1, 1.0);
                cur.push(rp);
                start = Some(rp);
            }
            1 => {
                let p = pts.next()?;
                cur.push(RawPt::new(p.0, p.1, 1.0));
            }
            2 => {
                let (c1, p) = (pts.next()?, pts.next()?);
                let p0 = last.unwrap_or(RawPt::new(c1.0, c1.1, 1.0));
                let (a, b) = quad_to_cubic((p0.x, p0.y), c1, p);
                sample_cubic(&mut cur, p0, a, b, RawPt::new(p.0, p.1, 1.0));
            }
            3 => {
                let (c1, c2, p) = (pts.next()?, pts.next()?, pts.next()?);
                let p0 = last.unwrap_or(RawPt::new(c1.0, c1.1, 1.0));
                sample_cubic(&mut cur, p0, c1, c2, RawPt::new(p.0, p.1, 1.0));
            }
            4 => {
                if let Some(s) = start {
                    cur.push(s);
                }
            }
            _ => return None,
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    Some(out)
}

/// Contexte de décodage de l'encre d'un `.note`.
struct InkDecoder {
    out: Vec<RawStroke>,
    warnings: Vec<String>,
}

fn rgba_at(cols: &[u8], i: usize, n: usize) -> Color {
    if cols.len() == 4 * n {
        Color::rgba(cols[4 * i], cols[4 * i + 1], cols[4 * i + 2], cols[4 * i + 3])
    } else if cols.len() == 12 * n {
        let f = f32s(&cols[12 * i..12 * i + 12]);
        color_from_unit(&[f[0] as f64, f[1] as f64, f[2] as f64, 1.0]).unwrap_or(Color::rgb(0, 0, 0))
    } else {
        Color::rgb(0, 0, 0)
    }
}

/// Lit `dashStyles` : index du trait d'origine → motif (1 tirets, 2 pointillés).
/// Vérifié sur l'exemple : les clés désignent les traits, pas les formes
/// (qui portent leur propre `appearance.dashStyle`).
fn dash_patterns(blob: Option<&[u8]>) -> HashMap<usize, i64> {
    let mut out = HashMap::new();
    let Some(v) = blob.and_then(|b| Value::from_reader(Cursor::new(b)).ok()) else { return out };
    if let Some(d) = v.as_dictionary().and_then(|d| d.get("objectPatterns")).and_then(|p| p.as_dictionary()) {
        for (k, v) in d.iter() {
            if let (Ok(i), Some(p)) = (k.parse::<usize>(), v.as_dictionary().and_then(|x| x.get("pattern")).and_then(num)) {
                out.insert(i, p as i64);
            }
        }
    }
    out
}

fn plain_pt(v: &Value) -> Option<(f32, f32)> {
    let a = v.as_array()?;
    Some((num(a.first()?)? as f32, num(a.get(1)?)? as f32))
}

fn plain_pts(v: Option<&Value>) -> Vec<(f32, f32)> {
    v.and_then(|v| v.as_array()).map(|a| a.iter().filter_map(plain_pt).collect()).unwrap_or_default()
}

impl InkDecoder {
    /// Décode un `InkedSpatialHash` (récursif pour les groupes).
    fn decode_hash(&mut self, ar: &Archive, h: &Value, xf: Affine, z_base: f64, z_step: f64, depth: usize) {
        if depth > 16 {
            self.warnings.push("groupes d'encre trop imbriqués".into());
            return;
        }
        let empty: &[u8] = &[];
        let counts = i32s(ar.get_data(h, "curvesnumpoints").unwrap_or(empty));
        let xy_f = f32s(ar.get_data(h, "curvespoints").unwrap_or(empty));
        let widths = f32s(ar.get_data(h, "curveswidth").unwrap_or(empty));
        let cols = ar.get_data(h, "curvescolors").unwrap_or(empty);
        let styles_raw = ar.get_data(h, "curvesstyles").unwrap_or(empty);
        let uuids = ar.get_data(h, "curveUUIDs").unwrap_or(empty);
        let forces = f32s(ar.get_data(h, "curvesforces").unwrap_or(empty));
        let fracs = f32s(ar.get_data(h, "curvesfractionalwidths").unwrap_or(empty));
        let n = counts.len();
        let xy: Vec<(f32, f32)> = xy_f.as_chunks::<2>().0.iter().map(|c| (c[0], c[1])).collect();
        let total: usize = counts.iter().map(|&c| c.max(0) as usize).sum();
        if total != xy.len() {
            self.warnings.push(format!("dowze-note incohérente : {total} points annoncés, {} présents (tronqué)", xy.len()));
        }
        let anchors: Vec<usize> = counts.iter().map(|&c| anchors_of(c.max(0) as usize)).collect();
        let n_anchors: usize = anchors.iter().sum();
        let aligned = forces.len() == n_anchors && fracs.len() == n_anchors;
        let stroke_of = stroke_index_per_curve(uuids, n);
        let styles = styles_per_curve(styles_raw, &stroke_of);
        let n_strokes = stroke_of.iter().max().map(|m| m + 1).unwrap_or(0);

        // Formes et groupes partagent l'espace d'index des traits (z, tirets).
        let shapes_root = ar.get_data(h, "shapes").and_then(|b| Value::from_reader(Cursor::new(b)).ok());
        let groups: Vec<Value> = ar
            .get(h, "groupsArrays")
            .map(|g| ar.array(g).into_iter().filter_map(|v| ar.data(v)).filter_map(|b| Value::from_reader(Cursor::new(b)).ok()).collect())
            .unwrap_or_default();
        let shape_indices: Vec<usize> = shapes_root
            .as_ref()
            .and_then(|r| r.as_dictionary()?.get("indices")?.as_array().cloned())
            .map(|a| a.iter().filter_map(num).map(|x| x.max(0.0) as usize).collect())
            .unwrap_or_default();
        let group_indices: Vec<usize> = groups
            .iter()
            .map(|g| g.as_dictionary().and_then(|d| d.get("index")).and_then(num).map(|x| x.max(0.0) as usize).unwrap_or(usize::MAX))
            .collect();
        let n_shapes = shapes_root
            .as_ref()
            .and_then(|r| r.as_dictionary()?.get("shapes")?.as_array().map(|a| a.len()))
            .unwrap_or(0);
        let slots_total = n_strokes + n_shapes + groups.len();
        let occupied: BTreeSet<usize> = shape_indices.iter().chain(group_indices.iter()).copied().collect();
        let consistent = occupied.len() == shape_indices.len() + group_indices.len()
            && shape_indices.len() == n_shapes
            && occupied.iter().all(|&i| i < slots_total);
        let stroke_slot: Vec<usize> = if consistent {
            (0..slots_total).filter(|i| !occupied.contains(i)).take(n_strokes).collect()
        } else {
            (0..n_strokes).collect()
        };
        let dashes = dash_patterns(ar.get_data(h, "dashStyles"));
        let z_of = |slot: usize| z_base + z_step * slot as f64;
        let wscale = xf.mean_scale();

        let mut cursor = 0usize;
        let mut sample_cursor = 0usize;
        for i in 0..n {
            let cnt = counts[i].max(0) as usize;
            let end = (cursor + cnt).min(xy.len());
            let pts = &xy[cursor.min(end)..end];
            cursor += cnt;
            let na = anchors[i];
            let range = sample_cursor..sample_cursor + na;
            sample_cursor += na;
            let Some(kind) = kind_from_note_style(styles[i]) else { continue };
            if pts.is_empty() {
                continue;
            }
            let m: Vec<f32> = if aligned {
                forces[range.clone()].iter().zip(&fracs[range]).map(|(f, fr)| width_multiplier(kind, *f, *fr)).collect()
            } else {
                Vec::new()
            };
            let mut poly = curve_polyline(pts, &m);
            xf.map_pts(&mut poly);
            let slot = stroke_slot.get(stroke_of[i]).copied().unwrap_or(stroke_of[i]);
            self.out.push(RawStroke {
                kind,
                color: rgba_at(cols, i, n),
                width: widths.get(i).copied().unwrap_or(1.0).max(0.01) * wscale,
                pts: poly,
                dashed: dashes.get(&stroke_of[i]).map(|p| *p > 0).unwrap_or(false),
                shape: None,
                z: z_of(slot),
                created: 0,
            });
        }

        if let Some(root) = shapes_root.as_ref().and_then(|r| r.as_dictionary()) {
            let idx = |i: usize| if consistent { shape_indices[i] } else { n_strokes + i };
            self.decode_shapes(root, xf, &|i| z_of(idx(i)));
        }

        for (gi, g) in groups.iter().enumerate() {
            let slot = if consistent { group_indices[gi] } else { n_strokes + n_shapes + gi };
            let Some(ig) = g.as_dictionary().and_then(|d| d.get("inkGroup")).and_then(|v| v.as_dictionary()) else { continue };
            let t: Vec<f64> = ig.get("transform").and_then(|t| t.as_array()).map(|a| a.iter().filter_map(num).collect()).unwrap_or_default();
            let gxf = if t.len() == 6 { Affine([t[0], t[1], t[2], t[3], t[4], t[5]]) } else { Affine::IDENTITY };
            let total_xf = xf.compose(&gxf);
            let objs = ig.get("inkGroupObjects").and_then(|o| o.as_array()).cloned().unwrap_or_default();
            let inner_step = z_step / (objs.len() as f64 + 1.0);
            for (oi, o) in objs.iter().enumerate() {
                let Some(od) = o.as_dictionary() else { continue };
                let zb = z_of(slot) + inner_step * oi as f64;
                match od.get("object") {
                    Some(Value::Data(b)) => match Archive::parse(b) {
                        Ok(nested) => {
                            if let Some(r) = nested.root() {
                                self.decode_hash(&nested, r, total_xf, zb, inner_step / 1000.0, depth + 1);
                            }
                        }
                        Err(e) => self.warnings.push(format!("groupe d'encre illisible : {e}")),
                    },
                    Some(Value::Dictionary(d)) => {
                        let step = inner_step / 1000.0;
                        self.decode_shapes(d, total_xf, &|i| zb + step * i as f64);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Décode une racine de formes `{ shapes, kinds, indices }` (§3.6.3).
    fn decode_shapes(&mut self, root: &plist::Dictionary, xf: Affine, z_of: &dyn Fn(usize) -> f64) {
        let shapes = root.get("shapes").and_then(|s| s.as_array()).cloned().unwrap_or_default();
        let kinds: Vec<String> = root
            .get("kinds")
            .and_then(|k| k.as_array())
            .map(|a| a.iter().map(|k| k.as_string().unwrap_or("").to_string()).collect())
            .unwrap_or_default();
        for (i, sv) in shapes.iter().enumerate() {
            let Some(s) = sv.as_dictionary() else { continue };
            let kind_name = kinds.get(i).map(|s| s.as_str()).unwrap_or("");
            let app = s.get("appearance").and_then(|a| a.as_dictionary());
            let style = app.and_then(|a| a.get("style")).and_then(num).unwrap_or(3.0) as u8;
            let Some(kind) = kind_from_note_style(style) else { continue };
            let color = app
                .and_then(|a| a.get("strokeColor"))
                .and_then(|c| c.as_dictionary())
                .and_then(|c| c.get("rgba"))
                .and_then(|r| r.as_array())
                .and_then(|r| color_from_unit(&r.iter().filter_map(num).collect::<Vec<_>>()))
                .unwrap_or(Color::rgb(0, 0, 0));
            let width = app.and_then(|a| a.get("strokeWidth")).and_then(num).unwrap_or(1.0) as f32;
            let dash = app
                .and_then(|a| a.get("dashStyle"))
                .and_then(|d| d.as_dictionary())
                .and_then(|d| d.get("pattern"))
                .and_then(num)
                .map(|p| p as i64);
            let corners = || {
                plain_pts(s.get("rotatedRect").and_then(|r| r.as_dictionary()).and_then(|r| r.get("corners")))
            };
            let rect_pts = || -> Vec<(f32, f32)> {
                let r = plain_pts(s.get("rect"));
                if r.len() == 2 {
                    let ((x, y), (w, h)) = (r[0], r[1]);
                    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
                } else {
                    Vec::new()
                }
            };
            let close = |mut v: Vec<(f32, f32)>| {
                if let Some(f) = v.first().copied() {
                    v.push(f);
                }
                v
            };
            let to_raw = |v: Vec<(f32, f32)>| v.into_iter().map(|p| RawPt::new(p.0, p.1, 1.0)).collect::<Vec<_>>();
            let mut polys: Vec<Vec<RawPt>> = Vec::new();
            let shape_kind;
            match kind_name {
                "square" | "rectangle" | "triangle" | "polygon" => {
                    shape_kind = Some(match kind_name {
                        "triangle" => ShapeKind::Triangle,
                        "polygon" => ShapeKind::Polygon,
                        _ => ShapeKind::Rectangle,
                    });
                    let pts = plain_pts(s.get("points"));
                    let closed = s.get("isClosed").and_then(|b| b.as_boolean()).unwrap_or(true);
                    let v = if !pts.is_empty() {
                        if closed {
                            close(pts)
                        } else {
                            pts
                        }
                    } else {
                        let c = corners();
                        close(if c.len() >= 3 { c } else { rect_pts() })
                    };
                    polys.push(to_raw(v));
                }
                "circle" | "ellipse" => {
                    shape_kind = Some(ShapeKind::Ellipse);
                    let mut c = corners();
                    if c.len() < 4 {
                        c = rect_pts();
                    }
                    if c.len() >= 4 {
                        let cx = c.iter().map(|p| p.0).sum::<f32>() / c.len() as f32;
                        let cy = c.iter().map(|p| p.1).sum::<f32>() / c.len() as f32;
                        let d = |a: (f32, f32), b: (f32, f32)| ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
                        let rx = d(c[0], c[1]) / 2.0;
                        let ry = d(c[1], c[2]) / 2.0;
                        let rot = (c[1].1 - c[0].1).atan2(c[1].0 - c[0].0);
                        polys.push(ellipse_pts(cx, cy, rx, ry, rot));
                    }
                }
                "line" => {
                    shape_kind = Some(ShapeKind::Line);
                    let a = s.get("startPt").and_then(plain_pt);
                    let b = s.get("endPt").and_then(plain_pt);
                    if let (Some(a), Some(b)) = (a, b) {
                        let c1 = s.get("controlPoint1").and_then(plain_pt);
                        let c2 = s.get("controlPoint2").and_then(plain_pt);
                        let start = RawPt::new(a.0, a.1, 1.0);
                        let mut v = vec![start];
                        match (c1, c2) {
                            (Some(c1), Some(c2)) => sample_cubic(&mut v, start, c1, c2, RawPt::new(b.0, b.1, 1.0)),
                            (Some(c), None) => {
                                let (k1, k2) = quad_to_cubic(a, c, b);
                                sample_cubic(&mut v, start, k1, k2, RawPt::new(b.0, b.1, 1.0));
                            }
                            _ => v.push(RawPt::new(b.0, b.1, 1.0)),
                        }
                        polys.push(v);
                    }
                }
                _ => {
                    // `partialshape` (forme partiellement gommée) et inconnus : chemin du trait.
                    shape_kind = Some(ShapeKind::Line);
                    if let Some(sub) = s.get("strokePath").and_then(|p| p.as_data()).and_then(decode_glpath) {
                        polys.extend(sub);
                    } else {
                        let c = corners();
                        if c.len() >= 3 {
                            polys.push(to_raw(close(c)));
                        }
                    }
                }
            }
            for mut poly in polys {
                if poly.is_empty() {
                    continue;
                }
                xf.map_pts(&mut poly);
                self.out.push(RawStroke {
                    kind,
                    color,
                    width: width.max(0.01) * xf.mean_scale(),
                    pts: poly,
                    dashed: dash.map(|p| p > 0).unwrap_or(false),
                    shape: shape_kind,
                    z: z_of(i),
                    created: 0,
                });
            }
        }
    }
}

// ===========================================================================
// Texte `.note`
// ===========================================================================

/// Lit un dictionnaire `{ stringKey, subRangesKey }` en caractères stylés.
fn attributed_chars(ar: &Archive, v: &Value, default: &CharStyle) -> Vec<(char, CharStyle)> {
    let (text, ranges) = match (ar.get(v, "stringKey"), ar.get(v, "subRangesKey")) {
        (Some(s), r) => (ar.string(s).unwrap_or_default(), r.map(|r| ar.array(r)).unwrap_or_default()),
        _ => {
            // Variante ancienne : NS.object.0 (texte), NS.object.1 (plages).
            let a = ar.array(v);
            (a.first().and_then(|s| ar.string(s)).unwrap_or_default(), a.get(1).map(|r| ar.array(r)).unwrap_or_default())
        }
    };
    // Index UTF-16 → index de caractère.
    let chars: Vec<char> = text.chars().collect();
    let mut u16_to_char = Vec::with_capacity(text.len() + 1);
    for (ci, c) in chars.iter().enumerate() {
        for _ in 0..c.len_utf16() {
            u16_to_char.push(ci);
        }
    }
    let mut styles = vec![default.clone(); chars.len()];
    for r in ranges {
        let Some(rg) = ar.get_string(r, "subRangeRangeKey").map(|s| parse_numbers(&s)) else { continue };
        if rg.len() < 2 {
            continue;
        }
        let mut st = default.clone();
        if let Some(f) = ar.get(r, "subRangeFontKey") {
            if let Some(name) = ar.get_string(f, "NSFontNameAttribute") {
                st.bold = false;
                st.italic = false;
                st.set_font_name(&name);
            }
            if let Some(sz) = ar.get_f64(f, "NSFontSizeAttribute") {
                st.size = sz as f32;
            }
        }
        if let Some(c) = ar.get_string(r, "subRangeColorCrossPlatformKey").and_then(|s| color_from_unit(&parse_numbers(&s))) {
            st.color = c;
        } else if let Some(c) = ar.get(r, "subRangeColorKey").and_then(|c| ui_color(ar, c)) {
            st.color = c;
        }
        if let Some(o) = ar.get(r, "subRangeOtherAttributesKey") {
            st.underline = ar.get_f64(o, "NSUnderline").unwrap_or(0.0) != 0.0;
            if let Some(ls) = ar.get_f64(o, "line-spacing") {
                st.line_spacing = ls as f32;
            }
            st.indent = ar.get_f64(o, "indent-level").unwrap_or(0.0).clamp(0.0, 15.0) as u8;
            st.list = match ar.get_f64(o, "indent-decoration-style").unwrap_or(0.0) as i64 {
                1 => 1,
                2 => 2,
                _ => 0,
            };
        }
        let (loc, len) = (rg[0].max(0.0) as usize, rg[1].max(0.0) as usize);
        for u in loc..loc.saturating_add(len).min(u16_to_char.len()) {
            styles[u16_to_char[u]] = st.clone();
        }
    }
    chars.into_iter().zip(styles).collect()
}

/// Style par défaut d'une boîte (`captionFontName`, `captionFontSize`, …).
fn caption_style(ar: &Archive, m: &Value) -> CharStyle {
    let mut st = CharStyle::default();
    if let Some(n) = ar.get_string(m, "captionFontName") {
        st.set_font_name(&n);
    }
    if let Some(s) = ar.get_f64(m, "captionFontSize") {
        st.size = s as f32;
    }
    if let Some(c) = ar.get_string(m, "captionFontColorCrossPlatform").and_then(|s| color_from_unit(&parse_numbers(&s))) {
        st.color = c;
    }
    st
}

// ===========================================================================
// Import `.note`
// ===========================================================================

/// Importe un `.note` (ou un `.nbn` zippé) en note Dowze Note.
pub fn import_note(bytes: &[u8], now: i64) -> Result<Note> {
    import_note_named(None, bytes, now)
}

/// Comme [`import_note`], avec le nom de fichier d'origine (titre de repli).
pub fn import_note_named(name: Option<&str>, bytes: &[u8], now: i64) -> Result<Note> {
    let mut pkg = Package::open(bytes)?;
    let session_name = pkg
        .names
        .iter()
        .filter(|n| n.ends_with("Session.plist") && !n.contains("/._"))
        .min_by_key(|n| n.len())
        .cloned()
        .ok_or_else(|| ImportError::Unsupported("Session.plist introuvable : ce n'est pas un .note".into()))?;
    pkg.root = session_name[..session_name.len() - "Session.plist".len()].to_string();
    let folder_name = pkg.root.trim_end_matches('/').rsplit('/').next().unwrap_or("").trim_end_matches(".nbn").to_string();
    let session_bytes = pkg.read_exact(&session_name).ok_or_else(|| ImportError::Unsupported("Session.plist illisible".into()))?;
    let ar = Archive::parse(&session_bytes)?;
    let session = ar.root().ok_or_else(|| ImportError::Unsupported("racine de session absente".into()))?;
    let rich = ar.get(session, "richText").ok_or_else(|| ImportError::Unsupported("richText absent".into()))?;

    // Métadonnées.
    let meta = pkg.read("metadata.plist").and_then(|b| Archive::parse(&b).ok());
    let meta_root = meta.as_ref().and_then(|m| m.root());
    let title = meta
        .as_ref()
        .zip(meta_root)
        .and_then(|(m, r)| m.get_string(r, "noteName"))
        .or_else(|| ar.get_string(session, "name"))
        .filter(|t| !t.trim().is_empty())
        .or_else(|| (!folder_name.is_empty()).then(|| folder_name.clone()))
        .or_else(|| name.map(base_title))
        .unwrap_or_else(|| "Note Notability".into());
    let created = ar.get_date_ms(session, "creationDate").or_else(|| meta.as_ref().zip(meta_root).and_then(|(m, r)| m.get_date_ms(r, "noteCreationDateKey")));
    let modified = meta.as_ref().zip(meta_root).and_then(|(m, r)| m.get_date_ms(r, "noteModifiedDateKey"));
    let tags: Vec<String> = meta
        .as_ref()
        .zip(meta_root)
        .and_then(|(m, r)| m.get_string(r, "noteTags"))
        .map(|t| t.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();

    let mut note = Note::new(title, Paper::default(), now);
    note.pages.clear();
    if let Some(c) = created {
        note.created = c;
    }
    note.modified = modified.unwrap_or(now);
    note.tags = tags;
    note.tags.push("notability".into());

    // Géométrie du canevas (§3.5).
    let layout_model = ar.get(session, "NBNoteTakingSessionDocumentPaperLayoutModelKey");
    let attrs = layout_model.and_then(|l| ar.get(l, "documentPaperAttributes"));
    let sizing = attrs.and_then(|a| ar.get_string(a, "paperSizingBehavior"));
    let w = ar
        .path(rich, &["reflowState", "pageWidthInDocumentCoordsKey"])
        .and_then(num)
        .map(|v| v as f32)
        .or_else(|| sizing.as_deref().and_then(|s| s.strip_prefix("lockedWidth:")).and_then(|s| s.split(':').next()).and_then(|s| s.parse().ok()))
        .filter(|w: &f32| *w > 10.0 && w.is_finite())
        .unwrap_or(768.0);
    let paper_size = attrs.and_then(|a| ar.get_string(a, "paperSize")).unwrap_or_else(|| "letter".into()).to_lowercase();
    let landscape = attrs.and_then(|a| ar.get_string(a, "paperOrientation")).map(|o| o.starts_with("landscape")).unwrap_or(false);
    let native_h = match paper_size.as_str() {
        "a4" => w * 841.89 / 595.28,
        "legal" => w * 1008.0 / 612.0,
        _ => w * 21.0 / 16.0,
    };
    let native_h = if landscape { w * w / native_h } else { native_h };
    let mut look = PaperLook::default();
    if let Some(ls) = attrs.and_then(|a| ar.get_string(a, "lineStyle2")) {
        if let Some(rest) = ls.strip_prefix("Lines") {
            look.style = PaperStyle::Lined;
            let inch = parse_numbers(rest).last().copied().unwrap_or(0.0) as f32;
            look.spacing = if inch > 0.0 { inch * 72.0 } else { 0.0 };
        }
    }
    let aligns = attrs.and_then(|a| ar.get_bool(a, "alignsTextToLines")).unwrap_or(false);
    // Pas des lignes en unités document (l'export fait 612 pt de large).
    let snap = (aligns && look.spacing > 0.0).then(|| look.spacing * w / 612.0);
    if let Some(id) = attrs.and_then(|a| ar.get_string(a, "paperIdentifier")) {
        if let Some(c) = id.strip_prefix("Color:").and_then(Color::from_hex) {
            look.color = nearest_paper_color(c);
        }
    }
    let mut bands = Bands::new(w, native_h, look, x_shift(w));

    // Pages : `pageLayoutArray` (v9 dans le modèle de papier, v4 dans richText).
    let mut layout = layout_model.and_then(|l| ar.get(l, "pageLayoutArray")).map(|a| ar.array(a)).unwrap_or_default();
    if layout.is_empty() {
        layout = ar.get(rich, "pageLayoutArray").map(|a| ar.array(a)).unwrap_or_default();
    }
    let layout_authoritative = !layout.is_empty();
    let mut pdfs = PdfCache::new();
    for entry in &layout {
        let file = ar
            .get_string(entry, "kPageLayoutPDFFileNameKey")
            .or_else(|| ar.get(entry, "kPageLayoutPDFFileKey").and_then(|f| ar.get_string(f, "pdfFileName")));
        let page_no = ar.get_f64(entry, "kPageLayoutPDFPageNumberKey").unwrap_or(f64::MAX);
        let bookmarked = ar.get_bool(entry, "kPageLayoutPageIsBookmarkedKey").unwrap_or(false);
        let pdf_page = match file {
            Some(f) if !f.is_empty() && (1.0..=1_000_000.0).contains(&page_no) => {
                let rel = format!("PDFs/{f}");
                let pkg_ref = &mut pkg;
                pdfs.page(&f, page_no as usize - 1, || pkg_ref.read(&rel), &mut note)
            }
            _ => None,
        };
        match pdf_page {
            Some((asset, pw, ph)) => {
                let geom = page_geometry(pw, ph);
                let top = bands.bottom();
                bands.list.push(Band {
                    top,
                    height: w * ph / pw.max(1.0),
                    scale: geom.width_pt / w,
                    geom,
                    look: PaperLook::default(),
                    background: Some(PageBackground { asset, source_page: page_no as u32 - 1 }),
                    bookmarked,
                });
            }
            None => {
                bands.push_native(w);
                if let Some(b) = bands.list.last_mut() {
                    b.bookmarked = bookmarked;
                }
            }
        }
    }

    let mut placed: Vec<Placed> = Vec::new();

    // Dowze Note.
    let mut dec = InkDecoder { out: Vec::new(), warnings: Vec::new() };
    if let Some(h) = ar.path(rich, &["Handwriting Overlay", "SpatialHash"]) {
        dec.decode_hash(&ar, h, Affine::IDENTITY, 0.0, 1.0, 0);
    }
    let created_ms = note.created;
    for raw in &dec.out {
        for (bi, part) in split_by_band(&raw.pts, &mut bands, w) {
            let scale = bands.list[bi].scale;
            let mut s = make_stroke(raw, &part, |x, y| bands.map(bi, x, y), scale);
            s.created = created_ms;
            placed.push((bi, layer_of(raw.kind), raw.z, Element::Stroke(s)));
        }
    }

    // Médias (§3.8).
    let mut image_assets: HashMap<String, (String, u32, u32)> = HashMap::new();
    let media = ar.get(rich, "mediaObjects").map(|m| ar.array(m)).unwrap_or_default();
    for m in media {
        let class = ar.class_name(m).unwrap_or("").to_string();
        let Some((ox, oy)) = parse_pair(ar.get_string(m, "documentContentOrigin")).or_else(|| parse_pair(ar.get_string(m, "documentOrigin")))
        else {
            continue;
        };
        let (mw, mh) = parse_pair(ar.get_string(m, "unscaledContentSize")).unwrap_or((100.0, 100.0));
        let rot = ar.get_f64(m, "rotationDegrees").map(rotation_to_degrees).unwrap_or(0.0);
        let z = ar.get_f64(m, "zIndex").unwrap_or(0.0);
        let Some(bi) = bands.index_for(oy + mh / 2.0, w, !layout_authoritative) else { continue };
        let (x0, y0) = bands.map(bi, ox, oy);
        let scale = bands.list[bi].scale;
        let rect = Rect::new(x0, y0, mw * scale, mh * scale);
        match class.as_str() {
            "ImageMediaObject" => {
                let is_gif = ar.get_bool(m, "isGif").unwrap_or(false);
                let snapshot = ar
                    .path(m, &["figure", "FigureBackgroundObjectKey", "kImageObjectSnapshotKey"])
                    .or_else(|| ar.get(m, "contentSnapshot"));
                if snapshot.and_then(|s| ar.get_bool(s, "imageIsMissing")).unwrap_or(false) && !is_gif {
                    dec.warnings.push("image manquante dans le paquet".into());
                    continue;
                }
                let mut rel = snapshot.and_then(|s| ar.get_string(s, "relativePath"));
                if is_gif {
                    if let Some(id) = ar.get_string(m, "assetsIdKey") {
                        rel = Some(format!("Assets/{id}/media.gif"));
                    }
                }
                let Some(rel) = rel else { continue };
                let entry = match image_assets.get(&rel) {
                    Some(e) => Some(e.clone()),
                    None => pkg.read(&rel).and_then(|b| {
                        let mime = crate::image::mime_of(&b)?;
                        let (pw, ph) = crate::image::dimensions(&b).unwrap_or((0, 0));
                        let fname = rel.rsplit('/').next().unwrap_or(&rel).to_string();
                        let mut a = Asset::from_bytes(mime, fname, &b);
                        a.width = pw;
                        a.height = ph;
                        let id = note.add_asset(a);
                        image_assets.insert(rel.clone(), (id.clone(), pw, ph));
                        Some((id, pw, ph))
                    }),
                };
                let Some((asset, _, _)) = entry else {
                    dec.warnings.push(format!("image introuvable : {rel}"));
                    continue;
                };
                let el = ImageEl { id: dowze_note_core::new_id(), rect, asset, rotation: rot, created: created_ms, crop: None };
                placed.push((bi, 0, z, Element::Image(el)));
                // Légende : du vrai contenu.
                if let Some(cap) = ar.get_string(m, "captionFieldText").filter(|c| !c.trim().is_empty()) {
                    let st = caption_style(&ar, m);
                    let r = Rect::new(rect.x, rect.bottom() + 2.0, rect.w, st.size * scale * 1.4);
                    placed.push((bi, 0, z + 0.5, Element::Text(text_box(r, cap, &st, scale))));
                }
            }
            "TextBlockMediaObject" => {
                let st = caption_style(&ar, m);
                let chars = ar
                    .get(m, "textStore")
                    .and_then(|ts| ar.get(ts, "attributedString").or_else(|| ar.path(ts, &["NBAttributedBackingString", "NBAttributedBackingStringCodingKey"])))
                    .map(|a| attributed_chars(&ar, a, &st))
                    .unwrap_or_default();
                let text: String = chars.iter().map(|(c, _)| *c).collect();
                let first = chars.iter().find(|(c, _)| !c.is_whitespace()).map(|(_, s)| s.clone()).unwrap_or(st);
                if !text.trim().is_empty() {
                    placed.push((bi, 0, z, Element::Text(text_box(rect, text.trim_end().to_string(), &first, scale))));
                }
            }
            "CanvasMediaObject" => {
                // Post-it : on ne dessine un fond que si une couleur est stockée.
                if let Some(c) = ar.path(m, &["paperStyleObject", "paperColor"]).and_then(|c| ui_color(&ar, c)) {
                    let mut t = text_box(rect, String::new(), &CharStyle::default(), scale);
                    t.background = Some(c);
                    placed.push((bi, 0, z, Element::Text(t)));
                }
            }
            _ => {}
        }
    }

    // Texte fluide (§3.7) : commence en haut du canevas, à 3 unités.
    let default_style = CharStyle::default();
    let flow = ar
        .get(rich, "attributedString")
        .or_else(|| ar.path(rich, &["NBAttributedBackingString", "NBAttributedBackingStringCodingKey"]))
        .map(|a| attributed_chars(&ar, a, &default_style))
        .unwrap_or_default();
    if flow.iter().any(|(c, _)| !c.is_whitespace()) {
        let fp = FlowParams { left: 0.0, width: w * (1.0 - 10.0 / 192.0), top: 3.0, snap, indent: w * 18.0 / 612.0 };
        for (bi, t) in layout_flow_text(&flow, &mut bands, w, fp) {
            placed.push((bi, 0, -1.0, Element::Text(t)));
        }
    }

    if bands.list.is_empty() {
        bands.push_native(w);
    }
    note.pages = build_pages(&bands, placed);
    Ok(note)
}

/// Titre à partir d'un nom de fichier (`Cours.note` → `Cours`).
pub(crate) fn base_title(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let lower = base.to_lowercase();
    for ext in [".note", ".nbn", ".ntb", ".zip"] {
        if lower.ends_with(ext) {
            return base[..base.len() - ext.len()].to_string();
        }
    }
    base.to_string()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn f16_decoding() {
        assert_eq!(f16_to_f32(0x3C00), 1.0);
        assert_eq!(f16_to_f32(0x4000), 2.0);
        assert_eq!(f16_to_f32(0x3800), 0.5);
        assert_eq!(f16_to_f32(0xC000), -2.0);
        assert_eq!(f16_to_f32(0x4900), 10.0);
        assert_eq!(f16_to_f32(0x7BFF), 65504.0);
        assert_eq!(f16_to_f32(0x0000), 0.0);
        assert!((f16_to_f32(0x0001) - 5.960_464_5e-8).abs() < 1e-12);
        assert!(f16_to_f32(0x7C00).is_infinite());
        assert!(f16_to_f32(0x7E00).is_nan());
        assert!((f16_to_f32(0x3555) - 0.333_251_95).abs() < 1e-6);
    }

    #[test]
    fn curve_grouping_by_uuid() {
        let mut uuids = Vec::new();
        for id in [1u8, 1, 2, 3, 3, 3] {
            uuids.extend_from_slice(&[id; 16]);
        }
        let traits = stroke_index_per_curve(&uuids, 6);
        assert_eq!(traits, vec![0, 0, 1, 2, 2, 2]);
        // 1 octet par trait d'origine.
        assert_eq!(styles_per_curve(&[3, 4, 5], &traits), vec![3, 3, 4, 5, 5, 5]);
        // 1 octet par courbe.
        assert_eq!(styles_per_curve(&[3, 4, 4, 5, 5, 3], &traits), vec![3, 4, 4, 5, 5, 3]);
        // Absent → stylo.
        assert_eq!(styles_per_curve(&[], &traits), vec![3; 6]);
        // Sans UUID : une courbe = un trait.
        assert_eq!(stroke_index_per_curve(&[], 3), vec![0, 1, 2]);
    }

    #[test]
    fn anchors_and_bezier_sampling() {
        assert_eq!(anchors_of(1), 1);
        assert_eq!(anchors_of(4), 2);
        assert_eq!(anchors_of(7), 3);
        assert_eq!(anchors_of(5), 5);
        let xy = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0), (4.0, 0.0), (5.0, 0.0), (6.0, 0.0)];
        let poly = curve_polyline(&xy, &[1.0, 2.0, 3.0]);
        assert_eq!(poly.len(), 1 + 2 * SAMPLES_PER_SEGMENT);
        assert_eq!(poly.last().unwrap().x, 6.0);
        assert!((poly[SAMPLES_PER_SEGMENT].m - 2.0).abs() < 1e-6);
        assert!((poly[SAMPLES_PER_SEGMENT].x - 3.0).abs() < 1e-5);
        // n ≢ 1 (mod 3) : segments droits.
        assert_eq!(curve_polyline(&xy[..5], &[]).len(), 5);
    }

    #[test]
    fn glpath_decoding() {
        let mut b = Vec::new();
        b.extend_from_slice(&0x48E5_B325u32.to_le_bytes());
        b.extend_from_slice(&3u32.to_le_bytes());
        b.extend_from_slice(&[0, 1, 3]);
        for v in [0.0f64, 0.0, 10.0, 0.0, 10.0, 5.0, 0.0, 5.0, 0.0, 10.0] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        let sub = decode_glpath(&b).unwrap();
        assert_eq!(sub.len(), 1);
        assert_eq!(sub[0].len(), 2 + SAMPLES_PER_SEGMENT);
        assert_eq!((sub[0].last().unwrap().x, sub[0].last().unwrap().y), (0.0, 10.0));
        assert!(decode_glpath(&b[..10]).is_none());
    }

    #[test]
    fn uikit_strings_and_affine() {
        assert_eq!(parse_numbers("{{0, 797.53}, {2250, -1.5e2}}"), vec![0.0, 797.53, 2250.0, -150.0]);
        assert_eq!(parse_numbers("0.07,0.01,0.46,1.0").len(), 4);
        let r = Affine([0.0, -1.0, 1.0, 0.0, 10.0, 0.0]);
        let (x, y) = r.apply(1.0, 0.0);
        assert!((x - 10.0).abs() < 1e-6 && (y + 1.0).abs() < 1e-6);
        let t = Affine([2.0, 0.0, 0.0, 2.0, 5.0, 5.0]);
        let c = t.compose(&r);
        let (x2, y2) = c.apply(1.0, 0.0);
        assert!((x2 - 25.0).abs() < 1e-5 && (y2 - 3.0).abs() < 1e-5);
        assert!((t.mean_scale() - 2.0).abs() < 1e-6);
    }

    #[test]
    fn page_geometry_rules() {
        let g = page_geometry(679.0, 679.0 * 21.0 / 16.0);
        assert_eq!(g.size, PaperSize::Letter);
        assert!((g.width_pt - 612.0).abs() < 1e-3 && (g.height_pt - 803.25).abs() < 1e-2);
        assert_eq!(page_geometry(595.28, 841.89).size, PaperSize::A4);
        assert_eq!(page_geometry(612.0, 792.0).size, PaperSize::Letter);
        let l = page_geometry(792.0, 612.0);
        assert!(l.landscape && l.size == PaperSize::Letter);
        assert_eq!(page_geometry(500.0, 1500.0).size, PaperSize::Infinite);
    }

    #[test]
    fn band_splitting() {
        let mut bands = Bands::new(100.0, 100.0, PaperLook::default(), 0.0);
        let pts = [RawPt::new(0.0, 90.0, 1.0), RawPt::new(0.0, 110.0, 1.0), RawPt::new(0.0, 120.0, 1.0)];
        let parts = split_by_band(&pts, &mut bands, 100.0);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].0, 0);
        assert_eq!(parts[1].0, 1);
        assert!((parts[0].1.last().unwrap().y - 100.0).abs() < 1e-4);
        assert_eq!(bands.list.len(), 2);
    }

    #[test]
    fn pressure_mapping_matches_core_width() {
        let raw = RawStroke {
            kind: InkKind::Pen,
            color: Color::BLACK,
            width: 2.0,
            pts: Vec::new(),
            dashed: false,
            shape: None,
            z: 0.0,
            created: 0,
        };
        let pts = [RawPt::new(0.0, 0.0, 1.0), RawPt::new(1.0, 0.0, 1.5)];
        let s = make_stroke(&raw, &pts, |x, y| (x, y), 1.0);
        // largeur rendue = width × (0,32 + 1,05 p) doit valoir 2 × m.
        let w0 = s.width * (0.32 + 1.05 * s.points[0].pressure);
        let w1 = s.width * (0.32 + 1.05 * s.points[1].pressure);
        assert!((w0 - 2.0).abs() < 1e-4 && (w1 - 3.0).abs() < 1e-4);
    }

    /// Construit un `.note` synthétique minimal (archive à clés + ZIP).
    fn synthetic_note() -> Vec<u8> {
        use plist::{Dictionary, Uid};
        use std::io::Write;
        let uid = |n: u64| Value::Uid(Uid::new(n));
        let mut objs: Vec<Value> = vec![Value::String("$null".into())];
        let push = |v: Value, objs: &mut Vec<Value>| {
            objs.push(v);
            (objs.len() - 1) as u64
        };
        // Une courbe cubique de 4 points, bleue, stylo, largeur 2.
        let mut pts = Vec::new();
        for v in [10.0f32, 100.0, 20.0, 100.0, 30.0, 100.0, 40.0, 100.0] {
            pts.extend_from_slice(&v.to_le_bytes());
        }
        let mut hash = Dictionary::new();
        hash.insert("curvesnumpoints".into(), Value::Data(4i32.to_le_bytes().to_vec()));
        hash.insert("curvespoints".into(), Value::Data(pts));
        hash.insert("curveswidth".into(), Value::Data(2.0f32.to_le_bytes().to_vec()));
        hash.insert("curvescolors".into(), Value::Data(vec![0x17, 0x49, 0xB3, 0xFF]));
        hash.insert("curvesstyles".into(), Value::Data(vec![3]));
        hash.insert("numcurves".into(), Value::Integer(1.into()));
        let hash_id = push(Value::Dictionary(hash), &mut objs);
        let mut overlay = Dictionary::new();
        overlay.insert("SpatialHash".into(), uid(hash_id));
        let overlay_id = push(Value::Dictionary(overlay), &mut objs);
        let mut reflow = Dictionary::new();
        reflow.insert("pageWidthInDocumentCoordsKey".into(), Value::Real(679.0));
        let reflow_id = push(Value::Dictionary(reflow), &mut objs);
        let text_id = push(Value::String("\nBonjour".into()), &mut objs);
        let mut attr = Dictionary::new();
        attr.insert("stringKey".into(), uid(text_id));
        let attr_id = push(Value::Dictionary(attr), &mut objs);
        let mut rich = Dictionary::new();
        rich.insert("Handwriting Overlay".into(), uid(overlay_id));
        rich.insert("reflowState".into(), uid(reflow_id));
        rich.insert("attributedString".into(), uid(attr_id));
        let rich_id = push(Value::Dictionary(rich), &mut objs);
        let name_id = push(Value::String("Synthétique".into()), &mut objs);
        let mut session = Dictionary::new();
        session.insert("richText".into(), uid(rich_id));
        session.insert("name".into(), uid(name_id));
        let session_id = push(Value::Dictionary(session), &mut objs);
        let mut top = Dictionary::new();
        top.insert("$0".into(), uid(session_id));
        let mut root = Dictionary::new();
        root.insert("$archiver".into(), Value::String("GLKeyedArchiver".into()));
        root.insert("$top".into(), Value::Dictionary(top));
        root.insert("$objects".into(), Value::Array(objs));
        let mut plist_bytes = Vec::new();
        Value::Dictionary(root).to_writer_binary(&mut plist_bytes).unwrap();
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("Autre nom/Session.plist", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(&plist_bytes).unwrap();
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn synthetic_note_import() {
        let bytes = synthetic_note();
        let note = import_note(&bytes, 42).unwrap();
        assert_eq!(note.title, "Synthétique");
        assert_eq!(note.pages.len(), 1);
        let p = &note.pages[0];
        assert!((p.width() - 612.0).abs() < 1e-3);
        let strokes: Vec<_> = p.strokes().collect();
        assert_eq!(strokes.len(), 1);
        let s = strokes[0];
        assert_eq!(s.kind, InkKind::Pen);
        assert_eq!((s.color.r, s.color.g, s.color.b), (0x17, 0x49, 0xB3));
        let k = 612.0 / 679.0;
        assert!((s.points[0].x - (10.0 + x_shift(679.0)) * k).abs() < 1e-3);
        assert!((s.points[0].y - 100.0 * k).abs() < 1e-3);
        assert_eq!(s.points.len(), 1 + SAMPLES_PER_SEGMENT);
        assert!(p.elements.iter().any(|e| matches!(e, Element::Text(t) if t.text == "Bonjour")));
    }

    /// Fichiers d'exemple locaux (non redistribués) : dossier donné par
    /// `DOWZE_NOTE_NOTABILITY_SAMPLES`, test ignoré sinon.
    pub(crate) fn sample(ext: &str) -> Option<(String, Vec<u8>)> {
        let dir = std::env::var("DOWZE_NOTE_NOTABILITY_SAMPLES").ok()?;
        let entry = std::fs::read_dir(&dir).ok()?.filter_map(|e| e.ok()).find(|e| e.path().extension().map(|x| x == ext).unwrap_or(false))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        Some((name, std::fs::read(entry.path()).ok()?))
    }

    #[test]
    fn sample_note() {
        let Some((name, bytes)) = sample("note") else {
            eprintln!("DOWZE_NOTE_NOTABILITY_SAMPLES absent : test ignoré");
            return;
        };
        let note = import_note_named(Some(&name), &bytes, 0).unwrap();
        assert_eq!(note.title, "TEST Note Apr 26, 2026");
        assert_eq!(note.pages.len(), 2);
        let strokes: usize = note.pages.iter().map(|p| p.strokes().count()).sum();
        assert!(strokes >= 149, "traits : {strokes}");
        let images: usize = note.pages.iter().map(|p| p.elements.iter().filter(|e| matches!(e, Element::Image(_))).count()).sum();
        assert!(images >= 8, "images : {images}");
        for p in &note.pages {
            for s in p.strokes() {
                for pt in &s.points {
                    assert!(pt.x > -50.0 && pt.x < p.width() + 50.0 && pt.y > -50.0 && pt.y < p.height() + 50.0);
                }
            }
        }
        // Première image : x = (322,81 + W·5/192) × 612/W.
        let first = note.pages[0].elements.iter().find_map(|e| if let Element::Image(i) = e { Some(i.rect) } else { None }).unwrap();
        assert!((first.x - 340.49 * 612.0 / 679.0).abs() < 1.0, "{first:?}");
        let text: String = note.pages.iter().flat_map(|p| p.elements.iter()).filter_map(|e| if let Element::Text(t) = e { Some(t.text.clone()) } else { None }).collect();
        assert!(text.contains("DIFFERENT FONT"));
    }
}
