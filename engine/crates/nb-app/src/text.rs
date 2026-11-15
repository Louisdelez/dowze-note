//! Texte riche (crate `nb-text`, fonction `text`) :
//!
//! * mise en page des zones de texte (parley) et couche texte du canevas
//!   (`nb_render::TextLayerProvider` : contours de glyphes tessellés par `nb-render`) ;
//! * mise en page des PDF exportés (`nb_pdf::export::text::TextLayout`) : gras, italique,
//!   bidi réels au lieu de la police unique de secours ;
//! * mise en forme d'un bloc (gras, italique, listes, tailles, couleur, commandes « / ») par
//!   `nb_text::TextEditor`, qui émet les ops `nb-model` ;
//! * couche texte complète : zones de texte (y compris celle en cours d'édition, avec sa
//!   composition IME), tableaux, formules (fonction `math`) et corps de la note en disposition
//!   sans pages. L'édition elle-même est dans [`crate::text_edit`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Mutex;

use nb_model::entities::EntityBody;
use nb_model::ids::EntityId;
use nb_model::note::Note;
use nb_model::state::NoteState;
use nb_text::display::PathCmd;
use nb_text::textbox::{layout_text_box, BoxSizing, TextBoxLayout};
use nb_text::{DisplayItem, FieldSnapshot, Overlay, TextEditor, TextPainter};

/// Mise en forme demandée par la coquille.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TextFormat {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    BulletList,
    NumberedList,
    Checklist,
    /// Taille en points.
    Size(f32),
    Color(crate::types::Color),
    /// Commande du menu « / » (indice dans [`slash_commands`]).
    Slash(usize),
}

/// Commandes du menu « / » (libellés français de `nb-text`).
pub fn slash_commands() -> Vec<(nb_text::slash::SlashCommand, &'static str)> {
    nb_text::slash::SlashCommand::ALL.iter().map(|c| (*c, c.label_fr())).collect()
}

/// Clé du cache de contours : (police, glyphe, taille × 64, axes variables).
type OutlineKey = (u64, u32, u32, Vec<i16>);

/// Service de texte d'une fenêtre (polices chargées une fois).
pub struct TextService {
    engine: RefCell<nb_text::TextEngine>,
    math: RefCell<nb_text::math::MathRenderer>,
    outlines: RefCell<HashMap<OutlineKey, Vec<Vec<nb_ink::Vec2>>>>,
}

/// Marge du corps de la note en disposition sans pages (pt).
pub const BODY_MARGIN: f32 = 36.0;
/// Taille des formules (pt).
pub const MATH_SIZE: f32 = 18.0;
/// Marge intérieure d'un bloc formule (pt).
pub const MATH_PAD: f32 = 6.0;

impl Default for TextService {
    fn default() -> Self {
        Self::new()
    }
}

fn snapshot(state: &NoteState, id: EntityId) -> FieldSnapshot {
    state.text(id).map(FieldSnapshot::from_rich_text).unwrap_or_else(|| FieldSnapshot::from_plain(""))
}

/// Aplati un chemin de glyphe (quadratiques et cubiques échantillonnées).
fn flatten(cmds: &[PathCmd], dx: f32, dy: f32) -> Vec<Vec<nb_ink::Vec2>> {
    let v = |p: nb_model::values::Point| nb_ink::vec2(p.x + dx, p.y + dy);
    let mut out: Vec<Vec<nb_ink::Vec2>> = Vec::new();
    let mut cur: Vec<nb_ink::Vec2> = Vec::new();
    for c in cmds {
        match *c {
            PathCmd::MoveTo(p) => {
                if cur.len() > 2 {
                    out.push(std::mem::take(&mut cur));
                }
                cur.clear();
                cur.push(v(p));
            }
            PathCmd::LineTo(p) => cur.push(v(p)),
            PathCmd::QuadTo(a, p) => {
                let p0 = *cur.last().unwrap_or(&v(a));
                let (a, p) = (v(a), v(p));
                for i in 1..=6 {
                    let t = i as f32 / 6.0;
                    let u = 1.0 - t;
                    cur.push(p0 * (u * u) + a * (2.0 * u * t) + p * (t * t));
                }
            }
            PathCmd::CubicTo(a, b, p) => {
                let p0 = *cur.last().unwrap_or(&v(a));
                let (a, b, p) = (v(a), v(b), v(p));
                for i in 1..=8 {
                    let t = i as f32 / 8.0;
                    let u = 1.0 - t;
                    cur.push(p0 * (u * u * u) + a * (3.0 * u * u * t) + b * (3.0 * u * t * t) + p * (t * t * t));
                }
            }
            PathCmd::Close => {
                if cur.len() > 2 {
                    out.push(std::mem::take(&mut cur));
                }
                cur.clear();
            }
        }
    }
    if cur.len() > 2 {
        out.push(cur);
    }
    out
}

/// Aplati un chemin ouvert (tracés : radicaux, filets) en polylignes.
fn flatten_open(cmds: &[PathCmd], dx: f32, dy: f32) -> Vec<Vec<nb_ink::Vec2>> {
    let mut out = flatten(cmds, dx, dy);
    // `flatten` jette les sous-chemins de moins de 3 points : un filet (2 points) doit rester.
    let mut cur: Vec<nb_ink::Vec2> = Vec::new();
    for c in cmds {
        match *c {
            PathCmd::MoveTo(p) => {
                if cur.len() == 2 {
                    out.push(std::mem::take(&mut cur));
                }
                cur = vec![nb_ink::vec2(p.x + dx, p.y + dy)];
            }
            PathCmd::LineTo(p) => cur.push(nb_ink::vec2(p.x + dx, p.y + dy)),
            _ => cur.clear(),
        }
    }
    if cur.len() == 2 {
        out.push(cur);
    }
    out
}

fn rect_contour(x: f32, y: f32, w: f32, h: f32) -> Vec<nb_ink::Vec2> {
    vec![nb_ink::vec2(x, y), nb_ink::vec2(x + w, y), nb_ink::vec2(x + w, y + h), nb_ink::vec2(x, y + h)]
}

/// Contours d'une polyligne épaissie (un quadrilatère par segment, règle non nulle).
fn stroke_contours(points: &[nb_ink::Vec2], width: f32, closed: bool) -> Vec<Vec<nb_ink::Vec2>> {
    let mut out = Vec::new();
    let n = points.len();
    let segs = if closed { n } else { n.saturating_sub(1) };
    for i in 0..segs {
        let (a, b) = (points[i], points[(i + 1) % n]);
        let d = b - a;
        let len = d.length();
        if len <= 1e-4 {
            continue;
        }
        let u = d * (1.0 / len);
        let nrm = nb_ink::vec2(-u.y, u.x) * (width * 0.5);
        // Prolongé d'une demi-épaisseur : joints sans trou.
        let (a, b) = (a - u * (width * 0.5), b + u * (width * 0.5));
        out.push(vec![a + nrm, b + nrm, b - nrm, a - nrm]);
    }
    out
}

/// Peintre qui convertit la liste d'affichage en contours (repère document).
///
/// La couche texte de `nb-render` dessine toute une page à la même profondeur : là où deux
/// éléments se recouvrent, le premier dessiné l'emporte. Les fonds (surlignage, en-tête de
/// tableau, bloc de code) sont donc gardés à part et émis **après** le texte ([`Self::finish`]).
#[cfg(feature = "canvas")]
struct ContourPainter<'a> {
    svc: &'a TextService,
    dx: f32,
    dy: f32,
    runs: Vec<nb_render::GlyphRun>,
    under: Vec<nb_render::GlyphRun>,
}

#[cfg(feature = "canvas")]
impl ContourPainter<'_> {
    fn finish(mut self) -> Vec<nb_render::GlyphRun> {
        self.runs.append(&mut self.under);
        self.runs
    }
}

#[cfg(feature = "canvas")]
impl TextPainter for ContourPainter<'_> {
    fn item(&mut self, item: &DisplayItem) {
        let col = |c: nb_model::values::Color| nb_ink::model::color_from_model(c);
        match item {
            DisplayItem::Glyphs(g) => {
                let key = g.font_key.blob;
                let mut contours = Vec::new();
                for gl in &g.glyphs {
                    let k = (key ^ g.font.index as u64, gl.id, (g.font_size * 64.0) as u32, g.normalized_coords.clone());
                    let base = {
                        let mut cache = self.svc.outlines.borrow_mut();
                        cache
                            .entry(k)
                            .or_insert_with(|| nb_text::display::glyph_outline(&g.font, &g.normalized_coords, gl.id, g.font_size).map(|c| flatten(&c, 0.0, 0.0)).unwrap_or_default())
                            .clone()
                    };
                    let skew = g.skew.map(|d| d.to_radians().tan()).unwrap_or(0.0);
                    for c in base {
                        contours.push(c.into_iter().map(|p| nb_ink::vec2(p.x - p.y * skew + gl.x + self.dx, p.y + gl.y + self.dy)).collect());
                    }
                }
                self.runs.push(nb_render::GlyphRun { color: col(g.color), contours });
            }
            DisplayItem::FillRect { rect, color, .. } => {
                self.under.push(nb_render::GlyphRun { color: col(*color), contours: vec![rect_contour(rect.origin.x + self.dx, rect.origin.y + self.dy, rect.size.width, rect.size.height)] });
            }
            DisplayItem::Line { from, to, color, width } => {
                let (a, b) = (nb_ink::vec2(from.x + self.dx, from.y + self.dy), nb_ink::vec2(to.x + self.dx, to.y + self.dy));
                let d = b - a;
                let n = if d.length() > 0.0 { nb_ink::vec2(-d.y, d.x) * (width * 0.5 / d.length()) } else { nb_ink::Vec2::ZERO };
                self.runs.push(nb_render::GlyphRun { color: col(*color), contours: vec![vec![a + n, b + n, b - n, a - n]] });
            }
            DisplayItem::Circle { center, radius, color, stroke } => {
                let c: Vec<nb_ink::Vec2> = (0..24)
                    .map(|i| {
                        let t = std::f32::consts::TAU * i as f32 / 24.0;
                        nb_ink::vec2(center.x + self.dx + t.cos() * radius, center.y + self.dy + t.sin() * radius)
                    })
                    .collect();
                let contours = match stroke {
                    None => vec![c],
                    Some(w) => stroke_contours(&c, *w, true),
                };
                self.runs.push(nb_render::GlyphRun { color: col(*color), contours });
            }
            DisplayItem::Path { cmds, color, stroke } => {
                let contours = match stroke {
                    None => flatten(cmds, self.dx, self.dy),
                    Some(w) => flatten_open(cmds, self.dx, self.dy).iter().flat_map(|p| stroke_contours(p, *w, false)).collect(),
                };
                self.runs.push(nb_render::GlyphRun { color: col(*color), contours });
            }
            DisplayItem::StrokeRect { rect, color, width, .. } => {
                let (x, y, w, h) = (rect.origin.x + self.dx, rect.origin.y + self.dy, rect.size.width, rect.size.height);
                let pts = [nb_ink::vec2(x, y), nb_ink::vec2(x + w, y), nb_ink::vec2(x + w, y + h), nb_ink::vec2(x, y + h)];
                self.runs.push(nb_render::GlyphRun { color: col(*color), contours: stroke_contours(&pts, *width, true) });
            }
            DisplayItem::Squiggle { from, length, color } => {
                let mut pts = Vec::new();
                let mut x = 0.0;
                let mut up = false;
                while x <= *length {
                    pts.push(nb_ink::vec2(from.x + self.dx + x, from.y + self.dy + if up { -1.0 } else { 1.0 }));
                    up = !up;
                    x += 2.0;
                }
                self.runs.push(nb_render::GlyphRun { color: col(*color), contours: stroke_contours(&pts, 0.8, false) });
            }
            DisplayItem::Group { .. } => {}
        }
    }
}

/// Suites de glyphes précalculées par page (fournisseur de la couche texte de `nb-render`).
#[cfg(feature = "canvas")]
pub struct TextRuns {
    pub pages: Vec<Vec<nb_render::GlyphRun>>,
}

#[cfg(feature = "canvas")]
impl nb_render::TextLayerProvider for TextRuns {
    fn glyph_runs(&self, page: usize) -> Vec<nb_render::GlyphRun> {
        self.pages.get(page).cloned().unwrap_or_default()
    }
}

impl TextService {
    pub fn new() -> Self {
        TextService { engine: RefCell::new(nb_text::TextEngine::default()), math: RefCell::default(), outlines: RefCell::new(HashMap::new()) }
    }

    /// Accès au moteur de mise en page.
    pub fn with_engine<R>(&self, f: impl FnOnce(&mut nb_text::TextEngine) -> R) -> R {
        f(&mut self.engine.borrow_mut())
    }

    /// Mise en page d'une zone de texte (hauteur automatique).
    pub fn layout_block(&self, state: &NoteState, id: EntityId) -> Option<TextBoxLayout> {
        self.layout_block_with(state, id, &Overlay::default())
    }

    /// Mise en page d'une zone de texte avec une couche d'édition (composition IME, style de
    /// saisie) : celle du champ en cours d'édition.
    pub fn layout_block_with(&self, state: &NoteState, id: EntityId, overlay: &Overlay) -> Option<TextBoxLayout> {
        let e = state.live_entity(id)?;
        let EntityBody::Block(b) = &e.body else { return None };
        let snap = snapshot(state, id);
        Some(layout_text_box(&mut self.engine.borrow_mut(), &snap, &b.state, BoxSizing::AutoHeight, None, overlay))
    }

    /// Corps de la note en disposition sans pages (largeur de la colonne en pt).
    pub fn layout_body(&self, state: &NoteState, width: f32, overlay: &Overlay) -> nb_text::FieldLayout {
        let snap = snapshot(state, nb_model::op::BODY_TEXT);
        self.engine.borrow_mut().layout(&snap, &nb_text::Flow::new((width - 2.0 * BODY_MARGIN).max(40.0)), overlay)
    }

    /// Tableau mis en page (`editing` : cellule en cours d'édition et sa couche).
    pub fn layout_table(&self, state: &NoteState, table: EntityId, editing: Option<(usize, usize, &Overlay)>) -> Option<nb_text::table::TableLayout> {
        nb_text::table::layout_table(&mut self.engine.borrow_mut(), state, table, editing)
    }

    /// Formule mise en page (`Err` sans la fonction `math` ou si le LaTeX est invalide).
    pub fn layout_math(&self, latex: &str, color: nb_model::values::Color) -> Result<nb_text::math::MathLayout, String> {
        self.math.borrow_mut().render(latex, MATH_SIZE, color).map_err(|e| e.to_string())
    }

    /// Géométrie d'un bloc de texte dans le repère de la vue (px logiques) : cadre, curseur,
    /// rectangles de sélection, toucher → rang. Sert aux coquilles qui branchent l'IME natif
    /// (UIKit `UITextInput` et Scribble, `textarea` caché du Web).
    pub fn view_geometry(&self, ed: &crate::EditorController, id: EntityId) -> Option<TextViewGeometry> {
        let state = ed.note.state();
        let e = state.live_entity(id)?;
        let pl = e.placement.as_ref()?;
        let page = ed.pages.iter().find(|p| p.id == pl.page.value)?;
        let layout = self.layout_block(state, id)?;
        let origin = nb_ink::vec2(page.rect.min.x + pl.origin.value.x, page.rect.min.y + pl.origin.value.y);
        Some(TextViewGeometry { id, origin, layout, viewport: ed.viewport })
    }

    /// Couche texte de toutes les pages : zones de texte (celle en cours d'édition avec sa
    /// composition), tableaux, formules et, en disposition sans pages, corps de la note.
    #[cfg(feature = "canvas")]
    pub fn page_runs(&self, ed: &crate::EditorController) -> TextRuns {
        let state = ed.note.state();
        let pages = &ed.pages;
        let mut out: Vec<Vec<nb_render::GlyphRun>> = vec![Vec::new(); pages.len()];
        let editing = ed.text_session.as_ref().map(|s| (s.target, s.editor.overlay()));
        for e in state.live_entities() {
            let (EntityBody::Block(b), Some(pl)) = (&e.body, &e.placement) else { continue };
            let Some(pi) = pages.iter().position(|p| p.id == pl.page.value) else { continue };
            let o = pages[pi].rect.min;
            let (bx, by) = (o.x + pl.origin.value.x, o.y + pl.origin.value.y);
            let mut painter = ContourPainter { svc: self, dx: bx, dy: by, runs: Vec::new(), under: Vec::new() };
            match b.state.kind.value {
                nb_model::values::BlockKind::Text => {
                    let ov = match &editing {
                        Some((crate::text_edit::FieldTarget::Block(id), ov)) if *id == e.id => ov.clone(),
                        _ => Overlay::default(),
                    };
                    let Some(l) = self.layout_block_with(state, e.id, &ov) else { continue };
                    painter.dx += l.content_origin.x;
                    painter.dy += l.content_origin.y;
                    l.field.display.paint(&mut painter);
                }
                nb_model::values::BlockKind::Table => {
                    let cell = match &editing {
                        Some((crate::text_edit::FieldTarget::Cell { table, row, col, .. }, ov)) if *table == e.id => Some((*row, *col, ov)),
                        _ => None,
                    };
                    let Some(l) = self.layout_table(state, e.id, cell) else { continue };
                    l.display.paint(&mut painter);
                }
                nb_model::values::BlockKind::Math => {
                    let latex = b.state.math_latex.value.clone().unwrap_or_default();
                    let color = b.state.math_color.value.unwrap_or(nb_text::style::DEFAULT_TEXT_COLOR);
                    match self.layout_math(&latex, color) {
                        Ok(m) => {
                            painter.dx += MATH_PAD;
                            painter.dy += MATH_PAD;
                            m.display.paint(&mut painter);
                        }
                        Err(_) => {
                            // Sans moteur de formules : la source, en texte.
                            let snap = FieldSnapshot::from_plain(&latex);
                            let l = self.engine.borrow_mut().layout(&snap, &nb_text::Flow::new(b.state.size.value.width.max(40.0)), &Overlay::default());
                            painter.dx += MATH_PAD;
                            painter.dy += MATH_PAD;
                            l.display.paint(&mut painter);
                        }
                    }
                }
                _ => {}
            }
            out[pi].extend(painter.finish());
        }
        if ed.layout == crate::types::Layout::Pageless && !pages.is_empty() {
            let ov = match &editing {
                Some((crate::text_edit::FieldTarget::Body, ov)) => ov.clone(),
                _ => Overlay::default(),
            };
            let l = self.layout_body(state, pages[0].rect.width(), &ov);
            let o = pages[0].rect.min;
            let mut painter = ContourPainter { svc: self, dx: o.x + BODY_MARGIN, dy: o.y + BODY_MARGIN, runs: Vec::new(), under: Vec::new() };
            l.display.paint(&mut painter);
            out[0].extend(painter.finish());
        }
        TextRuns { pages: out }
    }

    /// Applique une mise en forme au bloc `id`, sur la plage de caractères `range` (toute la zone
    /// si vide).
    pub fn format(&self, note: &mut Note, id: EntityId, range: (usize, usize), f: TextFormat, now: i64) {
        format_text(note, id, range, f, now)
    }
}

/// Applique une mise en forme au bloc `id`, sur la plage de caractères `range` (toute la zone
/// si vide). Sans moteur de mise en page : utilisable par la couche de commandes.
pub fn format_text(note: &mut Note, id: EntityId, range: (usize, usize), f: TextFormat, now: i64) {
        let mut ed = TextEditor::new(note, id);

        let (a, b) = if range.0 == range.1 { (0, ed.len()) } else { range };
        ed.set_selection(note, a, b);
        use nb_text::editor::CharAttr;
        match f {
            TextFormat::Bold => ed.toggle(note, CharAttr::Bold, now),
            TextFormat::Italic => ed.toggle(note, CharAttr::Italic, now),
            TextFormat::Underline => ed.toggle(note, CharAttr::Underline, now),
            TextFormat::Strikethrough => ed.toggle(note, CharAttr::Strikethrough, now),
            TextFormat::BulletList => ed.toggle_list(note, nb_model::text::ListKind::Bullet, now),
            TextFormat::NumberedList => ed.toggle_list(note, nb_model::text::ListKind::Number, now),
            TextFormat::Checklist => ed.toggle_list(note, nb_model::text::ListKind::CheckBox, now),
            TextFormat::Size(s) => ed.set_char_style(note, nb_model::text::CharStylePatch { font_size: Some(Some(s)), ..Default::default() }, now),
            TextFormat::Color(c) => ed.set_char_style(note, nb_model::text::CharStylePatch { color: Some(Some(nb_ink::model::color_to_model(c.to_ink()))), ..Default::default() }, now),
            TextFormat::Slash(i) => {
                if let Some((cmd, _)) = slash_commands().get(i) {
                    let trigger = ed.selection.range().start;
                    let _ = ed.apply_slash_command(note, trigger, *cmd, now);
                }
            }
        }
        ed.close_undo_group(note);
}

/// Mise en page du texte des PDF exportés, par `nb-text`.
pub struct PdfTextLayout {
    engine: Mutex<nb_text::TextEngine>,
}

impl Default for PdfTextLayout {
    fn default() -> Self {
        PdfTextLayout { engine: Mutex::new(nb_text::TextEngine::default()) }
    }
}

#[cfg(feature = "pdf")]
impl nb_pdf::export::text::TextLayout for PdfTextLayout {
    fn layout_field(&self, state: &NoteState, field: EntityId, width: f32) -> Vec<nb_pdf::export::text::GlyphRun> {
        let Ok(mut engine) = self.engine.lock() else { return Vec::new() };
        let snap = snapshot(state, field);
        let (lay, ox, oy) = match state.live_entity(field).map(|e| &e.body) {
            Some(EntityBody::Block(b)) => {
                let l = layout_text_box(&mut engine, &snap, &b.state, BoxSizing::AutoHeight, None, &Overlay::default());
                (l.field, l.content_origin.x, l.content_origin.y)
            }
            _ => (engine.layout(&snap, &nb_text::Flow::new(width.max(8.0)), &Overlay::default()), 0.0, 0.0),
        };
        let mut out = Vec::new();
        collect_pdf_runs(&lay.display.items, ox, oy, &mut out);
        out
    }
}

#[cfg(feature = "pdf")]
fn collect_pdf_runs(items: &[DisplayItem], dx: f32, dy: f32, out: &mut Vec<nb_pdf::export::text::GlyphRun>) {
    for it in items {
        match it {
            DisplayItem::Group { items, dx: gx, dy: gy } => collect_pdf_runs(items, dx + gx, dy + gy, out),
            DisplayItem::Glyphs(g) if !g.glyphs.is_empty() => {
                let first = &g.glyphs[0];
                let size = g.font_size.max(0.1);
                let glyphs = g
                    .glyphs
                    .iter()
                    .enumerate()
                    .map(|(i, gl)| {
                        let next_x = g.glyphs.get(i + 1).map(|n| n.x).unwrap_or(gl.x + size * 0.5);
                        nb_pdf::export::text::Glyph { id: gl.id, x_advance: (next_x - gl.x) / size, x_offset: 0.0, y_offset: (first.y - gl.y) / size, cluster: 0..0 }
                    })
                    .collect();
                out.push(nb_pdf::export::text::GlyphRun {
                    font: nb_pdf::export::text::FontData { data: std::sync::Arc::new(g.font.data.data().to_vec()), index: g.font.index },
                    size,
                    color: g.color,
                    origin: (first.x + dx, first.y + dy),
                    glyphs,
                    text: String::new(),
                    link: None,
                    underline: false,
                    strikethrough: false,
                    highlight: None,
                });
            }
            _ => {}
        }
    }
}

/// Bloc de texte mis en page, vu dans le repère de la vue (voir [`TextService::view_geometry`]).
/// Les rangs sont des rangs de caractères du champ (`nb-model`).
pub struct TextViewGeometry {
    pub id: EntityId,
    /// Coin haut-gauche du bloc (pt de document).
    origin: nb_ink::Vec2,
    pub layout: TextBoxLayout,
    viewport: crate::editor::Viewport,
}

impl TextViewGeometry {
    fn to_view(&self, x: f32, y: f32) -> (f32, f32) {
        self.viewport.doc_to_screen(nb_ink::vec2(self.origin.x + self.layout.content_origin.x + x, self.origin.y + self.layout.content_origin.y + y))
    }

    fn rect(&self, r: &nb_model::values::Rect) -> crate::types::Rect {
        let (x, y) = self.to_view(r.origin.x, r.origin.y);
        let z = self.viewport.zoom;
        crate::types::Rect { x, y, w: r.size.width * z, h: r.size.height * z }
    }

    /// Cadre du bloc entier.
    pub fn frame(&self) -> crate::types::Rect {
        let (x, y) = self.viewport.doc_to_screen(self.origin);
        let z = self.viewport.zoom;
        crate::types::Rect { x, y, w: self.layout.size.width * z, h: self.layout.size.height * z }
    }

    /// Nombre de caractères.
    pub fn len(&self) -> usize {
        self.layout.field.len
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Rectangle du curseur avant le rang `pos`.
    pub fn caret_rect(&self, pos: usize) -> crate::types::Rect {
        let r = self.layout.field.caret_rect(nb_text::geometry::CaretPos::new(pos.min(self.len())), 1.5);
        self.rect(&r)
    }

    /// Rectangles (un par ligne) de la plage `a..b`.
    pub fn selection_rects(&self, a: usize, b: usize) -> Vec<crate::types::Rect> {
        let (a, b) = (a.min(b), a.max(b).min(self.len()));
        self.layout.field.selection_rects(a..b).iter().map(|r| self.rect(r)).collect()
    }

    /// Rang le plus proche d'un point de la vue.
    pub fn hit(&self, x: f32, y: f32) -> usize {
        let d = self.viewport.screen_to_doc(x, y);
        let p = nb_model::values::Point::new(d.x - self.origin.x - self.layout.content_origin.x, d.y - self.origin.y - self.layout.content_origin.y);
        self.layout.field.hit(p).pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_block_layout_format_and_runs() {
        let mut e = crate::EditorController::blank(nb_model::ids::SiteId(2));
        e.resize(800.0, 600.0);
        e.toolbox.activate_kind(crate::toolbox::ToolKind::Text);
        e.tool_changed();
        let fx = e.pointer(&crate::types::PointerEvent::single(crate::types::PointerPhase::Down, crate::types::PointerSample::mouse(100.0, 200.0, 0.0)), 0.0);
        let id = fx.new_text_box.unwrap();
        e.set_text(id, "Bonjour le monde, texte riche");
        let svc = TextService::new();
        let h0 = svc.layout_block(e.note.state(), id).unwrap();
        assert!(h0.size.height > 10.0);
        svc.format(&mut e.note, id, (0, 7), TextFormat::Bold, 1);
        svc.format(&mut e.note, id, (0, 0), TextFormat::Size(28.0), 2);
        let h1 = svc.layout_block(e.note.state(), id).unwrap();
        assert!(h1.field.bottom > h0.field.bottom * 1.5, "plus haut après la taille 28");
        assert_eq!(e.note.state().text(id).unwrap().plain_text(), "Bonjour le monde, texte riche");
        #[cfg(feature = "canvas")]
        {
            // Le bloc en cours d'édition est dessiné lui aussi (texte riche pendant l'édition).
            let runs = svc.page_runs(&e);
            assert!(runs.pages[0].iter().map(|r| r.contours.len()).sum::<usize>() > 20);
        }
        #[cfg(feature = "pdf")]
        {
            let l = PdfTextLayout::default();
            let r = nb_pdf::export::text::TextLayout::layout_field(&l, e.note.state(), id, 240.0);
            assert!(!r.is_empty());
        }
        assert!(!slash_commands().is_empty());
    }
}
