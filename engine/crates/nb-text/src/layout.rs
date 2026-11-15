//! Mise en page d'un champ de texte riche : paragraphes parley placés dans un flux (largeur,
//! pagination, habillage autour d'objets, alignement sur les lignes du papier).
//!
//! Chaque paragraphe est une `parley::Layout` distincte (ses styles, son alignement, sa
//! direction) ; parley coupe les lignes avec une largeur et un retrait **par ligne** (habillage)
//! et ce module fixe lui-même la position verticale de chaque ligne (pagination, grille du
//! papier, espacements des blocs). Les paragraphes déjà façonnés sont mis en cache par contenu :
//! une frappe ne refaçonne que le paragraphe modifié.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;

use nb_model::text::{Alignment as ParaAlign, CharStyle, ListKind, ParagraphStyle, WritingDirection};
use nb_model::values::{Color, Point, Rect};
use parley::{
    Alignment, AlignmentOptions, BaseDirection, FontStyle, FontWeight, Layout, LineHeight, OverflowWrap,
    PositionedLayoutItem, StyleProperty, VerticalAlign, YieldData,
};

use crate::display::{rect, DisplayItem, DisplayList, GlyphRunItem, PathCmd, PositionedGlyph};
use crate::fonts::{FontKey, FontSystem, SpanBrush};
use crate::highlight::{CodeHighlighter, SyntaxSpan};
use crate::snapshot::{FieldSnapshot, ParaSnapshot};
use crate::style::{TextDefaults, TextTheme, MONO_FONT_FAMILY};

/// Pagination du flux (corps d'une note paginée). Les pages sont empilées sans espace :
/// la page *i* occupe `[i·H, (i+1)·H)` dans les coordonnées du flux.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pagination {
    /// Hauteur d'une page.
    pub page_height: f32,
    /// Marge haute (zone non imprimable du texte).
    pub margin_top: f32,
    /// Marge basse.
    pub margin_bottom: f32,
}

/// Lignes du papier sur lesquelles le texte s'aligne (« aligner le texte sur les lignes »).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineGrid {
    /// Pas des lignes.
    pub spacing: f32,
    /// Ordonnée d'une ligne du papier (dans les coordonnées du flux).
    pub origin: f32,
    /// Distance entre la ligne du papier et la ligne de base du texte (le texte « pose » sur
    /// la ligne).
    pub baseline_offset: f32,
}

/// Géométrie du flux dans lequel un champ est mis en page. Coordonnées : origine en haut à
/// gauche de la zone de texte.
#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    /// Largeur disponible (`f32::INFINITY` = pas de retour à la ligne automatique).
    pub width: f32,
    /// Ordonnée de départ.
    pub top: f32,
    /// Pagination (corps de note paginé).
    pub pagination: Option<Pagination>,
    /// Rectangles à contourner (images, formes avec habillage), coordonnées du flux.
    pub exclusions: Vec<Rect>,
    /// Marge laissée autour des rectangles à contourner.
    pub exclusion_margin: f32,
    /// Alignement sur les lignes du papier.
    pub grid: Option<LineGrid>,
    /// Largeur minimale d'un segment de ligne à côté d'un objet (sinon le texte passe dessous).
    pub min_segment: f32,
}

impl Flow {
    /// Flux continu d'une largeur donnée.
    pub fn new(width: f32) -> Self {
        Flow { width, top: 0.0, pagination: None, exclusions: Vec::new(), exclusion_margin: 6.0, grid: None, min_segment: 48.0 }
    }

    /// Corps d'une note paginée : page `size`, marges `margin` (36 par défaut).
    pub fn paged(page: nb_model::values::Size, margin: f32) -> Self {
        Flow {
            width: page.width - 2.0 * margin,
            top: margin,
            pagination: Some(Pagination { page_height: page.height, margin_top: margin, margin_bottom: margin }),
            ..Flow::new(0.0)
        }
    }

    /// Corps d'une note sans pages : une colonne continue.
    pub fn pageless(width: f32, margin: f32) -> Self {
        Flow { width: width - 2.0 * margin, top: margin, ..Flow::new(0.0) }
    }
}

/// Saisie en cours (IME) affichée dans le texte sans être dans le modèle.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Preedit {
    /// Rang d'insertion dans le champ.
    pub at: usize,
    /// Texte composé.
    pub text: String,
    /// Plage sélectionnée dans la composition (octets du texte composé).
    pub cursor: Option<Range<usize>>,
}

/// Éléments dessinés par-dessus le texte du modèle (fournis par l'éditeur).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Overlay {
    /// Composition IME.
    pub preedit: Option<Preedit>,
    /// Plages mal orthographiées (rangs du champ).
    pub misspellings: Vec<Range<usize>>,
    /// Style de saisie du paragraphe du curseur (paragraphe vide : hauteur de ligne et
    /// curseur à la bonne taille, ex. après « # »).
    pub typing_style: Option<(usize, CharStyle)>,
}

/// Style d'affichage d'un segment (indexé par [`SpanBrush`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpanStyle {
    /// Couleur du texte.
    pub color: Color,
    /// Surlignage.
    pub highlight: Option<Color>,
    /// Souligné.
    pub underline: bool,
    /// Barré.
    pub strikethrough: bool,
    /// Lien.
    pub link: Option<String>,
    /// Code en ligne.
    pub code: bool,
    /// Composition IME (soulignée).
    pub preedit: bool,
}

/// Paragraphe façonné et coupé en lignes (partagé par le cache).
pub struct ShapedPara {
    /// Mise en page parley (coordonnées : x du flux, y propres à parley).
    pub layout: Layout<SpanBrush>,
    /// Styles d'affichage par brosse.
    pub spans: Vec<SpanStyle>,
    /// Texte mis en page (composition IME comprise).
    pub text: String,
    /// Octet de début de chaque caractère du texte, plus la longueur finale.
    char_bytes: Vec<usize>,
    /// Composition IME : (octet de début, longueur en octets, rang relatif d'insertion).
    preedit: Option<(usize, usize, usize)>,
    /// Segments de ligne utilisés à la coupure (x début, x fin).
    boxes: Vec<(f32, f32)>,
    /// Droite à gauche.
    pub rtl: bool,
    /// Éléments d'affichage par ligne (coordonnées parley), calculés une fois.
    line_display: std::sync::OnceLock<Vec<LineDisplay>>,
}

/// Éléments d'affichage d'une ligne : fonds, glyphes, traits (partagés entre mises en page).
#[derive(Clone, Debug, Default)]
struct LineDisplay {
    back: Option<Arc<Vec<DisplayItem>>>,
    glyphs: Option<Arc<Vec<DisplayItem>>>,
    front: Option<Arc<Vec<DisplayItem>>>,
}

impl ShapedPara {
    fn line_display(&self, th: &TextTheme) -> &[LineDisplay] {
        self.line_display.get_or_init(|| {
            let wrap = |v: Vec<DisplayItem>| (!v.is_empty()).then(|| Arc::new(v));
            self.layout
                .lines()
                .map(|line| {
                    let (mut back, mut glyphs, mut front) = (Vec::new(), Vec::new(), Vec::new());
                    for item in line.items() {
                        let PositionedLayoutItem::GlyphRun(gr) = item else { continue };
                        let span = &self.spans[gr.style().brush.0 as usize];
                        let fm = *gr.run().font_metrics();
                        let baseline = gr.baseline();
                        let x = gr.offset();
                        let w = gr.advance();
                        if let Some(h) = span.highlight {
                            back.push(DisplayItem::FillRect { rect: rect(x, baseline - fm.ascent, w, fm.ascent + fm.descent), color: h, radius: 0.0 });
                        }
                        if span.code {
                            back.push(DisplayItem::FillRect {
                                rect: rect(x - 1.5, baseline - fm.ascent, w + 3.0, fm.ascent + fm.descent),
                                color: th.inline_code_bg,
                                radius: 3.0,
                            });
                        }
                        glyphs.push(DisplayItem::Glyphs(glyph_item(&gr, span.color)));
                        let thick = fm.underline_size.max(0.6);
                        if span.underline || span.preedit {
                            let y = baseline - fm.underline_offset + thick / 2.0;
                            let color = if span.preedit { th.preedit_underline } else { span.color };
                            front.push(DisplayItem::Line { from: Point::new(x, y), to: Point::new(x + w, y), color, width: thick });
                        }
                        if span.strikethrough {
                            let t = fm.strikethrough_size.max(0.6);
                            let y = baseline - fm.strikethrough_offset + t / 2.0;
                            front.push(DisplayItem::Line { from: Point::new(x, y), to: Point::new(x + w, y), color: span.color, width: t });
                        }
                    }
                    LineDisplay { back: wrap(back), glyphs: wrap(glyphs), front: wrap(front) }
                })
                .collect()
        })
    }
}

impl std::fmt::Debug for ShapedPara {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShapedPara").field("text", &self.text).field("lines", &self.layout.len()).finish_non_exhaustive()
    }
}

impl ShapedPara {
    /// Rang relatif (dans le modèle) d'un octet du texte mis en page.
    pub fn char_of_byte(&self, byte: usize) -> usize {
        let i = self.char_bytes.partition_point(|b| *b < byte);
        let i = i.min(self.char_bytes.len() - 1);
        match self.preedit {
            Some((pb, plen, _)) if byte >= pb + plen => i - self.text[pb..pb + plen].chars().count(),
            Some((pb, _, at)) if byte >= pb => at,
            _ => i,
        }
    }

    /// Octet du texte mis en page pour un rang relatif du modèle.
    pub fn byte_of_char(&self, ch: usize) -> usize {
        match self.preedit {
            Some((pb, plen, at)) if ch >= at => {
                if ch == at {
                    pb
                } else {
                    let extra = self.text[pb..pb + plen].chars().count();
                    self.char_bytes[(ch + extra).min(self.char_bytes.len() - 1)]
                }
            }
            _ => self.char_bytes[ch.min(self.char_bytes.len() - 1)],
        }
    }

    /// Composition IME (octet de début, longueur).
    pub fn preedit_bytes(&self) -> Option<(usize, usize)> {
        self.preedit.map(|(a, b, _)| (a, b))
    }
}

/// Position finale d'une ligne.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinePlacement {
    /// Haut de la boîte de ligne.
    pub top: f32,
    /// Bas de la boîte de ligne (avant interligne de grille).
    pub bottom: f32,
    /// Ligne de base.
    pub baseline: f32,
    /// Décalage vertical à ajouter aux ordonnées parley.
    pub dy: f32,
    /// Hauteur au-dessus de la ligne de base (curseur).
    pub ascent: f32,
    /// Profondeur sous la ligne de base (curseur).
    pub descent: f32,
    /// Plage de caractères (rangs du champ) de la ligne.
    pub chars: (usize, usize),
}

/// Marqueur de liste.
#[derive(Clone, Debug, PartialEq)]
pub enum MarkerKind {
    /// Puce (niveau d'imbrication).
    Bullet(u8),
    /// Numéro (libellé déjà formaté, ex. « 3. », « b. »).
    Number(String),
    /// Case à cocher.
    CheckBox {
        /// Cochée.
        checked: bool,
    },
}

/// Marqueur placé.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    /// Nature.
    pub kind: MarkerKind,
    /// Zone (cible de toucher pour une case).
    pub rect: Rect,
}

/// Paragraphe placé.
#[derive(Clone, Debug)]
pub struct ParaLayout {
    /// Rang du premier caractère.
    pub start: usize,
    /// Nombre de caractères.
    pub char_len: usize,
    /// Mise en page partagée.
    pub shaped: Arc<ShapedPara>,
    /// Lignes placées (même ordre que les lignes parley).
    pub lines: Vec<LinePlacement>,
    /// Haut (espacement de bloc exclu).
    pub top: f32,
    /// Bas.
    pub bottom: f32,
    /// Marqueur de liste.
    pub marker: Option<Marker>,
    /// Style de paragraphe.
    pub style: ParagraphStyle,
    /// Zone horizontale du contenu (x début, x fin).
    pub content_x: (f32, f32),
}

/// Bloc de code (pour la chrome de l'interface : sélecteur de langage, bouton Copier).
#[derive(Clone, Debug, PartialEq)]
pub struct CodeBlockInfo {
    /// Fond du bloc (premier segment si le bloc est coupé par une page).
    pub rect: Rect,
    /// Langage.
    pub language: Option<String>,
    /// Paragraphes couverts.
    pub paragraphs: Range<usize>,
}

/// Résultat de la mise en page d'un champ.
#[derive(Clone, Debug)]
pub struct FieldLayout {
    /// Paragraphes placés.
    pub paragraphs: Vec<ParaLayout>,
    /// Largeur du flux.
    pub width: f32,
    /// Ordonnée du bas du dernier paragraphe.
    pub bottom: f32,
    /// Largeur réellement occupée (lignes les plus longues, retraits compris).
    pub content_width: f32,
    /// Nombre de pages occupées (flux paginé), 1 sinon.
    pub page_count: usize,
    /// Blocs de code.
    pub code_blocks: Vec<CodeBlockInfo>,
    /// Liste d'affichage.
    pub display: DisplayList,
    /// Nombre total de caractères du champ.
    pub len: usize,
}

/// Compteurs (diagnostic de performance).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayoutStats {
    /// Paragraphes façonnés.
    pub shaped: usize,
    /// Paragraphes repris du cache sans nouvelle coupure.
    pub reused: usize,
    /// Paragraphes repris du cache mais recoupés (habillage).
    pub rebroken: usize,
}

struct CacheEntry {
    shaped: Arc<ShapedPara>,
    used: u64,
}

/// Moteur de mise en page : polices, défauts, thème et caches.
pub struct TextEngine {
    /// Polices.
    pub fonts: FontSystem,
    /// Valeurs par défaut (police de la note…).
    pub defaults: TextDefaults,
    /// Thème des décorations.
    pub theme: TextTheme,
    cache: HashMap<u64, CacheEntry>,
    markers: HashMap<u64, Arc<(Vec<GlyphRunItem>, f32)>>,
    generation: u64,
    /// Coloration syntaxique.
    pub highlighter: CodeHighlighter,
    /// Compteurs de la dernière mise en page.
    pub stats: LayoutStats,
}

impl std::fmt::Debug for TextEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextEngine").field("cache", &self.cache.len()).field("stats", &self.stats).finish_non_exhaustive()
    }
}

impl Default for TextEngine {
    fn default() -> Self {
        TextEngine::new(FontSystem::default())
    }
}

/// Paramètres résolus d'un paragraphe, dépendant de ses voisins.
#[derive(Clone, Debug)]
struct ParaPlan {
    rtl: bool,
    kind: ListKind,
    space_before: f32,
    space_after: f32,
    start_inset: f32,
    end_inset: f32,
    label: Option<MarkerKind>,
    code_block: Option<usize>,
}

impl TextEngine {
    /// Moteur avec une base de polices.
    pub fn new(fonts: FontSystem) -> Self {
        TextEngine {
            fonts,
            defaults: TextDefaults::default(),
            theme: TextTheme::default(),
            cache: HashMap::new(),
            markers: HashMap::new(),
            generation: 0,
            highlighter: CodeHighlighter::default(),
            stats: LayoutStats::default(),
        }
    }

    /// Vide les caches (changement de police enregistrée, de thème…).
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        self.markers.clear();
    }

    /// Nombre de paragraphes en cache.
    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    /// Met en page un champ.
    pub fn layout(&mut self, snap: &FieldSnapshot, flow: &Flow, overlay: &Overlay) -> FieldLayout {
        // Polices enregistrées depuis le dernier passage (Web) : tout est à refaçonner.
        if self.fonts.sync() {
            self.clear_cache();
        }
        self.generation += 1;
        self.stats = LayoutStats::default();
        let plans = self.plan(snap);
        let syntax = self.highlight_blocks(snap, &plans);

        let mut paragraphs = Vec::with_capacity(snap.paragraphs.len());
        let mut y = flow.top;
        let mut content_width: f32 = 0.0;
        for (i, p) in snap.paragraphs.iter().enumerate() {
            let plan = &plans[i];
            y += plan.space_before;
            let preedit = overlay.preedit.as_ref().filter(|pe| pe.at >= p.start && pe.at <= p.end());
            let typing = overlay.typing_style.as_ref().filter(|(pi, _)| *pi == i).map(|(_, s)| s);
            let (x0, x1) = content_box(flow.width, plan);
            let key = para_key(p, plan, syntax.get(&i).map(|v| v.as_slice()), preedit, typing, &self.defaults);
            let placer = Placer { flow, x0, x1 };
            let (shaped, lines) = self.place_para(key, p, plan, syntax.get(&i).map(|v| v.as_slice()), preedit, typing, &placer, y);
            let top = lines.first().map_or(y, |l| l.top);
            let bottom = lines.last().map_or(y, |l| l.bottom);
            for l in shaped.layout.lines() {
                let m = l.metrics();
                let right = if shaped.rtl { flow.width - (m.offset + m.inline_min_coord) } else { m.offset + m.inline_min_coord + m.advance };
                content_width = content_width.max(right.max(0.0));
            }
            let marker = plan.label.clone().map(|k| self.place_marker(k, p, plan, &lines, x0, x1));
            paragraphs.push(ParaLayout {
                start: p.start,
                char_len: p.char_len,
                shaped,
                lines,
                top,
                bottom,
                marker,
                style: p.style.clone(),
                content_x: (x0, x1),
            });
            y = bottom + plan.space_after;
        }
        if self.generation % 64 == 0 {
            let g = self.generation;
            self.cache.retain(|_, e| g - e.used < 64);
        }
        let page_count = match flow.pagination {
            Some(pg) => ((y - 0.01).max(0.0) / pg.page_height).floor() as usize + 1,
            None => 1,
        };
        let mut layout = FieldLayout {
            paragraphs,
            width: flow.width,
            bottom: y,
            content_width,
            page_count,
            code_blocks: Vec::new(),
            display: DisplayList::new(),
            len: snap.len,
        };
        layout.display = self.build_display(&layout, &plans, snap, overlay, flow);
        layout.code_blocks = code_block_infos(&layout, &plans, &self.theme, flow);
        layout
    }

    /// Prépare les paramètres de chaque paragraphe (direction, retraits, numéros, blocs).
    fn plan(&mut self, snap: &FieldSnapshot) -> Vec<ParaPlan> {
        let th = &self.theme;
        let n = snap.paragraphs.len();
        let mut plans = Vec::with_capacity(n);
        let mut counters: Vec<u32> = Vec::new();
        let mut prev_rtl = false;
        let mut block = 0usize;
        for (i, p) in snap.paragraphs.iter().enumerate() {
            let s = &p.style;
            let rtl = match s.direction {
                WritingDirection::LeftToRight => false,
                WritingDirection::RightToLeft => true,
                WritingDirection::Natural => match unicode_bidi::get_base_direction(p.text.as_str()) {
                    unicode_bidi::Direction::Rtl => true,
                    unicode_bidi::Direction::Ltr => false,
                    unicode_bidi::Direction::Mixed => prev_rtl,
                },
            };
            prev_rtl = rtl;
            let level = s.indent as usize;
            let label = match s.list {
                ListKind::Number => {
                    counters.truncate(level + 1);
                    counters.resize(level + 1, 0);
                    counters[level] += 1;
                    Some(MarkerKind::Number(number_label(counters[level], level)))
                }
                ListKind::Bullet | ListKind::CheckBox => {
                    counters.truncate(level);
                    Some(if s.list == ListKind::Bullet {
                        MarkerKind::Bullet(level as u8)
                    } else {
                        MarkerKind::CheckBox { checked: s.checked }
                    })
                }
                _ => {
                    counters.clear();
                    None
                }
            };
            let prev = i.checked_sub(1).map(|j| snap.paragraphs[j].style.list);
            let next = snap.paragraphs.get(i + 1).map(|q| q.style.list);
            let is_block = matches!(s.list, ListKind::CodeBlock | ListKind::BlockQuote);
            let first = is_block && prev != Some(s.list);
            let last = is_block && next != Some(s.list);
            if s.list == ListKind::CodeBlock && first {
                block += 1;
            }
            let indent = level as f32 * th.indent_step;
            let (start_inset, end_inset, before, after) = match s.list {
                ListKind::Bullet | ListKind::Number | ListKind::CheckBox => (indent + th.list_gutter, 0.0, 0.0, 0.0),
                ListKind::BlockQuote => (
                    indent + th.quote_bar_width + th.quote_padding,
                    0.0,
                    if first { th.block_spacing } else { 0.0 },
                    if last { th.block_spacing } else { 0.0 },
                ),
                ListKind::CodeBlock => (
                    indent + th.code_block_padding.1,
                    th.code_block_padding.1,
                    if first { th.block_spacing + th.code_block_padding.0 } else { 0.0 },
                    if last { th.block_spacing + th.code_block_padding.0 } else { 0.0 },
                ),
                ListKind::None => (indent, 0.0, 0.0, 0.0),
            };
            plans.push(ParaPlan {
                rtl,
                kind: s.list,
                space_before: before,
                space_after: after,
                start_inset,
                end_inset,
                label,
                code_block: (s.list == ListKind::CodeBlock).then_some(block),
            });
        }
        plans
    }

    fn highlight_blocks(&mut self, snap: &FieldSnapshot, plans: &[ParaPlan]) -> HashMap<usize, Vec<SyntaxSpan>> {
        let mut out = HashMap::new();
        let mut i = 0;
        while i < plans.len() {
            let Some(b) = plans[i].code_block else {
                i += 1;
                continue;
            };
            let mut j = i;
            while j < plans.len() && plans[j].code_block == Some(b) {
                j += 1;
            }
            let lang = snap.paragraphs[i].style.code_language.clone();
            let lines: Vec<&str> = snap.paragraphs[i..j].iter().map(|p| p.text.as_str()).collect();
            let spans = self.highlighter.highlight(lang.as_deref(), &lines);
            for (k, s) in spans.into_iter().enumerate() {
                if !s.is_empty() {
                    out.insert(i + k, s);
                }
            }
            i = j;
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn place_para(
        &mut self,
        key: u64,
        p: &ParaSnapshot,
        plan: &ParaPlan,
        syntax: Option<&[SyntaxSpan]>,
        preedit: Option<&Preedit>,
        typing: Option<&CharStyle>,
        placer: &Placer<'_>,
        y: f32,
    ) -> (Arc<ShapedPara>, Vec<LinePlacement>) {
        let generation = self.generation;
        if let Some(e) = self.cache.get_mut(&key) {
            e.used = generation;
            let shaped = e.shaped.clone();
            if let Some(lines) = placer.replay(&shaped, p.start, y) {
                self.stats.reused += 1;
                return (shaped, lines);
            }
            // Habillage différent : on recoupe une copie déjà façonnée.
            let mut copy = ShapedPara {
                layout: shaped.layout.clone(),
                spans: shaped.spans.clone(),
                text: shaped.text.clone(),
                char_bytes: shaped.char_bytes.clone(),
                preedit: shaped.preedit,
                boxes: Vec::new(),
                rtl: shaped.rtl,
                line_display: std::sync::OnceLock::new(),
            };
            let lines = placer.break_into(&mut copy, p.start, y);
            self.stats.rebroken += 1;
            return (Arc::new(copy), lines);
        }
        let mut shaped = self.shape(p, plan, syntax, preedit, typing);
        let lines = placer.break_into(&mut shaped, p.start, y);
        self.stats.shaped += 1;
        let shaped = Arc::new(shaped);
        // On ne met en cache que la coupure « sans obstacle » (segments constants).
        if shaped.boxes.iter().all(|b| (b.0 - placer.x0).abs() < 0.01 && (b.1 - placer.x1).abs() < 0.01) {
            self.cache.insert(key, CacheEntry { shaped: shaped.clone(), used: generation });
        }
        (shaped, lines)
    }

    /// Façonne un paragraphe (sans le couper).
    fn shape(
        &mut self,
        p: &ParaSnapshot,
        plan: &ParaPlan,
        syntax: Option<&[SyntaxSpan]>,
        preedit: Option<&Preedit>,
        typing: Option<&CharStyle>,
    ) -> ShapedPara {
        let th = self.theme.clone();
        let defaults = self.defaults.clone();
        let is_code = plan.kind == ListKind::CodeBlock;
        let quote = plan.kind == ListKind::BlockQuote;
        let dim = matches!(plan.label, Some(MarkerKind::CheckBox { checked: true })) && th.checked_text_alpha < 255;

        // Texte avec la composition IME insérée.
        let mut text = p.text.clone();
        let mut pre = None;
        if let Some(pe) = preedit {
            let rel = pe.at - p.start;
            let b = p.byte_of(rel);
            text.insert_str(b, &pe.text);
            pre = Some((b, pe.text.len(), rel));
        }
        let mut char_bytes: Vec<usize> = text.char_indices().map(|(b, _)| b).collect();
        char_bytes.push(text.len());

        // Segments : (plage d'octets, style de caractère, couleur syntaxique, composition).
        struct Seg {
            bytes: Range<usize>,
            style: CharStyle,
            syntax: Option<Color>,
            preedit: bool,
        }
        let mut segs: Vec<Seg> = Vec::new();
        let to_byte = |rel: usize| -> usize {
            let b = p.byte_of(rel);
            match pre {
                Some((pb, plen, _)) if b >= pb => b + plen,
                _ => b,
            }
        };
        for r in &p.runs {
            // Découpe par couleur syntaxique (blocs de code) et autour de la composition.
            let mut cuts: Vec<usize> = vec![r.range.start, r.range.end];
            if let Some(sx) = syntax {
                for s in sx {
                    for c in [s.range.start, s.range.end] {
                        if c > r.range.start && c < r.range.end {
                            cuts.push(c);
                        }
                    }
                }
            }
            if let Some((_, _, at)) = pre {
                if at > r.range.start && at < r.range.end {
                    cuts.push(at);
                }
            }
            cuts.sort_unstable();
            cuts.dedup();
            for w in cuts.windows(2) {
                let color = syntax.and_then(|sx| sx.iter().find(|s| s.range.start <= w[0] && w[0] < s.range.end)).map(|s| s.color);
                segs.push(Seg { bytes: to_byte(w[0])..to_byte(w[1]), style: r.style.clone(), syntax: color, preedit: false });
            }
        }
        if let Some((pb, plen, at)) = pre {
            if plen > 0 {
                let style = if at > 0 { p.style_at(at - 1) } else { p.style_at(0) }.cloned().or_else(|| typing.cloned()).unwrap_or_default();
                segs.push(Seg { bytes: pb..pb + plen, style, syntax: None, preedit: true });
            }
        }

        let base_style = typing.cloned().unwrap_or_default();
        let fonts = &mut self.fonts;
        let default_family = if is_code {
            fonts.stack_for(MONO_FONT_FAMILY)
        } else {
            fonts.stack_for(defaults.family_of(&base_style))
        };
        let base_size = defaults.size_of(&base_style) * if is_code { th.code_scale } else { 1.0 };
        let mut spans = vec![SpanStyle { color: defaults.color, ..Default::default() }];
        let mut stacks: Vec<(Range<usize>, Arc<str>)> = Vec::new();
        for s in &segs {
            let family = if is_code || s.style.code {
                fonts.stack_for(MONO_FONT_FAMILY)
            } else {
                fonts.stack_for(defaults.family_of(&s.style))
            };
            stacks.push((s.bytes.clone(), family));
        }
        let line_spacing = if p.style.line_spacing.is_finite() && p.style.line_spacing > 0.0 { p.style.line_spacing } else { 1.0 };

        let mut b = self.fonts.layout_cx.ranged_builder(&mut self.fonts.font_cx, &text, 1.0, false);
        b.set_base_direction(if plan.rtl { BaseDirection::Rtl } else { BaseDirection::Ltr });
        b.push_default(StyleProperty::FontFamily(parley::FontFamily::Source(default_family.to_string().into())));
        b.push_default(StyleProperty::FontSize(base_size));
        b.push_default(StyleProperty::LineHeight(LineHeight::MetricsRelative(line_spacing)));
        b.push_default(StyleProperty::OverflowWrap(OverflowWrap::Anywhere));
        b.push_default(StyleProperty::Brush(SpanBrush(0)));
        if base_style.bold {
            b.push_default(StyleProperty::FontWeight(FontWeight::BOLD));
        }
        for (s, (range, family)) in segs.iter().zip(stacks) {
            if range.is_empty() {
                continue;
            }
            let st = &s.style;
            let mut size = defaults.size_of(st);
            if is_code || st.code {
                size *= th.code_scale;
            }
            if st.superscript || st.subscript {
                size *= th.script_scale;
            }
            b.push(StyleProperty::FontFamily(parley::FontFamily::Source(family.to_string().into())), range.clone());
            if is_code || st.code {
                // Pas de ligatures de programmation (« -> » reste deux caractères).
                b.push(StyleProperty::FontFeatures(parley::FontFeatures::Source("\"calt\" 0, \"liga\" 0".into())), range.clone());
            }
            b.push(StyleProperty::FontSize(size), range.clone());
            b.push(StyleProperty::FontWeight(if st.bold { FontWeight::BOLD } else { FontWeight::NORMAL }), range.clone());
            if st.italic {
                b.push(StyleProperty::FontStyle(FontStyle::Italic), range.clone());
            }
            if st.superscript {
                b.push(StyleProperty::VerticalAlign(VerticalAlign::SUPER), range.clone());
            } else if st.subscript {
                b.push(StyleProperty::VerticalAlign(VerticalAlign::SUB), range.clone());
            }
            let mut color = st.color.unwrap_or(defaults.color);
            if let Some(c) = s.syntax {
                color = c;
            } else if st.link.is_some() {
                color = st.color.unwrap_or(defaults.link_color);
            } else if st.code && st.color.is_none() {
                color = th.inline_code_text.unwrap_or(color);
            } else if quote && st.color.is_none() {
                color = th.quote_text.unwrap_or(color);
            }
            if dim {
                color.a = ((color.a as u32 * th.checked_text_alpha as u32) / 255) as u8;
            }
            let span = SpanStyle {
                color,
                highlight: st.highlight,
                underline: st.underline || st.link.is_some(),
                strikethrough: st.strikethrough,
                link: st.link.clone(),
                code: st.code && !is_code,
                preedit: s.preedit,
            };
            let idx = match spans.iter().position(|x| *x == span) {
                Some(i) => i,
                None => {
                    spans.push(span);
                    spans.len() - 1
                }
            };
            b.push(StyleProperty::Brush(SpanBrush(idx as u32)), range.clone());
        }
        // Graphèmes en présentation émoji (sélecteur U+FE0F, séquences ZWJ, drapeaux) : police
        // d'émojis d'abord, même si la police du texte possède un glyphe noir et blanc.
        {
            use unicode_segmentation::UnicodeSegmentation;
            for (i, g) in text.grapheme_indices(true) {
                let emoji = g.contains('\u{fe0f}')
                    || (g.contains('\u{200d}') && g.chars().any(|c| c as u32 >= 0x1f000))
                    || g.chars().next().is_some_and(|c| (0x1f1e6..=0x1f1ff).contains(&(c as u32)));
                if emoji {
                    b.push(StyleProperty::FontFamily(parley::FontFamily::Source(EMOJI_STACK.into())), i..i + g.len());
                }
            }
        }
        let mut layout: Layout<SpanBrush> = b.build(&text);
        let align = match p.style.alignment {
            ParaAlign::Natural => Alignment::Start,
            ParaAlign::Left => Alignment::Left,
            ParaAlign::Center => Alignment::Center,
            ParaAlign::Right => Alignment::Right,
        };
        layout.set_alignment(align, AlignmentOptions::default());
        ShapedPara { layout, spans, text, char_bytes, preedit: pre, boxes: Vec::new(), rtl: plan.rtl, line_display: std::sync::OnceLock::new() }
    }

    fn place_marker(&mut self, kind: MarkerKind, p: &ParaSnapshot, plan: &ParaPlan, lines: &[LinePlacement], x0: f32, x1: f32) -> Marker {
        let first = lines.first().copied().unwrap_or(LinePlacement {
            top: 0.0,
            bottom: 0.0,
            baseline: 0.0,
            dy: 0.0,
            ascent: 0.0,
            descent: 0.0,
            chars: (0, 0),
        });
        let st = p.runs.first().map(|r| r.style.clone()).unwrap_or_default();
        let size = self.defaults.size_of(&st);
        let gutter = self.theme.list_gutter;
        // Zone du marqueur : la gouttière avant le contenu (à droite en RTL).
        let (gx0, gx1) = if plan.rtl { (x1, x1 + gutter) } else { (x0 - gutter, x0) };
        let mid = first.baseline - size * 0.36;
        match &kind {
            MarkerKind::Bullet(_) => {
                let r = (size * 0.19).max(2.0);
                let cx = if plan.rtl { gx0 + gutter * 0.4 } else { gx1 - gutter * 0.4 };
                Marker { rect: rect(cx - r, mid - r, 2.0 * r, 2.0 * r), kind }
            }
            MarkerKind::CheckBox { .. } => {
                let s = (size * 1.0).clamp(10.0, 28.0);
                let cx = if plan.rtl { gx0 + gutter * 0.45 } else { gx1 - gutter * 0.45 };
                let cy = first.baseline - size * 0.36;
                Marker { rect: rect(cx - s / 2.0, cy - s / 2.0, s, s), kind }
            }
            MarkerKind::Number(label) => {
                let (_, w) = &*self.marker_glyphs(label, &st, 0.0, 0.0);
                let w = *w;
                let x = if plan.rtl { gx0 + 6.0 } else { gx1 - 6.0 - w };
                Marker { rect: rect(x, first.baseline - size, w, size * 1.25), kind }
            }
        }
    }

    /// Glyphes d'un numéro de liste (mis en cache), placés à `(x, baseline)`.
    fn marker_glyphs(&mut self, label: &str, st: &CharStyle, x: f32, baseline: f32) -> Arc<(Vec<GlyphRunItem>, f32)> {
        let family = self.defaults.family_of(st).to_owned();
        let size = self.defaults.size_of(st);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (label, &family, size.to_bits(), st.bold).hash(&mut h);
        let key = h.finish();
        let base = if let Some(m) = self.markers.get(&key) {
            m.clone()
        } else {
            let stack = self.fonts.stack_for(&family);
            let mut b = self.fonts.layout_cx.ranged_builder(&mut self.fonts.font_cx, label, 1.0, false);
            b.push_default(StyleProperty::FontFamily(parley::FontFamily::Source(stack.to_string().into())));
            b.push_default(StyleProperty::FontSize(size));
            b.push_default(StyleProperty::Brush(SpanBrush(0)));
            if st.bold {
                b.push_default(StyleProperty::FontWeight(FontWeight::BOLD));
            }
            let mut l: Layout<SpanBrush> = b.build(label);
            l.break_all_lines(None);
            let mut runs = Vec::new();
            let mut width: f32 = 0.0;
            for line in l.lines() {
                let base = line.metrics().baseline;
                width = width.max(line.metrics().advance);
                for item in line.items() {
                    if let PositionedLayoutItem::GlyphRun(gr) = item {
                        let mut g = glyph_item(&gr, self.defaults.color);
                        for gl in &mut g.glyphs {
                            gl.y -= base;
                        }
                        runs.push(g);
                    }
                }
            }
            let m = Arc::new((runs, width));
            self.markers.insert(key, m.clone());
            m
        };
        if x == 0.0 && baseline == 0.0 {
            return base;
        }
        let mut runs = base.0.clone();
        for r in &mut runs {
            for g in &mut r.glyphs {
                g.x += x;
                g.y += baseline;
            }
        }
        Arc::new((runs, base.1))
    }

    fn build_display(&mut self, l: &FieldLayout, plans: &[ParaPlan], snap: &FieldSnapshot, overlay: &Overlay, flow: &Flow) -> DisplayList {
        let th = self.theme.clone();
        let mut back = Vec::new();
        let mut glyphs = Vec::new();
        let mut front = Vec::new();

        // Fonds des blocs de code et barres de citation, par segments contigus.
        let mut segs: Vec<(ListKind, f32, f32, f32, f32)> = Vec::new(); // (sorte, x0, x1, haut, bas)
        for (i, pl) in l.paragraphs.iter().enumerate() {
            let plan = &plans[i];
            if !matches!(plan.kind, ListKind::CodeBlock | ListKind::BlockQuote) {
                continue;
            }
            let indent = pl.style.indent as f32 * th.indent_step;
            let (bx0, bx1) = if plan.rtl { (0.0, flow.width - indent) } else { (indent, flow.width) };
            let first_in_block = i == 0 || plans[i - 1].kind != plan.kind;
            let last_in_block = i + 1 >= plans.len() || plans[i + 1].kind != plan.kind;
            let pad = if plan.kind == ListKind::CodeBlock { th.code_block_padding.0 } else { 0.0 };
            for (k, line) in pl.lines.iter().enumerate() {
                let top = line.top - if k == 0 && first_in_block { pad } else { 0.0 };
                let bottom = line.bottom + if k + 1 == pl.lines.len() && last_in_block { pad } else { 0.0 };
                match segs.last_mut() {
                    Some(s) if s.0 == plan.kind && (top - s.4).abs() < 0.5 && !(k == 0 && first_in_block) => s.4 = bottom,
                    _ => segs.push((plan.kind, bx0, bx1, top, bottom)),
                }
            }
        }
        for (kind, x0, x1, top, bottom) in segs {
            if kind == ListKind::CodeBlock {
                back.push(DisplayItem::FillRect { rect: rect(x0, top, x1 - x0, bottom - top), color: th.code_block_bg, radius: th.code_block_radius });
            } else {
                back.push(DisplayItem::FillRect { rect: rect(x0, top, th.quote_bar_width, bottom - top), color: th.quote_bar, radius: th.quote_bar_width / 2.0 });
            }
        }

        for (i, pl) in l.paragraphs.iter().enumerate() {
            let sh = &pl.shaped;
            for (ld, place) in sh.line_display(&th).iter().zip(&pl.lines) {
                let group = |v: &Option<Arc<Vec<DisplayItem>>>| v.as_ref().map(|items| DisplayItem::Group { items: items.clone(), dx: 0.0, dy: place.dy });
                back.extend(group(&ld.back));
                glyphs.extend(group(&ld.glyphs));
                front.extend(group(&ld.front));
            }
            // Marqueur de liste.
            if let Some(m) = &pl.marker {
                let size = snap.paragraphs[i].runs.first().map(|r| self.defaults.size_of(&r.style)).unwrap_or(self.defaults.font_size);
                let color = th.marker_color.unwrap_or(self.defaults.color);
                let r = m.rect;
                let c = Point::new(r.origin.x + r.size.width / 2.0, r.origin.y + r.size.height / 2.0);
                match &m.kind {
                    MarkerKind::Bullet(level) => match level % 3 {
                        0 => front.push(DisplayItem::Circle { center: c, radius: r.size.width / 2.0, color, stroke: None }),
                        1 => front.push(DisplayItem::Circle { center: c, radius: r.size.width / 2.0 - 0.5, color, stroke: Some(1.0) }),
                        _ => front.push(DisplayItem::FillRect { rect: rect(c.x - r.size.width * 0.42, c.y - r.size.width * 0.42, r.size.width * 0.84, r.size.width * 0.84), color, radius: 0.0 }),
                    },
                    MarkerKind::CheckBox { checked } => {
                        let rad = r.size.width * 0.22;
                        if *checked {
                            front.push(DisplayItem::FillRect { rect: r, color: th.checkbox_fill, radius: rad });
                            let s = r.size.width;
                            let (ox, oy) = (r.origin.x, r.origin.y);
                            front.push(DisplayItem::Path {
                                cmds: vec![
                                    PathCmd::MoveTo(Point::new(ox + s * 0.24, oy + s * 0.52)),
                                    PathCmd::LineTo(Point::new(ox + s * 0.42, oy + s * 0.70)),
                                    PathCmd::LineTo(Point::new(ox + s * 0.76, oy + s * 0.32)),
                                ],
                                color: Color::WHITE,
                                stroke: Some((s * 0.12).max(1.2)),
                            });
                        } else {
                            front.push(DisplayItem::StrokeRect { rect: r, color: th.checkbox_border, width: (size / 10.0).clamp(1.0, 2.0), radius: rad });
                        }
                    }
                    MarkerKind::Number(label) => {
                        let st = snap.paragraphs[i].runs.first().map(|r| r.style.clone()).unwrap_or_default();
                        let baseline = pl.lines.first().map_or(0.0, |l| l.baseline);
                        let runs = self.marker_glyphs(label, &st, r.origin.x, baseline);
                        for mut g in runs.0.clone() {
                            g.color = color;
                            glyphs.push(DisplayItem::Glyphs(g));
                        }
                    }
                }
            }
        }
        // Fautes d'orthographe.
        for range in &overlay.misspellings {
            for (r, _) in crate::geometry::range_line_rects(l, range.clone(), false) {
                front.push(DisplayItem::Squiggle {
                    from: Point::new(r.origin.x, r.origin.y + r.size.height - 1.0),
                    length: r.size.width,
                    color: th.misspelling,
                });
            }
        }
        let mut list = DisplayList::new();
        list.items.extend(back);
        list.items.extend(glyphs);
        list.items.extend(front);
        list
    }
}

/// Suite de glyphes parley → élément d'affichage.
pub(crate) fn glyph_item(gr: &parley::GlyphRun<'_, SpanBrush>, color: Color) -> GlyphRunItem {
    let run = gr.run();
    let font = run.font().clone();
    let synth = run.synthesis();
    GlyphRunItem {
        font_key: FontKey::of(&font),
        font,
        font_size: run.font_size(),
        normalized_coords: run.normalized_coords().iter().map(|c| c.to_bits()).collect(),
        embolden: synth.embolden(),
        skew: synth.skew(),
        color,
        glyphs: gr.positioned_glyphs().map(|g| PositionedGlyph { id: g.id, x: g.x, y: g.y }).collect(),
    }
}

/// Pile des polices d'émojis couleur (système), puis repli.
const EMOJI_STACK: &str = "\"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\", \"Twemoji Mozilla\", Inter, sans-serif";

/// Zone horizontale du contenu d'un paragraphe.
fn content_box(width: f32, plan: &ParaPlan) -> (f32, f32) {
    let w = if width.is_finite() { width } else { 1.0e7 };
    if plan.rtl {
        (plan.end_inset, (w - plan.start_inset).max(plan.end_inset + 1.0))
    } else {
        (plan.start_inset, (w - plan.end_inset).max(plan.start_inset + 1.0))
    }
}

/// Libellé d'un numéro de liste : décimal, puis lettres, puis chiffres romains selon le niveau.
pub fn number_label(n: u32, level: usize) -> String {
    match level % 3 {
        0 => format!("{n}."),
        1 => format!("{}.", alpha_label(n)),
        _ => format!("{}.", roman_label(n)),
    }
}

fn alpha_label(mut n: u32) -> String {
    let mut s = Vec::new();
    while n > 0 {
        n -= 1;
        s.push(b'a' + (n % 26) as u8);
        n /= 26;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

fn roman_label(mut n: u32) -> String {
    const T: [(u32, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut s = String::new();
    for (v, r) in T {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

fn hash_style(s: &CharStyle, h: &mut impl Hasher) {
    (s.bold, s.italic, s.underline, s.strikethrough, s.superscript, s.subscript, s.code).hash(h);
    s.highlight.hash(h);
    s.link.hash(h);
    s.color.hash(h);
    s.font_family.hash(h);
    s.font_size.map(f32::to_bits).hash(h);
}

fn para_key(
    p: &ParaSnapshot,
    plan: &ParaPlan,
    syntax: Option<&[SyntaxSpan]>,
    preedit: Option<&Preedit>,
    typing: Option<&CharStyle>,
    d: &TextDefaults,
) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.text.hash(&mut h);
    for r in &p.runs {
        r.range.hash(&mut h);
        hash_style(&r.style, &mut h);
    }
    let s = &p.style;
    (s.line_spacing.to_bits(), format!("{:?}{:?}", s.alignment, s.list)).hash(&mut h);
    plan.rtl.hash(&mut h);
    matches!(plan.label, Some(MarkerKind::CheckBox { checked: true })).hash(&mut h);
    if let Some(sx) = syntax {
        for x in sx {
            (x.range.clone(), x.color).hash(&mut h);
        }
    }
    if let Some(pe) = preedit {
        (pe.at - p.start, &pe.text).hash(&mut h);
    }
    if let Some(t) = typing {
        hash_style(t, &mut h);
    }
    (&d.font_family, d.font_size.to_bits(), d.color, d.link_color).hash(&mut h);
    h.finish()
}

/// Placement vertical et horizontal des lignes dans le flux.
struct Placer<'a> {
    flow: &'a Flow,
    x0: f32,
    x1: f32,
}

impl Placer<'_> {
    /// Trouve la position d'une ligne de hauteur `h` à partir de `y` : (haut, hauteur occupée,
    /// x début, x fin).
    fn place(&self, y: f32, h: f32) -> (f32, f32, f32, f32) {
        let f = self.flow;
        let mut y = y;
        for _ in 0..200 {
            if let Some(pg) = f.pagination {
                let page = (y / pg.page_height).floor().max(0.0);
                let ctop = page * pg.page_height + pg.margin_top;
                let cbot = (page + 1.0) * pg.page_height - pg.margin_bottom;
                if y < ctop {
                    y = ctop;
                }
                if y + h > cbot + 0.01 && h <= cbot - ctop && y > ctop + 0.01 {
                    y = (page + 1.0) * pg.page_height + pg.margin_top;
                    continue;
                }
            }
            let mut occ = h;
            if let Some(g) = f.grid.filter(|g| g.spacing >= 2.0) {
                let k = ((y - g.origin) / g.spacing - 1e-4).ceil();
                y = g.origin + k * g.spacing;
                occ = (h / g.spacing - 1e-3).ceil().max(1.0) * g.spacing;
            }
            if f.exclusions.is_empty() {
                return (y, occ, self.x0, self.x1);
            }
            // Intervalles libres dans la bande [y, y + occ].
            let m = f.exclusion_margin;
            let mut blocked: Vec<(f32, f32, f32)> = f
                .exclusions
                .iter()
                .filter(|r| r.origin.y - m < y + occ && r.origin.y + r.size.height + m > y)
                .map(|r| (r.origin.x - m, r.origin.x + r.size.width + m, r.origin.y + r.size.height + m))
                .collect();
            if blocked.is_empty() {
                return (y, occ, self.x0, self.x1);
            }
            blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut best = (0.0f32, self.x0, self.x0);
            let mut cur = self.x0;
            for (a, b, _) in &blocked {
                if *a > cur {
                    let (s, e) = (cur, a.min(self.x1));
                    if e - s > best.0 {
                        best = (e - s, s, e);
                    }
                }
                cur = cur.max(*b);
            }
            if self.x1 - cur > best.0 {
                best = (self.x1 - cur, cur, self.x1);
            }
            let need = f.min_segment.min(self.x1 - self.x0);
            if best.0 >= need {
                return (y, occ, best.1, best.2);
            }
            // Pas assez de place : passer sous l'obstacle le plus haut.
            y = blocked.iter().map(|b| b.2).fold(f32::INFINITY, f32::min) + 0.01;
        }
        (y, h, self.x0, self.x1)
    }

    /// Coupe un paragraphe façonné en lignes placées.
    fn break_into(&self, sp: &mut ShapedPara, start: usize, y0: f32) -> Vec<LinePlacement> {
        let width = if self.flow.width.is_finite() { self.flow.width } else { 1.0e7 };
        let mut lines: Vec<(f32, f32, f32)> = Vec::new(); // (haut, occupé, bas réel)
        let mut boxes = Vec::new();
        {
            let mut br = sp.layout.break_lines();
            br.state_mut().set_layout_max_advance(width.max(self.x1));
            let mut y = y0;
            let mut h_est = 0.0f32;
            let mut tries = 0;
            loop {
                let (top, _, xs, xe) = self.place(y, h_est);
                br.state_mut().set_line_x(xs);
                br.state_mut().set_line_max_advance((xe - xs).max(1.0));
                match br.break_next() {
                    None => break,
                    Some(YieldData::LineBreak(d)) => {
                        let h = (d.metrics.block_max_coord - d.metrics.block_min_coord).max(d.metrics.line_height);
                        let (top2, occ, xs2, xe2) = self.place(y, h);
                        if ((top2 - top).abs() > 0.01 || (xs2 - xs).abs() > 0.01 || (xe2 - xe).abs() > 0.01) && tries < 4 {
                            br.revert();
                            h_est = h;
                            tries += 1;
                            continue;
                        }
                        tries = 0;
                        lines.push((top2, occ, h));
                        boxes.push((xs, xe));
                        y = top2 + occ;
                        h_est = h;
                    }
                    Some(YieldData::MaxHeightExceeded(_)) => break,
                    Some(YieldData::InlineBoxBreak(_)) => {
                        let x = br.state().line_x();
                        br.state_mut().append_inline_box_to_line(x, 0.0, 0.0);
                    }
                }
            }
            br.finish();
        }
        sp.boxes = boxes;
        self.finish_lines(sp, start, &lines)
    }

    fn finish_lines(&self, sp: &ShapedPara, start: usize, lines: &[(f32, f32, f32)]) -> Vec<LinePlacement> {
        let mut out = Vec::with_capacity(lines.len());
        for (line, &(top, occ, _)) in sp.layout.lines().zip(lines) {
            let m = line.metrics();
            let asc_box = m.baseline - m.block_min_coord;
            let baseline = match self.flow.grid.filter(|g| g.spacing >= 2.0) {
                Some(g) => top + occ - g.baseline_offset,
                None => top + asc_box,
            };
            let tr = line.text_range();
            out.push(LinePlacement {
                top,
                bottom: top + occ,
                baseline,
                dy: baseline - m.baseline,
                ascent: m.baseline - m.content_block_min_coord,
                descent: m.content_block_max_coord - m.baseline,
                chars: (start + sp.char_of_byte(tr.start), start + sp.char_of_byte(tr.end)),
            });
        }
        out
    }

    /// Replace une coupure existante si les segments de ligne n'ont pas changé.
    fn replay(&self, sp: &ShapedPara, start: usize, y0: f32) -> Option<Vec<LinePlacement>> {
        let mut y = y0;
        let mut lines = Vec::with_capacity(sp.boxes.len());
        if sp.boxes.len() != sp.layout.len() {
            return None;
        }
        for (line, b) in sp.layout.lines().zip(&sp.boxes) {
            let m = line.metrics();
            let h = (m.block_max_coord - m.block_min_coord).max(m.line_height);
            let (top, occ, xs, xe) = self.place(y, h);
            if (xs - b.0).abs() > 0.01 || (xe - b.1).abs() > 0.01 {
                return None;
            }
            lines.push((top, occ, h));
            y = top + occ;
        }
        Some(self.finish_lines(sp, start, &lines))
    }
}

fn code_block_infos(l: &FieldLayout, plans: &[ParaPlan], th: &TextTheme, flow: &Flow) -> Vec<CodeBlockInfo> {
    let mut out: Vec<CodeBlockInfo> = Vec::new();
    let mut i = 0;
    while i < plans.len() {
        let Some(b) = plans[i].code_block else {
            i += 1;
            continue;
        };
        let mut j = i;
        while j < plans.len() && plans[j].code_block == Some(b) {
            j += 1;
        }
        let first = &l.paragraphs[i];
        let last = &l.paragraphs[j - 1];
        let indent = first.style.indent as f32 * th.indent_step;
        let pad = th.code_block_padding.0;
        out.push(CodeBlockInfo {
            rect: rect(indent, first.top - pad, flow.width.min(1.0e7) - indent, last.bottom - first.top + 2.0 * pad),
            language: first.style.code_language.clone(),
            paragraphs: i..j,
        });
        i = j;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(number_label(3, 0), "3.");
        assert_eq!(number_label(2, 1), "b.");
        assert_eq!(number_label(28, 1), "ab.");
        assert_eq!(number_label(4, 2), "iv.");
    }
}
