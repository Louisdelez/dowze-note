//! Export d'une note en PDF (krilla) et en images.
//!
//! Contenu d'une page exportée, de bas en haut :
//!
//! 1. papier (couleur, lignes, carreaux ou points) — option « inclure le papier » ;
//! 2. page PDF d'origine **vectorielle** (XObject incorporé par krilla), valeurs de formulaire
//!    écrites puis apparences aplaties ([`crate::forms::prepare_for_embedding`]), liens recréés ;
//!    en PDF/A, la page est pixellisée (krilla refuse les PDF incorporés en PDF/A) ;
//! 3. surligneurs (mélange « multiplier », opacité de la couleur) ;
//! 4. encre, formes, blocs (texte réel avec polices sous-ensemble, images recadrées / retournées /
//!    pivotées, tableaux), connecteurs, dans l'ordre Z ;
//! 5. rubans d'étude (opaques) ;
//! 6. texte du corps de la note.
//!
//! Options : papier, annotations seules (ni papier ni PDF d'origine), plage de pages, tableau
//! blanc → une seule grande page, PDF/A-2b ou 3b, plan du PDF d'origine rapporté aux pages.

pub mod images;
pub mod ink;
pub mod text;

use std::collections::HashMap;
use std::sync::Arc;

use krilla::annotation::{Annotation, LinkAnnotation, Target};
use krilla::color::rgb;
use krilla::configure::{Archival, ConfigurationBuilder};
use krilla::destination::{Destination, XyzDestination};
use krilla::geom::{PathBuilder, Point as KPoint, Rect as KRect, Size as KSize, Transform};
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, LineCap, LineJoin, Stroke, StrokeDash};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use krilla::{Document, SerializeSettings};
use nb_ink::InkConstants;
use nb_model::entities::{BlockEntity, EntityBody};
use nb_model::ids::{AssetHash, EntityId, PageId};
use nb_model::state::NoteState;
use nb_model::values::{
    Axis, BlockKind, Cap, Color, ConnectorPath, Corner, Endpoint, Flair, LayoutMode, PageBackground, Paper, Side, Size, StrokeStyle, Tool,
};

use crate::assets::AssetSource;
use crate::backend::{CancelToken, PdfBackend, PdfDocument};
use crate::geom::{displayed_size, placement, Affine, RectF};
use crate::structure::LinkTarget;
use crate::PdfError;
use ink::{ink_paths, placement_affine, segs_bounds, shape_paths, InkPaths, Seg};
use text::{GlyphRun, TextLayout};

/// Conformité PDF/A.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfA {
    /// PDF/A-2b.
    A2b,
    /// PDF/A-3b.
    A3b,
}

/// Options d'export.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportOptions {
    /// Inclure le papier (lignes et couleur du fond) ; sinon fond blanc.
    pub include_paper: bool,
    /// Annotations seules : ni papier ni pages PDF d'origine.
    pub annotations_only: bool,
    /// Rangs de pages visibles à exporter (`None` : toutes).
    pub pages: Option<core::ops::Range<usize>>,
    /// Tableau blanc : tout le contenu sur une seule page à sa taille (sinon page par page).
    pub whiteboard_single_page: bool,
    /// Marge autour du contenu d'un tableau blanc.
    pub whiteboard_margin: f32,
    /// Conformité PDF/A.
    pub pdfa: Option<PdfA>,
    /// Résolution de pixellisation des pages PDF en PDF/A.
    pub rasterize_dpi: f32,
    /// Recréer les liens des PDF d'origine.
    pub keep_links: bool,
    /// Plan du document à partir des plans des PDF d'origine.
    pub include_outline: bool,
    /// Titre (métadonnées) ; par défaut, celui de la note.
    pub title: Option<String>,
    /// Date de création (UTC) écrite dans les métadonnées ; obligatoire en PDF/A (par défaut,
    /// l'horloge du système en natif).
    pub creation_date: Option<ExportDate>,
}

/// Date et heure UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportDate {
    /// Année.
    pub year: u16,
    /// Mois (1–12).
    pub month: u8,
    /// Jour (1–31).
    pub day: u8,
    /// Heure.
    pub hour: u8,
    /// Minute.
    pub minute: u8,
    /// Seconde.
    pub second: u8,
}

impl ExportDate {
    /// Date à partir de secondes Unix (UTC).
    pub fn from_unix(secs: i64) -> Self {
        let days = secs.div_euclid(86_400);
        let rem = secs.rem_euclid(86_400);
        // Algorithme « civil from days » (H. Hinnant).
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as u16;
        ExportDate { year, month, day, hour: (rem / 3600) as u8, minute: (rem % 3600 / 60) as u8, second: (rem % 60) as u8 }
    }

    /// Maintenant (natif seulement).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn now() -> Self {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        Self::from_unix(secs)
    }

    fn to_krilla(self) -> krilla::metadata::DateTime {
        krilla::metadata::DateTime::new(self.year).month(self.month).day(self.day).hour(self.hour).minute(self.minute).second(self.second).utc_offset_hour(0).utc_offset_minute(0)
    }
}

impl Default for ExportOptions {
    fn default() -> Self {
        ExportOptions {
            include_paper: true,
            annotations_only: false,
            pages: None,
            whiteboard_single_page: true,
            whiteboard_margin: 36.0,
            pdfa: None,
            rasterize_dpi: 200.0,
            keep_links: true,
            include_outline: true,
            title: None,
            creation_date: None,
        }
    }
}

/// Ce dont l'export a besoin hors de l'état de la note.
pub struct ExportContext<'a> {
    /// Octets des assets (PDF, images).
    pub assets: &'a dyn AssetSource,
    /// Moteur PDF (géométrie, liens et pixellisation des PDF d'origine).
    pub backend: &'a dyn PdfBackend,
    /// Mise en page du texte.
    pub text: &'a dyn TextLayout,
    /// Constantes d'encre (`nb-ink`), celles de l'affichage.
    pub ink: InkConstants,
}

/// Bilan d'un export.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportReport {
    /// Pages écrites.
    pub pages: usize,
    /// Pages PDF incorporées en vectoriel.
    pub vector_pdf_pages: usize,
    /// Pages PDF pixellisées (PDF/A ou incorporation impossible).
    pub rasterized_pdf_pages: usize,
    /// Avertissements (asset manquant, image illisible…).
    pub warnings: Vec<String>,
}

fn kcolor(c: Color) -> rgb::Color {
    rgb::Color::new(c.r, c.g, c.b)
}

fn nf(v: f32) -> NormalizedF32 {
    NormalizedF32::new(v.clamp(0.0, 1.0)).unwrap_or(NormalizedF32::ONE)
}

fn ktransform(a: &Affine) -> Transform {
    let [a, b, c, d, e, f] = a.0;
    Transform::from_row(a as f32, b as f32, c as f32, d as f32, e as f32, f as f32)
}

fn fill_of(c: Color, opacity: f32) -> Fill {
    Fill { paint: kcolor(c).into(), opacity: nf(opacity), rule: FillRule::NonZero }
}

fn rect_path(r: &RectF) -> Option<krilla::geom::Path> {
    let mut pb = PathBuilder::new();
    pb.push_rect(KRect::from_ltrb(r.x0, r.y0, r.x1, r.y1)?);
    pb.finish()
}

fn segs_path(segs: &[Seg]) -> Option<krilla::geom::Path> {
    let mut pb = PathBuilder::new();
    for s in segs {
        match *s {
            Seg::Move(x, y) => pb.move_to(x, y),
            Seg::Line(x, y) => pb.line_to(x, y),
            Seg::Cubic(a, b, c, d, e, f) => pb.cubic_to(a, b, c, d, e, f),
            Seg::Close => pb.close(),
        }
    }
    pb.finish()
}

fn contours_path(contours: &[Vec<(f32, f32)>]) -> Option<krilla::geom::Path> {
    let mut pb = PathBuilder::new();
    for c in contours {
        let mut it = c.iter();
        let Some(&(x, y)) = it.next() else { continue };
        pb.move_to(x, y);
        for &(x, y) in it {
            pb.line_to(x, y);
        }
        pb.close();
    }
    pb.finish()
}

fn rounded_rect(w: f32, h: f32, r: f32) -> Option<krilla::geom::Path> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(r, 0.0);
    pb.line_to(w - r, 0.0);
    pb.cubic_to(w - r + k, 0.0, w, r - k, w, r);
    pb.line_to(w, h - r);
    pb.cubic_to(w, h - r + k, w - r + k, h, w - r, h);
    pb.line_to(r, h);
    pb.cubic_to(r - k, h, 0.0, h - r + k, 0.0, h - r);
    pb.line_to(0.0, r);
    pb.cubic_to(0.0, r - k, r - k, 0.0, r, 0.0);
    pb.close();
    pb.finish()
}

/// Couleur et épaisseur des motifs de papier : celles de `nb-render` (`InkConstants`).
fn draw_paper(s: &mut Surface<'_>, paper: &Paper, size: Size, margins: &nb_model::values::Margins, c: &InkConstants) {
    let page = RectF::from_xywh(0.0, 0.0, size.width, size.height);
    if let Some(p) = rect_path(&page) {
        s.set_fill(Some(fill_of(paper.background, 1.0)));
        s.draw_path(&p);
    }
    let Some(flair) = paper.flair else { return };
    let sp = paper.spacing.unwrap_or(c.paper_spacing).max(2.0);
    let inner = if paper.bleeds {
        page
    } else {
        RectF::new(margins.left, margins.top, size.width - margins.right, size.height - margins.bottom)
    };
    let (ox, oy) = if paper.centered {
        ((size.width - (size.width / sp).floor() * sp) * 0.5, (size.height - (size.height / sp).floor() * sp) * 0.5)
    } else {
        (0.0, 0.0)
    };
    let lc = c.paper_line_color;
    let line_color = Color { r: lc.r, g: lc.g, b: lc.b, a: lc.a };
    let first = |o: f32, lo: f32| o + ((lo - o) / sp).ceil() * sp;
    let mut pb = PathBuilder::new();
    match flair {
        Flair::Lines | Flair::Grid => {
            let mut y = first(oy, inner.y0);
            while y <= inner.y1 + 1e-3 {
                pb.move_to(inner.x0, y);
                pb.line_to(inner.x1, y);
                y += sp;
            }
            if flair == Flair::Grid {
                let mut x = first(ox, inner.x0);
                while x <= inner.x1 + 1e-3 {
                    pb.move_to(x, inner.y0);
                    pb.line_to(x, inner.y1);
                    x += sp;
                }
            }
            if let Some(p) = pb.finish() {
                s.set_fill(None);
                s.set_stroke(Some(Stroke { paint: kcolor(line_color).into(), width: c.paper_line_width, opacity: nf(lc.a as f32 / 255.0), ..Default::default() }));
                s.draw_path(&p);
                s.set_stroke(None);
            }
        }
        Flair::Dots => {
            let r = c.paper_dot_radius;
            let k = 0.552_284_8 * r;
            let mut y = first(oy, inner.y0);
            while y <= inner.y1 + 1e-3 {
                let mut x = first(ox, inner.x0);
                while x <= inner.x1 + 1e-3 {
                    pb.move_to(x + r, y);
                    pb.cubic_to(x + r, y + k, x + k, y + r, x, y + r);
                    pb.cubic_to(x - k, y + r, x - r, y + k, x - r, y);
                    pb.cubic_to(x - r, y - k, x - k, y - r, x, y - r);
                    pb.cubic_to(x + k, y - r, x + r, y - k, x + r, y);
                    pb.close();
                    x += sp;
                }
                y += sp;
            }
            if let Some(p) = pb.finish() {
                s.set_stroke(None);
                s.set_fill(Some(fill_of(line_color, lc.a as f32 / 255.0)));
                s.draw_path(&p);
            }
        }
    }
}

/// PDF d'origine préparé pour l'incorporation.
struct SourcePdf {
    doc: Arc<dyn PdfDocument>,
    embed: Option<krilla::pdf::PdfDocument>,
}

/// Entité prête à dessiner.
enum Item<'s> {
    Ink(InkPaths),
    Shape { shape: &'s nb_model::entities::ShapeState, placement: Affine },
    Block { id: EntityId, block: &'s BlockEntity, placement: Affine },
    Connector(&'s nb_model::entities::ConnectorState),
    /// Graphe de fonctions : placement sans échelle (l'échelle agrandit le cadre), échelle.
    #[cfg(feature = "graph")]
    Graph { graph: &'s nb_model::entities::GraphState, placement: Affine, scale: (f32, f32) },
}

/// Façonneur d'étiquettes des graphes et polices déjà converties (par blob et indice).
#[cfg(feature = "graph")]
type GraphLabels = (nb_text::label::LabelShaper, HashMap<(u64, u32), text::FontData>);

struct Exporter<'a, 's> {
    state: &'s NoteState,
    ctx: &'a ExportContext<'a>,
    opts: &'a ExportOptions,
    sources: HashMap<AssetHash, Option<SourcePdf>>,
    fonts: HashMap<usize, Font>,
    report: ExportReport,
    /// Rang dans le PDF exporté de chaque page de note.
    out_index: HashMap<PageId, usize>,
    bounds: HashMap<EntityId, RectF>,
    /// Étiquettes des graphes (nb-text) et octets de leurs polices partagés par blob.
    #[cfg(feature = "graph")]
    labels: Option<GraphLabels>,
}

impl<'a, 's> Exporter<'a, 's> {
    fn source(&mut self, meta: &nb_model::values::AssetMeta) -> Option<&SourcePdf> {
        if !self.sources.contains_key(&meta.hash) {
            let s = self.load_source(meta);
            self.sources.insert(meta.hash, s);
        }
        self.sources.get(&meta.hash).and_then(Option::as_ref)
    }

    fn load_source(&mut self, meta: &nb_model::values::AssetMeta) -> Option<SourcePdf> {
        let Some(bytes) = self.ctx.assets.asset(&meta.hash) else {
            self.report.warnings.push(format!("PDF absent : {}", meta.file_name));
            return None;
        };
        let doc = match self.ctx.backend.open(bytes.clone(), None) {
            Ok(d) => d,
            Err(e) => {
                self.report.warnings.push(format!("PDF illisible ({}) : {e}", meta.file_name));
                return None;
            }
        };
        let embed = if self.opts.pdfa.is_some() {
            None
        } else {
            let values = crate::forms::note_values(self.state, &meta.hash);
            match crate::forms::prepare_for_embedding(&bytes, &values) {
                Ok(prepared) => krilla::pdf::Pdf::new(prepared).ok().map(|p| krilla::pdf::PdfDocument::new(Arc::new(p))),
                Err(e) => {
                    self.report.warnings.push(format!("formulaire non écrit ({}) : {e}", meta.file_name));
                    krilla::pdf::Pdf::new(bytes.to_vec()).ok().map(|p| krilla::pdf::PdfDocument::new(Arc::new(p)))
                }
            }
        };
        Some(SourcePdf { doc, embed })
    }

    fn font(&mut self, f: &text::FontData) -> Option<Font> {
        let key = Arc::as_ptr(&f.data) as usize ^ (f.index as usize) << 1;
        if let Some(k) = self.fonts.get(&key) {
            return Some(k.clone());
        }
        let font = Font::new(krilla::Data::from(f.data.clone()), f.index)?;
        self.fonts.insert(key, font.clone());
        Some(font)
    }

    fn items(&mut self, page: PageId) -> Vec<(u8, Item<'s>)> {
        let state = self.state;
        let mut out = Vec::new();
        for e in state.entities_on_page(page) {
            let Some(pl) = e.placement.as_ref() else { continue };
            let a = placement_affine(pl.origin.value, pl.rotation.value, (pl.scale.value.x, pl.scale.value.y));
            match &e.body {
                EntityBody::Ink(i) => {
                    if let Some(p) = ink_paths(i, &a, &self.ctx.ink) {
                        if let Some(b) = p.bounds() {
                            self.bounds.insert(e.id, b);
                        }
                        let layer = if p.highlighter { 0 } else if p.tape { 2 } else { 1 };
                        out.push((layer, Item::Ink(p)));
                    }
                }
                EntityBody::Shape(sh) => {
                    let sp = shape_paths(sh, &a);
                    if let Some(b) = segs_bounds(&sp.outline) {
                        self.bounds.insert(e.id, b.inflate(sh.border_width.value * 0.5));
                    }
                    let layer = match sh.tool.value {
                        Tool::Highlighter => 0,
                        Tool::Tape => 2,
                        _ => 1,
                    };
                    out.push((layer, Item::Shape { shape: sh, placement: a }));
                }
                EntityBody::Block(b) => {
                    let sz = b.state.size.value;
                    self.bounds.insert(e.id, a.map_rect(&RectF::from_xywh(0.0, 0.0, sz.width, sz.height)));
                    out.push((1, Item::Block { id: e.id, block: b, placement: a }));
                }
                EntityBody::Connector(c) => out.push((1, Item::Connector(c))),
                #[cfg(feature = "graph")]
                EntityBody::Graph(g) => {
                    let scale = (pl.scale.value.x, pl.scale.value.y);
                    let a1 = placement_affine(pl.origin.value, pl.rotation.value, (1.0, 1.0));
                    let sz = g.size.value;
                    self.bounds.insert(e.id, a1.map_rect(&RectF::from_xywh(0.0, 0.0, sz.width * scale.0.abs(), sz.height * scale.1.abs())));
                    out.push((1, Item::Graph { graph: g, placement: a1, scale }));
                }
                _ => {}
            }
        }
        // Tri stable : couche puis ordre Z (déjà trié par le modèle).
        out.sort_by_key(|(l, _)| *l);
        out
    }

    fn endpoint(&self, ep: &Endpoint) -> Option<(f32, f32)> {
        match ep {
            Endpoint::Free { at, .. } => Some((at.x, at.y)),
            Endpoint::Attached { entity, side } => {
                let b = self.bounds.get(entity)?;
                let (cx, cy) = b.center();
                Some(match side {
                    Side::Top => (cx, b.y0),
                    Side::Bottom => (cx, b.y1),
                    Side::Left => (b.x0, cy),
                    Side::Right => (b.x1, cy),
                    Side::Auto => (cx, cy),
                })
            }
            Endpoint::Fractional { entity, at } => {
                let b = self.bounds.get(entity)?;
                Some((b.x0 + at.x * b.width(), b.y0 + at.y * b.height()))
            }
        }
    }

    fn draw_runs(&mut self, s: &mut Surface<'_>, runs: &[GlyphRun], transform: &Affine, links: &mut Vec<(RectF, String)>) {
        for r in runs {
            let Some(font) = self.font(&r.font) else {
                self.report.warnings.push("police illisible".into());
                continue;
            };
            let glyphs: Vec<KrillaGlyph> = r
                .glyphs
                .iter()
                .map(|g| KrillaGlyph::new(GlyphId::new(g.id), g.x_advance, g.x_offset, g.y_offset, 0.0, g.cluster.clone(), None))
                .collect();
            let w = r.width();
            let line_box = RectF::new(r.origin.0, r.origin.1 - r.size * 0.8, r.origin.0 + w, r.origin.1 + r.size * 0.25);
            s.push_transform(&ktransform(transform));
            if let Some(h) = r.highlight {
                if let Some(p) = rect_path(&line_box) {
                    s.set_fill(Some(fill_of(h, h.a as f32 / 255.0)));
                    s.draw_path(&p);
                }
            }
            s.set_fill(Some(fill_of(r.color, r.color.a as f32 / 255.0)));
            s.set_stroke(None);
            s.draw_glyphs(KPoint::from_xy(r.origin.0, r.origin.1), &glyphs, font, &r.text, r.size, false);
            let thick = (r.size / 16.0).max(0.5);
            for (on, dy) in [(r.underline, r.size * 0.12), (r.strikethrough, -r.size * 0.28)] {
                if on {
                    if let Some(p) = rect_path(&RectF::new(r.origin.0, r.origin.1 + dy - thick * 0.5, r.origin.0 + w, r.origin.1 + dy + thick * 0.5)) {
                        s.draw_path(&p);
                    }
                }
            }
            s.pop();
            if let Some(l) = &r.link {
                links.push((transform.map_rect(&line_box), l.clone()));
            }
        }
    }

    fn draw_block(&mut self, s: &mut Surface<'_>, id: EntityId, b: &BlockEntity, a: &Affine, links: &mut Vec<(RectF, String)>) {
        let st = &b.state;
        let size = st.size.value;
        let (w, h) = (size.width, size.height);
        match st.kind.value {
            BlockKind::Image => {
                let Some(img) = st.image.value.as_ref() else { return };
                let Some(bytes) = self.ctx.assets.asset(&img.meta.hash) else {
                    self.report.warnings.push(format!("image absente : {}", img.meta.file_name));
                    return;
                };
                let Some(image) = decode_image(&bytes, self.opts.pdfa.is_none()) else {
                    self.report.warnings.push(format!("image illisible : {}", img.meta.file_name));
                    return;
                };
                let (iw, ih) = image.size();
                let (iw, ih) = (iw as f32, ih as f32);
                // Recadrage en pixels de l'image (zone visible), posé sur le bloc.
                let crop = st.crop.value.map(|r| RectF::from_model(&r)).filter(|r| !r.is_empty()).unwrap_or(RectF::from_xywh(0.0, 0.0, iw, ih));
                let (sx, sy) = (w / crop.width(), h / crop.height());
                let mut t = Affine::scale(sx as f64, sy as f64).then(&Affine::translate((-crop.x0 * sx) as f64, (-crop.y0 * sy) as f64));
                if st.flip_horizontal.value {
                    t = t.then(&Affine([-1.0, 0.0, 0.0, 1.0, w as f64, 0.0]));
                }
                if st.flip_vertical.value {
                    t = t.then(&Affine([1.0, 0.0, 0.0, -1.0, 0.0, h as f64]));
                }
                s.push_transform(&ktransform(a));
                let clip = if st.corner.value == Corner::Round { rounded_rect(w, h, 10.0) } else { rect_path(&RectF::from_xywh(0.0, 0.0, w, h)) };
                if let Some(c) = &clip {
                    s.push_clip_path(c, &FillRule::NonZero);
                }
                s.push_transform(&ktransform(&t));
                if let Some(sz) = KSize::from_wh(iw, ih) {
                    s.draw_image(image, sz);
                }
                s.pop();
                if clip.is_some() {
                    s.pop();
                }
                s.pop();
            }
            BlockKind::Text | BlockKind::Math => {
                let m = st.margins.value.unwrap_or(nb_model::values::Margins::uniform(4.0));
                if let Some(p) = &st.paper.value {
                    s.push_transform(&ktransform(a));
                    if let Some(path) = rect_path(&RectF::from_xywh(0.0, 0.0, w, h)) {
                        s.set_fill(Some(fill_of(p.background, 1.0)));
                        s.draw_path(&path);
                    }
                    s.pop();
                }
                let runs = self.ctx.text.layout_field(self.state, id, (w - m.left - m.right).max(1.0));
                let t = Affine::translate(m.left as f64, m.top as f64).then(a);
                self.draw_runs(s, &runs, &t, links);
            }
            BlockKind::Table => {
                let Some(table) = &b.table else { return };
                let rows: Vec<_> = table.rows.ids().collect();
                let cols: Vec<_> = table.columns.ids().collect();
                let rh: Vec<f32> = rows.iter().map(|r| table.size_of(Axis::Rows, *r).unwrap_or(32.0)).collect();
                let cw: Vec<f32> = cols.iter().map(|c| table.size_of(Axis::Columns, *c).unwrap_or(120.0)).collect();
                let (tw, th) = (cw.iter().sum::<f32>(), rh.iter().sum::<f32>());
                let mut pb = PathBuilder::new();
                let mut y = 0.0;
                for k in 0..=rows.len() {
                    pb.move_to(0.0, y);
                    pb.line_to(tw, y);
                    y += rh.get(k).copied().unwrap_or(0.0);
                }
                let mut x = 0.0;
                for k in 0..=cols.len() {
                    pb.move_to(x, 0.0);
                    pb.line_to(x, th);
                    x += cw.get(k).copied().unwrap_or(0.0);
                }
                s.push_transform(&ktransform(a));
                if let Some(p) = pb.finish() {
                    s.set_fill(None);
                    s.set_stroke(Some(Stroke { paint: rgb::Color::new(160, 160, 160).into(), width: 0.75, ..Default::default() }));
                    s.draw_path(&p);
                    s.set_stroke(None);
                }
                s.pop();
                let mut y = 0.0;
                for (ri, r) in rows.iter().enumerate() {
                    let mut x = 0.0;
                    for (ci, c) in cols.iter().enumerate() {
                        if let Some(cell) = table.cell(*r, *c) {
                            let runs = self.ctx.text.layout_field(self.state, cell, (cw[ci] - 8.0).max(1.0));
                            let t = Affine::translate((x + 4.0) as f64, (y + 4.0) as f64).then(a);
                            self.draw_runs(s, &runs, &t, links);
                        }
                        x += cw[ci];
                    }
                    y += rh[ri];
                }
            }
        }
    }

    /// Graphe : courbes, axes, graduations, quadrillage et marqueurs en **chemins vectoriels**
    /// (traits ronds) ; étiquettes en **vrai texte** (police embarquée de nb-text, sous-ensemble
    /// incorporé, sélectionnable et cherchable). Rotation du placement comprise.
    #[cfg(feature = "graph")]
    fn draw_graph(&mut self, s: &mut Surface<'_>, g: &nb_model::entities::GraphState, a: &Affine, scale: (f32, f32), links: &mut Vec<(RectF, String)>) {
        let spec = nb_plot::model::spec_of(g, scale);
        let plot = match nb_plot::plot(&spec) {
            Ok(p) => p,
            Err(e) => {
                self.report.warnings.push(format!("graphe illisible : {e}"));
                return;
            }
        };
        let order = |r: nb_plot::Role| match r {
            nb_plot::Role::Grid => 0,
            nb_plot::Role::Axis | nb_plot::Role::Tick => 1,
            nb_plot::Role::Curve(_) => 2,
            nb_plot::Role::Marker => 3,
        };
        let mut lines: Vec<&nb_plot::Polyline> = plot.polylines.iter().collect();
        lines.sort_by_key(|p| order(p.role));
        s.push_transform(&ktransform(a));
        s.set_fill(None);
        for p in lines {
            let mut pb = PathBuilder::new();
            let mut it = p.points.iter();
            let Some(first) = it.next() else { continue };
            pb.move_to(first[0], first[1]);
            for q in it {
                pb.line_to(q[0], q[1]);
            }
            if p.closed {
                pb.close();
            }
            let Some(path) = pb.finish() else { continue };
            let c = Color { r: p.color[0], g: p.color[1], b: p.color[2], a: p.color[3] };
            s.set_stroke(Some(Stroke { paint: kcolor(c).into(), width: p.width.max(0.3), opacity: nf(c.a as f32 / 255.0), line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }));
            s.draw_path(&path);
        }
        s.set_stroke(None);
        s.pop();
        let (shaper, fonts) = self.labels.get_or_insert_with(|| (nb_text::label::LabelShaper::new(), HashMap::new()));
        let mut runs = Vec::new();
        for l in &plot.labels {
            let o = shaper.outline(&l.text, l.size);
            let x = match l.h {
                nb_plot::HAnchor::Start => l.pos[0],
                nb_plot::HAnchor::Middle => l.pos[0] - 0.5 * o.width,
                nb_plot::HAnchor::End => l.pos[0] - o.width,
            };
            let y = match l.v {
                nb_plot::VAnchor::Top => l.pos[1],
                nb_plot::VAnchor::Middle => l.pos[1] - 0.5 * o.height,
                nb_plot::VAnchor::Bottom => l.pos[1] - o.height,
            };
            let color = Color { r: l.color[0], g: l.color[1], b: l.color[2], a: l.color[3] };
            let chars: Vec<(usize, char)> = l.text.char_indices().collect();
            for r in shaper.glyph_runs(&l.text, l.size) {
                let font = fonts.entry((r.font_key.blob, r.font.index)).or_insert_with(|| text::FontData { data: Arc::new(r.font.data.data().to_vec()), index: r.font.index }).clone();
                let size = r.font_size.max(0.1);
                let first = &r.glyphs[0];
                let one_to_one = r.glyphs.len() == chars.len();
                let glyphs = r
                    .glyphs
                    .iter()
                    .enumerate()
                    .map(|(i, gl)| {
                        let next_x = r.glyphs.get(i + 1).map(|n| n.x).unwrap_or((first.x + o.width).max(gl.x));
                        let cluster = if one_to_one {
                            let (b, ch) = chars[i];
                            b..b + ch.len_utf8()
                        } else if i == 0 {
                            0..l.text.len()
                        } else {
                            l.text.len()..l.text.len()
                        };
                        text::Glyph { id: gl.id, x_advance: ((next_x - gl.x) / size).max(0.0), x_offset: 0.0, y_offset: (first.y - gl.y) / size, cluster }
                    })
                    .collect();
                runs.push(GlyphRun { font, size, color, origin: (x + first.x, y + first.y), glyphs, text: l.text.clone(), link: None, underline: false, strikethrough: false, highlight: None });
            }
        }
        self.draw_runs(s, &runs, a, links);
    }

    fn draw_shape(&mut self, s: &mut Surface<'_>, sh: &nb_model::entities::ShapeState, a: &Affine) {
        let sp = shape_paths(sh, a);
        let col = sh.color.value;
        let hl = sh.tool.value == Tool::Highlighter;
        let opacity = col.a as f32 / 255.0;
        if hl {
            s.push_blend_mode(krilla::blend::BlendMode::Multiply);
        }
        if let (true, Some(f)) = (sp.closed, sh.fill_color.value) {
            if let Some(p) = segs_path(&sp.outline) {
                s.set_stroke(None);
                s.set_fill(Some(fill_of(f, f.a as f32 / 255.0)));
                s.draw_path(&p);
            }
        }
        let w = sh.border_width.value * a.scale_factor() as f32;
        let dash = match sh.style.value {
            StrokeStyle::Dash => Some(StrokeDash { array: vec![2.0 * w, w], offset: 0.0 }),
            StrokeStyle::Dots => Some(StrokeDash { array: vec![0.001, 2.0 * w], offset: 0.0 }),
            _ => None,
        };
        let cap = LineCap::Round;
        if let Some(p) = segs_path(&sp.outline) {
            s.set_fill(None);
            s.set_stroke(Some(Stroke { paint: kcolor(col).into(), width: w, opacity: nf(opacity), line_cap: cap, line_join: LineJoin::Round, dash, ..Default::default() }));
            s.draw_path(&p);
            s.set_stroke(None);
        }
        if let Some(arrow) = sp.arrow.as_ref().and_then(|ar| segs_path(ar)) {
            s.set_fill(Some(fill_of(col, opacity)));
            s.draw_path(&arrow);
        }
        if hl {
            s.pop();
        }
    }

    fn draw_ink(&mut self, s: &mut Surface<'_>, p: &InkPaths) {
        let Some(path) = contours_path(&p.contours) else { return };
        if p.highlighter {
            s.push_blend_mode(krilla::blend::BlendMode::Multiply);
        }
        s.set_stroke(None);
        s.set_fill(Some(fill_of(p.color, p.opacity)));
        s.draw_path(&path);
        if p.highlighter {
            s.pop();
        }
    }

    fn draw_connector(&mut self, s: &mut Surface<'_>, c: &nb_model::entities::ConnectorState) {
        let (Some((sx, sy)), Some((ex, ey))) = (self.endpoint(&c.start.value), self.endpoint(&c.end.value)) else { return };
        let w = c.border_width.value.max(0.1);
        let mx = (sx + ex) * 0.5;
        let (segs, t_end, t_start) = match c.path_style.value {
            ConnectorPath::Straight => (vec![Seg::Move(sx, sy), Seg::Line(ex, ey)], (ex - sx, ey - sy), (sx - ex, sy - ey)),
            ConnectorPath::Orthogonal => (vec![Seg::Move(sx, sy), Seg::Line(mx, sy), Seg::Line(mx, ey), Seg::Line(ex, ey)], (ex - mx, 0.0), (sx - mx, 0.0)),
            ConnectorPath::Curved => (vec![Seg::Move(sx, sy), Seg::Cubic(mx, sy, mx, ey, ex, ey)], (ex - mx, 0.0), (sx - mx, 0.0)),
        };
        let fix = |t: (f32, f32), fb: (f32, f32)| if t.0.abs() + t.1.abs() < 1e-3 { fb } else { t };
        let t_end = fix(t_end, (ex - sx, ey - sy));
        let t_start = fix(t_start, (sx - ex, sy - ey));
        let col = c.color.value;
        if let Some(p) = segs_path(&segs) {
            s.set_fill(None);
            s.set_stroke(Some(Stroke { paint: kcolor(col).into(), width: w, opacity: nf(col.a as f32 / 255.0), line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }));
            s.draw_path(&p);
            s.set_stroke(None);
        }
        for (cap, (x, y), t) in [(c.end_cap.value, (ex, ey), t_end), (c.start_cap.value, (sx, sy), t_start)] {
            let (shape, filled) = match cap {
                Cap::None => continue,
                Cap::FilledTriangle | Cap::Arrow => (ink::arrow_at(x, y, t.0, t.1, w), true),
                Cap::Triangle => (ink::arrow_at(x, y, t.0, t.1, w), false),
                Cap::Diamond | Cap::FilledDiamond | Cap::Oval | Cap::FilledOval => {
                    let r = 1.5 * w + 2.0;
                    (vec![Seg::Move(x - r, y), Seg::Line(x, y - r), Seg::Line(x + r, y), Seg::Line(x, y + r), Seg::Close], matches!(cap, Cap::FilledDiamond | Cap::FilledOval))
                }
            };
            if let Some(p) = segs_path(&shape) {
                if filled {
                    s.set_fill(Some(fill_of(col, col.a as f32 / 255.0)));
                    s.draw_path(&p);
                } else {
                    s.set_fill(Some(fill_of(Color::WHITE, 1.0)));
                    s.set_stroke(Some(Stroke { paint: kcolor(col).into(), width: w * 0.75, ..Default::default() }));
                    s.draw_path(&p);
                    s.set_stroke(None);
                }
            }
        }
    }

    /// Fond PDF d'une page ; renvoie les liens à recréer (rectangle, cible).
    fn draw_pdf_background(&mut self, s: &mut Surface<'_>, page: PageId, bg: &PageBackground, extra: &Affine, links: &mut Vec<(RectF, LinkTarget, AssetHash)>) {
        let Some(src) = bg.pdf.as_ref() else { return };
        let Some(index) = self.state.pdf_page_index(page) else { return };
        let keep_links = self.opts.keep_links;
        let pdfa = self.opts.pdfa.is_some();
        let dpi = self.opts.rasterize_dpi;
        let meta = src.meta.clone();
        let Some(source) = self.source(&meta) else { return };
        let doc = source.doc.clone();
        let embed = source.embed.clone();
        let Ok(info) = doc.page_info(index as usize) else {
            self.report.warnings.push(format!("page {index} absente de {}", meta.file_name));
            return;
        };
        let Some(pl) = placement(bg, &info) else { return };
        let t = pl.transform.then(extra);
        let (rw, rh) = info.rendered_size();
        let clip = extra.map_rect(&pl.clip);
        let Some(clip_path) = rect_path(&clip) else { return };
        // Fond blanc sous la page (comme au rendu des tuiles).
        s.set_stroke(None);
        s.set_fill(Some(fill_of(Color::WHITE, 1.0)));
        s.draw_path(&clip_path);
        s.push_clip_path(&clip_path, &FillRule::NonZero);
        s.push_transform(&ktransform(&t));
        match (&embed, pdfa) {
            (Some(e), false) => {
                if let Some(sz) = KSize::from_wh(rw, rh) {
                    s.draw_pdf_page(e, sz, index as usize);
                    self.report.vector_pdf_pages += 1;
                }
            }
            _ => {
                // Pixellisation (PDF/A, ou PDF non incorporable).
                let scale = dpi / 72.0;
                let req = crate::backend::RenderRequest {
                    page: index as usize,
                    transform: Affine::scale(scale as f64, scale as f64),
                    width: (rw * scale).ceil().max(1.0) as u32,
                    height: (rh * scale).ceil().max(1.0) as u32,
                    page_background: Some([255, 255, 255]),
                    annotations: true,
                };
                let values = crate::forms::note_values(self.state, &meta.hash);
                // Valeurs de formulaire : rendu du PDF rempli.
                let rendered = if values.is_empty() {
                    doc.render(&req, &CancelToken::new())
                } else {
                    crate::forms::fill(&doc.data(), &values)
                        .and_then(|b| self.ctx.backend.open(b.into(), None))
                        .and_then(|d| d.render(&req, &CancelToken::new()))
                };
                match rendered {
                    Ok(mut bmp) => {
                        bmp.flatten_on([255, 255, 255]);
                        let rgba = bmp.to_straight_rgba();
                        let img = krilla::image::Image::from_rgba8(rgba, bmp.width, bmp.height);
                        if let Some(sz) = KSize::from_wh(rw, rh) {
                            s.draw_image(img, sz);
                        }
                        self.report.rasterized_pdf_pages += 1;
                    }
                    Err(e) => self.report.warnings.push(format!("page {index} non pixellisée : {e}")),
                }
            }
        }
        s.pop();
        s.pop();
        if keep_links {
            if let Ok(ls) = doc.links(index as usize) {
                for l in ls {
                    links.push((t.map_rect(&l.rect).intersect(&clip), l.target, meta.hash));
                }
            }
        }
    }
}

fn decode_image(bytes: &[u8], interpolate: bool) -> Option<krilla::image::Image> {
    let data = krilla::Data::from(bytes.to_vec());
    if bytes.starts_with(b"\x89PNG") {
        krilla::image::Image::from_png(data, interpolate).ok()
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        krilla::image::Image::from_jpeg(data, interpolate).ok()
    } else if bytes.starts_with(b"GIF8") {
        krilla::image::Image::from_gif(data, interpolate).ok()
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        krilla::image::Image::from_webp(data, interpolate).ok()
    } else {
        None
    }
}

/// Fond effectif d'une page (taille stockée, rotation…).
fn background(state: &NoteState, page: PageId) -> PageBackground {
    state.page_props.get(&page).map(|p| p.background.value.clone()).unwrap_or_default()
}

/// Vrai si les polices dont l'export a besoin (étiquettes de graphes) sont disponibles :
/// toujours avec `embedded-fonts`, sinon quand la coquille a enregistré le paquet `latin`
/// (`nb_text::fonts::register_pack_font`). Sans elles, l'export utiliserait le repli minimal.
pub fn fonts_ready() -> bool {
    #[cfg(feature = "graph")]
    {
        nb_text::fonts::fonts_ready()
    }
    #[cfg(not(feature = "graph"))]
    {
        true
    }
}

/// Exporte une note en PDF. Renvoie les octets et le bilan.
pub fn export_pdf(state: &NoteState, ctx: &ExportContext<'_>, opts: &ExportOptions) -> Result<(Vec<u8>, ExportReport), PdfError> {
    let mut settings = SerializeSettings::default();
    if let Some(a) = opts.pdfa {
        let arch = match a {
            PdfA::A2b => Archival::A2_B,
            PdfA::A3b => Archival::A3_B,
        };
        settings.configuration = ConfigurationBuilder::new().with_archival_validator(arch).finish().map_err(|e| PdfError::Export(format!("{e:?}")))?;
    }
    let mut doc = Document::new_with(settings);
    let all: Vec<PageId> = state.pages().map(|p| p.id).collect();
    let range = opts.pages.clone().unwrap_or(0..all.len());
    let selected: Vec<PageId> = all.get(range.start.min(all.len())..range.end.min(all.len())).map(<[PageId]>::to_vec).unwrap_or_default();
    let whiteboard = state.metadata.layout.value == LayoutMode::Whiteboard && opts.whiteboard_single_page;
    let mut ex = Exporter {
        state,
        ctx,
        opts,
        sources: HashMap::new(),
        fonts: HashMap::new(),
        report: ExportReport::default(),
        out_index: HashMap::new(),
        bounds: HashMap::new(),
        #[cfg(feature = "graph")]
        labels: None,
    };
    for (i, p) in selected.iter().enumerate() {
        ex.out_index.insert(*p, if whiteboard { 0 } else { i });
    }
    // Corps de la note, réparti sur les pages.
    let content: Vec<(PageId, f32, f32, f32, f32)> = all
        .iter()
        .map(|p| {
            let bg = background(state, *p);
            let sz = displayed_size(&bg);
            let m = bg.margins;
            (*p, m.left, m.top, (sz.width - m.left - m.right).max(1.0), (sz.height - m.top - m.bottom).max(1.0))
        })
        .collect();
    let body: HashMap<PageId, Vec<GlyphRun>> = ctx.text.layout_body(state, &content).into_iter().collect();

    let mut pending_links: Vec<(usize, RectF, LinkTarget, AssetHash)> = Vec::new();
    let mut uri_links: Vec<(usize, RectF, String)> = Vec::new();

    if whiteboard {
        // Une seule page : union de tout le contenu.
        let mut items_by_page = Vec::new();
        let mut union: Option<RectF> = None;
        for p in &selected {
            let items = ex.items(*p);
            items_by_page.push((*p, items));
        }
        for b in ex.bounds.values() {
            union = Some(union.map_or(*b, |u| u.union(b)));
        }
        let u = union.unwrap_or(RectF::from_xywh(0.0, 0.0, 612.0, 792.0)).inflate(opts.whiteboard_margin);
        let extra = Affine::translate(-u.x0 as f64, -u.y0 as f64);
        let mut page = doc.start_page_with(PageSettings::from_wh(u.width().max(1.0), u.height().max(1.0)).ok_or_else(|| PdfError::Export("taille de page".into()))?);
        let mut links = Vec::new();
        {
            let mut s = page.surface();
            if opts.include_paper && !opts.annotations_only {
                let bg = selected.first().map(|p| background(state, *p)).unwrap_or_default();
                if let Some(paper) = &bg.paper {
                    draw_paper(&mut s, paper, Size::new(u.width(), u.height()), &nb_model::values::Margins::uniform(0.0), &ctx.ink);
                }
            }
            s.push_transform(&ktransform(&extra));
            for (_, items) in &items_by_page {
                for (_, it) in items {
                    draw_item(&mut ex, &mut s, it, &mut links);
                }
            }
            s.pop();
            s.finish();
        }
        for (r, url) in links {
            uri_links.push((0, extra.map_rect(&r), url));
        }
        ex.report.pages = 1;
        finish_page_links(&mut page, 0, &uri_links, &[], &ex);
        page.finish();
    } else {
        for (out_i, page_id) in selected.iter().enumerate() {
            let bg = background(state, *page_id);
            let size = displayed_size(&bg);
            let mut page = doc.start_page_with(PageSettings::from_wh(size.width.max(1.0), size.height.max(1.0)).ok_or_else(|| PdfError::Export("taille de page".into()))?);
            let mut links = Vec::new();
            let mut pdf_links = Vec::new();
            let items = ex.items(*page_id);
            {
                let mut s = page.surface();
                if !opts.annotations_only {
                    match (&bg.paper, opts.include_paper) {
                        (Some(paper), true) => draw_paper(&mut s, paper, size, &bg.margins, &ctx.ink),
                        _ => {
                            if let Some(p) = rect_path(&RectF::from_xywh(0.0, 0.0, size.width, size.height)) {
                                s.set_fill(Some(fill_of(Color::WHITE, 1.0)));
                                s.draw_path(&p);
                            }
                        }
                    }
                    ex.draw_pdf_background(&mut s, *page_id, &bg, &Affine::IDENTITY, &mut pdf_links);
                }
                for (_, it) in &items {
                    draw_item(&mut ex, &mut s, it, &mut links);
                }
                if let Some(runs) = body.get(page_id) {
                    ex.draw_runs(&mut s, runs, &Affine::IDENTITY, &mut links);
                }
                s.finish();
            }
            for (r, url) in links {
                uri_links.push((out_i, r, url));
            }
            for (r, t, h) in pdf_links {
                pending_links.push((out_i, r, t, h));
            }
            let mine: Vec<(RectF, LinkTarget, AssetHash)> = pending_links.iter().filter(|l| l.0 == out_i).map(|l| (l.1, l.2.clone(), l.3)).collect();
            finish_page_links(&mut page, out_i, &uri_links, &mine, &ex);
            page.finish();
            ex.report.pages += 1;
        }
    }

    // Métadonnées et plan.
    let title = opts.title.clone().unwrap_or_else(|| state.metadata.title.value.clone());
    let mut md = krilla::metadata::Metadata::new().creator("Dowze Note".into()).producer("nb-pdf (krilla)".into());
    if !title.is_empty() {
        md = md.title(title);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let date = opts.creation_date.or_else(|| opts.pdfa.map(|_| ExportDate::now()));
    #[cfg(target_arch = "wasm32")]
    let date = opts.creation_date;
    if let Some(d) = date {
        md = md.creation_date(d.to_krilla());
    }
    if opts.pdfa.is_some() {
        md = md.language("fr".into());
    }
    doc.set_metadata(md);
    if opts.include_outline && !whiteboard {
        if let Some(o) = build_outline(&mut ex) {
            doc.set_outline(o);
        }
    }
    let bytes = doc.finish().map_err(|e| PdfError::Export(format!("{e:?}")))?;
    Ok((bytes, ex.report))
}

fn draw_item(ex: &mut Exporter<'_, '_>, s: &mut Surface<'_>, it: &Item<'_>, links: &mut Vec<(RectF, String)>) {
    match it {
        Item::Ink(p) => ex.draw_ink(s, p),
        Item::Shape { shape, placement, .. } => ex.draw_shape(s, shape, placement),
        Item::Block { id, block, placement } => ex.draw_block(s, *id, block, placement, links),
        Item::Connector(c) => ex.draw_connector(s, c),
        #[cfg(feature = "graph")]
        Item::Graph { graph, placement, scale } => ex.draw_graph(s, graph, placement, *scale, links),
    }
}

fn finish_page_links(page: &mut krilla::page::Page<'_>, _out_i: usize, uri: &[(usize, RectF, String)], pdf: &[(RectF, LinkTarget, AssetHash)], ex: &Exporter<'_, '_>) {
    for (i, r, url) in uri {
        if *i != _out_i {
            continue;
        }
        if let Some(rect) = KRect::from_ltrb(r.x0, r.y0, r.x1, r.y1) {
            page.add_annotation(Annotation::new_link(LinkAnnotation::new(rect, Target::Action(krilla::action::Action::Link(krilla::action::LinkAction::new(url.clone())))), None));
        }
    }
    for (r, target, asset) in pdf {
        let Some(rect) = KRect::from_ltrb(r.x0, r.y0, r.x1, r.y1) else { continue };
        let t = match target {
            LinkTarget::Uri(u) => Target::Action(krilla::action::Action::Link(krilla::action::LinkAction::new(u.clone()))),
            LinkTarget::Page { page, top } => {
                // Page de note qui affiche la page PDF visée, si elle est exportée.
                let dest = crate::import::pages_of_asset(ex.state, asset).into_iter().find(|(i, _)| *i as usize == *page).and_then(|(_, p)| ex.out_index.get(&p).map(|o| (*o, p)));
                let Some((o, p)) = dest else { continue };
                let y = top
                    .and_then(|t| {
                        let bg = background(ex.state, p);
                        let src = ex.sources.get(asset)?.as_ref()?;
                        let pl = placement(&bg, &src.doc.page_info(*page).ok()?)?;
                        Some(pl.transform.apply_f32(0.0, t).1)
                    })
                    .unwrap_or(0.0);
                Target::Destination(Destination::Xyz(XyzDestination::new(o, KPoint::from_xy(0.0, y))))
            }
        };
        page.add_annotation(Annotation::new_link(LinkAnnotation::new(rect, t), None));
    }
}

fn build_outline(ex: &mut Exporter<'_, '_>) -> Option<krilla::outline::Outline> {
    let state = ex.state;
    let mut outline = krilla::outline::Outline::new();
    let mut any = false;
    let assets: Vec<AssetHash> = ex.sources.iter().filter(|(_, s)| s.is_some()).map(|(h, _)| *h).collect();
    for h in assets {
        let Some(Some(src)) = ex.sources.get(&h) else { continue };
        let doc = src.doc.clone();
        let Ok(items) = doc.outline() else { continue };
        let note_items = crate::import::note_outline(state, &h, &*doc, &items);
        fn add(node_parent: &mut Vec<krilla::outline::OutlineNode>, items: &[crate::import::NoteOutlineItem], idx: &HashMap<PageId, usize>, depth: u32) -> bool {
            let mut any = false;
            for it in items {
                let Some(o) = it.page.and_then(|p| idx.get(&p)) else { continue };
                let mut node = krilla::outline::OutlineNode::new(it.title.clone(), XyzDestination::new(*o, KPoint::from_xy(0.0, it.top.unwrap_or(0.0))));
                if depth < 8 {
                    let mut kids = Vec::new();
                    add(&mut kids, &it.children, idx, depth + 1);
                    for k in kids {
                        node.push_child(k);
                    }
                }
                node_parent.push(node);
                any = true;
            }
            any
        }
        let mut nodes = Vec::new();
        if add(&mut nodes, &note_items, &ex.out_index, 0) {
            any = true;
            for n in nodes {
                outline.push_child(n);
            }
        }
    }
    any.then_some(outline)
}
