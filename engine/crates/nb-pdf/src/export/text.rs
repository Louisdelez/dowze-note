//! Texte à l'export : suites de glyphes positionnés.
//!
//! La mise en page du texte riche appartient à `nb-text` (parley + fontique). Ce module définit
//! le **contrat** ([`TextLayout`]) que `nb-text` implémentera, et une mise en page de secours
//! ([`BasicTextLayout`]) : une seule police, retour à la ligne au mot, tailles, couleurs, liens,
//! soulignement et barré des styles de caractère. Dans les deux cas le PDF contient du **vrai
//! texte** (police sous-ensemble incorporée, `ToUnicode`) : il se sélectionne et se recherche.

use std::sync::Arc;

use nb_model::ids::{EntityId, PageId};
use nb_model::op::BODY_TEXT;
use nb_model::state::NoteState;
use nb_model::values::{Color, Size};
use skrifa::instance::{LocationRef, Size as SkSize};
use skrifa::{FontRef, MetadataProvider};

/// Données d'une police (fichier TrueType/OpenType, indice dans une collection).
#[derive(Clone, Debug)]
pub struct FontData {
    /// Octets du fichier.
    pub data: Arc<Vec<u8>>,
    /// Indice de la face.
    pub index: u32,
}

impl PartialEq for FontData {
    fn eq(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.data, &o.data) && self.index == o.index
    }
}

/// Glyphe positionné (avances et décalages en **cadratins**, à multiplier par la taille).
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    /// Identifiant du glyphe dans la police.
    pub id: u32,
    /// Avance horizontale.
    pub x_advance: f32,
    /// Décalage horizontal.
    pub x_offset: f32,
    /// Décalage vertical (vers le haut).
    pub y_offset: f32,
    /// Octets du texte source couverts par ce glyphe (grappe).
    pub cluster: core::ops::Range<usize>,
}

/// Suite de glyphes de même police, taille et couleur sur une ligne.
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphRun {
    /// Police.
    pub font: FontData,
    /// Taille (pt).
    pub size: f32,
    /// Couleur.
    pub color: Color,
    /// Début de la ligne de base, dans le repère du champ (bloc : coin haut gauche du bloc ;
    /// corps de la note : page).
    pub origin: (f32, f32),
    /// Glyphes.
    pub glyphs: Vec<Glyph>,
    /// Texte source (pour `ToUnicode` / `ActualText`).
    pub text: String,
    /// Lien porté par le texte.
    pub link: Option<String>,
    /// Souligné.
    pub underline: bool,
    /// Barré.
    pub strikethrough: bool,
    /// Surlignage de fond.
    pub highlight: Option<Color>,
}

impl GlyphRun {
    /// Largeur de la suite (pt).
    pub fn width(&self) -> f32 {
        self.glyphs.iter().map(|g| g.x_advance).sum::<f32>() * self.size
    }
}

/// Mise en page du texte pour l'export (implémentée par `nb-text`).
pub trait TextLayout: Send + Sync {
    /// Suites de glyphes d'un champ de texte (bloc texte, cellule, légende) de largeur `width`.
    fn layout_field(&self, state: &NoteState, field: EntityId, width: f32) -> Vec<GlyphRun>;

    /// Corps de la note (`BODY_TEXT`), réparti sur les pages : `(page, suites)`. `content`
    /// donne, pour chaque page visible, sa zone d'écriture `(page, x, y, largeur, hauteur)`.
    fn layout_body(&self, state: &NoteState, content: &[(PageId, f32, f32, f32, f32)]) -> Vec<(PageId, Vec<GlyphRun>)> {
        let _ = (state, content);
        Vec::new()
    }
}

/// Mise en page de secours : une police, retour à la ligne au mot.
pub struct BasicTextLayout {
    font: FontData,
    /// Interligne (multiple de la taille).
    pub line_height: f32,
}

impl BasicTextLayout {
    /// Mise en page avec la police donnée (TrueType/OpenType).
    pub fn new(font: FontData) -> Option<Self> {
        FontRef::from_index(&font.data, font.index).ok()?;
        Some(BasicTextLayout { font, line_height: 1.25 })
    }

    fn font_ref(&self) -> FontRef<'_> {
        FontRef::from_index(&self.font.data, self.font.index).expect("vérifiée à la création")
    }

    /// Glyphes d'une chaîne, avances en cadratins.
    fn shape(&self, text: &str, byte_offset: usize) -> Vec<Glyph> {
        let f = self.font_ref();
        let cmap = f.charmap();
        let upem = f.metrics(SkSize::unscaled(), LocationRef::default()).units_per_em.max(1) as f32;
        let metrics = f.glyph_metrics(SkSize::unscaled(), LocationRef::default());
        text.char_indices()
            .map(|(i, c)| {
                let gid = cmap.map(c).unwrap_or_default();
                let adv = metrics.advance_width(gid).unwrap_or(upem * 0.5) / upem;
                Glyph { id: gid.to_u32(), x_advance: adv, x_offset: 0.0, y_offset: 0.0, cluster: byte_offset + i..byte_offset + i + c.len_utf8() }
            })
            .collect()
    }

    fn ascent(&self) -> f32 {
        let f = self.font_ref();
        let m = f.metrics(SkSize::unscaled(), LocationRef::default());
        m.ascent / m.units_per_em.max(1) as f32
    }

    /// Met en page des paragraphes (suites stylées) dans une largeur ; renvoie les lignes.
    fn layout_paragraphs(&self, state: &NoteState, field: EntityId, width: f32) -> Vec<Line> {
        let Some(text) = state.text(field) else { return Vec::new() };
        let default_size = state.metadata.default_font_size.value.max(1.0);
        let mut lines = Vec::new();
        for para in text.paragraphs() {
            let mut line = Line::default();
            let mut x = 0.0f32;
            let push_word = |line: &mut Line, x: &mut f32, word: Vec<Piece>, lines: &mut Vec<Line>| {
                let w: f32 = word.iter().map(|p| p.width()).sum();
                if *x > 0.0 && *x + w > width {
                    lines.push(std::mem::take(line));
                    *x = 0.0;
                }
                *x += w;
                line.pieces.extend(word);
            };
            let mut word: Vec<Piece> = Vec::new();
            for run in &para.runs {
                let size = run.style.font_size.unwrap_or(default_size).max(1.0);
                for (i, ch) in run.text.char_indices() {
                    let piece = Piece {
                        glyph: self.shape(&ch.to_string(), run.start + i).remove(0),
                        ch,
                        size,
                        color: run.style.color.unwrap_or(Color::BLACK),
                        link: run.style.link.clone(),
                        underline: run.style.underline,
                        strikethrough: run.style.strikethrough,
                        highlight: run.style.highlight,
                    };
                    let space = ch.is_whitespace();
                    word.push(piece);
                    if space {
                        push_word(&mut line, &mut x, std::mem::take(&mut word), &mut lines);
                    }
                }
            }
            push_word(&mut line, &mut x, word, &mut lines);
            if line.pieces.is_empty() {
                line.empty_size = default_size;
            }
            lines.push(line);
        }
        lines
    }

    fn runs_of(&self, lines: &[Line], origin: (f32, f32), max_height: Option<f32>) -> (Vec<GlyphRun>, usize) {
        let mut out = Vec::new();
        let mut y = origin.1;
        let asc = self.ascent();
        for (k, line) in lines.iter().enumerate() {
            let size = line.pieces.iter().map(|p| p.size).fold(line.empty_size, f32::max).max(1.0);
            let lh = size * self.line_height;
            if let Some(h) = max_height {
                if y + lh > origin.1 + h && k > 0 {
                    return (out, k);
                }
            }
            let baseline = y + size * asc.max(0.7);
            let mut x = origin.0;
            let mut cur: Option<GlyphRun> = None;
            for p in &line.pieces {
                let same = cur.as_ref().is_some_and(|r| r.size == p.size && r.color == p.color && r.link == p.link && r.underline == p.underline && r.strikethrough == p.strikethrough && r.highlight == p.highlight);
                if !same {
                    if let Some(r) = cur.take() {
                        x += r.width();
                        out.push(r);
                    }
                    cur = Some(GlyphRun {
                        font: self.font.clone(),
                        size: p.size,
                        color: p.color,
                        origin: (x, baseline),
                        glyphs: Vec::new(),
                        text: String::new(),
                        link: p.link.clone(),
                        underline: p.underline,
                        strikethrough: p.strikethrough,
                        highlight: p.highlight,
                    });
                }
                let r = cur.as_mut().expect("créée");
                let start = r.text.len();
                r.text.push(p.ch);
                let mut g = p.glyph.clone();
                g.cluster = start..r.text.len();
                r.glyphs.push(g);
            }
            if let Some(r) = cur.take() {
                out.push(r);
            }
            y += lh;
        }
        (out, lines.len())
    }
}

#[derive(Clone, Debug)]
struct Piece {
    glyph: Glyph,
    ch: char,
    size: f32,
    color: Color,
    link: Option<String>,
    underline: bool,
    strikethrough: bool,
    highlight: Option<Color>,
}

impl Piece {
    fn width(&self) -> f32 {
        self.glyph.x_advance * self.size
    }
}

#[derive(Clone, Debug, Default)]
struct Line {
    pieces: Vec<Piece>,
    empty_size: f32,
}

impl TextLayout for BasicTextLayout {
    fn layout_field(&self, state: &NoteState, field: EntityId, width: f32) -> Vec<GlyphRun> {
        let lines = self.layout_paragraphs(state, field, width.max(1.0));
        self.runs_of(&lines, (0.0, 0.0), None).0
    }

    fn layout_body(&self, state: &NoteState, content: &[(PageId, f32, f32, f32, f32)]) -> Vec<(PageId, Vec<GlyphRun>)> {
        let Some((_, _, _, w0, _)) = content.first() else { return Vec::new() };
        let lines = self.layout_paragraphs(state, BODY_TEXT, *w0);
        let mut rest: &[Line] = &lines;
        let mut out = Vec::new();
        for (page, x, y, _w, h) in content {
            if rest.is_empty() {
                break;
            }
            let (runs, used) = self.runs_of(rest, (*x, *y), Some(*h));
            out.push((*page, runs));
            rest = &rest[used.max(1).min(rest.len())..];
        }
        out
    }
}

/// Taille d'un texte sur une seule ligne avec la mise en page de secours (outils).
pub fn measure(layout: &BasicTextLayout, text: &str, size: f32) -> Size {
    let w: f32 = layout.shape(text, 0).iter().map(|g| g.x_advance).sum::<f32>() * size;
    Size::new(w, size * layout.line_height)
}
