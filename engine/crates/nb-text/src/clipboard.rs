//! Presse-papiers : fragment riche (format Dowze Note en JSON), texte brut, HTML, Markdown.
//!
//! La coquille de chaque plateforme lit et écrit le presse-papiers système ; ce module ne fait
//! que convertir. Types MIME : [`RICH_MIME`] pour le format Dowze Note (copie entre notes, styles
//! exacts), `text/html`, `text/markdown`, `text/plain`.

use std::ops::Range;

use nb_model::ids::EntityId;
use nb_model::note::Note;
use nb_model::text::{CharStyle, CharStylePatch, ParagraphStyle};
use serde::{Deserialize, Serialize};

use crate::snapshot::FieldSnapshot;

/// Type MIME du format riche Dowze Note.
pub const RICH_MIME: &str = "application/x-dowze-note-rich-text+json";
/// Version du format riche.
pub const RICH_FORMAT: u32 = 1;

/// Mode de collage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PasteMode {
    /// Coller avec les styles.
    #[default]
    Rich,
    /// « Coller en adaptant le style » (⌘⇧V) : texte seul.
    MatchStyle,
}

/// Suite stylée d'un fragment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct FragmentRun {
    /// Texte (sans saut de ligne).
    pub text: String,
    /// Style.
    pub style: CharStyle,
}

/// Paragraphe d'un fragment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct FragmentParagraph {
    /// Style de paragraphe.
    pub style: ParagraphStyle,
    /// Suites.
    pub runs: Vec<FragmentRun>,
}

impl FragmentParagraph {
    /// Nombre de caractères.
    pub fn char_len(&self) -> usize {
        self.runs.iter().map(|r| r.text.chars().count()).sum()
    }

    /// Texte brut.
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }

    /// Ajoute du texte (fusionné avec la dernière suite de même style).
    pub fn push(&mut self, text: &str, style: &CharStyle) {
        if text.is_empty() {
            return;
        }
        match self.runs.last_mut() {
            Some(r) if r.style == *style => r.text.push_str(text),
            _ => self.runs.push(FragmentRun { text: text.to_owned(), style: style.clone() }),
        }
    }
}

/// Fragment de texte riche (copie, collage, import).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct RichFragment {
    /// Version du format.
    pub format: u32,
    /// Paragraphes.
    pub paragraphs: Vec<FragmentParagraph>,
}

impl RichFragment {
    /// Fragment d'une plage d'un champ.
    pub fn from_snapshot(snap: &FieldSnapshot, range: Range<usize>) -> Self {
        let mut paragraphs = Vec::new();
        for pi in snap.para_range(range.clone()) {
            let p = &snap.paragraphs[pi];
            let a = range.start.max(p.start) - p.start;
            let b = range.end.min(p.end()).max(p.start) - p.start;
            let mut fp = FragmentParagraph { style: p.style.clone(), runs: Vec::new() };
            for r in &p.runs {
                let s = r.range.start.max(a);
                let e = r.range.end.min(b);
                if s < e {
                    let t: String = p.text.chars().skip(s).take(e - s).collect();
                    fp.push(&t, &r.style);
                }
            }
            paragraphs.push(fp);
        }
        RichFragment { format: RICH_FORMAT, paragraphs }
    }

    /// Fragment d'un texte brut.
    pub fn from_plain(text: &str) -> Self {
        let paragraphs = text
            .split('\n')
            .map(|l| {
                let mut p = FragmentParagraph::default();
                p.push(l.trim_end_matches('\r'), &CharStyle::default());
                p
            })
            .collect();
        RichFragment { format: RICH_FORMAT, paragraphs }
    }

    /// Texte brut (paragraphes séparés par `\n`).
    pub fn plain_text(&self) -> String {
        self.paragraphs.iter().map(FragmentParagraph::text).collect::<Vec<_>>().join("\n")
    }

    /// JSON du format riche.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Lecture du format riche.
    pub fn from_json(s: &str) -> Option<Self> {
        serde_json::from_str::<RichFragment>(s).ok().filter(|f| f.format <= RICH_FORMAT)
    }
}

/// Contenu échangé avec le presse-papiers système.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ClipboardData {
    /// `text/plain`.
    pub plain: String,
    /// `text/html`.
    pub html: Option<String>,
    /// `text/markdown`.
    pub markdown: Option<String>,
    /// [`RICH_MIME`].
    pub rich: Option<String>,
}

impl ClipboardData {
    /// Toutes les représentations d'un fragment.
    pub fn from_fragment(f: &RichFragment) -> Self {
        ClipboardData {
            plain: f.plain_text(),
            html: Some(crate::html::to_html(f)),
            markdown: Some(crate::markdown::to_markdown(f)),
            rich: Some(f.to_json()),
        }
    }

    /// Texte brut seul.
    pub fn plain(text: &str) -> Self {
        ClipboardData { plain: text.to_owned(), ..Default::default() }
    }

    /// Fragment à coller : format riche, sinon HTML ; `None` pour du texte brut seul.
    pub fn to_fragment(&self) -> Option<RichFragment> {
        if let Some(f) = self.rich.as_deref().and_then(RichFragment::from_json) {
            return Some(f);
        }
        self.html.as_deref().map(crate::html::parse_html)
    }
}

/// Pose les styles d'un fragment inséré en `pos` : efface les marques héritées puis applique
/// les styles non nuls de chaque suite (les liens dans des ops séparées).
pub(crate) fn apply_fragment_styles(field: EntityId, note: &mut Note, pos: usize, frag: &RichFragment) {
    let total: usize = frag.paragraphs.iter().map(|p| p.char_len() + 1).sum::<usize>().saturating_sub(1);
    if total == 0 {
        return;
    }
    note.clear_char_style(field, pos..pos + total);
    let mut at = pos;
    for p in &frag.paragraphs {
        for r in &p.runs {
            let n = r.text.chars().count();
            if n > 0 && r.style != CharStyle::default() {
                let mut patch: CharStylePatch = r.style.clone().into();
                let link = patch.link.take();
                // Champs à leur valeur par défaut inutiles après l'effacement.
                let d: CharStylePatch = CharStyle::default().into();
                macro_rules! strip {
                    ($($f:ident),*) => { $( if patch.$f == d.$f { patch.$f = None; } )* };
                }
                strip!(bold, italic, underline, strikethrough, highlight, color, font_family, font_size, superscript, subscript, code);
                if !patch.is_empty() {
                    note.set_char_style(field, at..at + n, patch);
                }
                if let Some(Some(url)) = link {
                    note.set_char_style(field, at..at + n, CharStylePatch { link: Some(Some(url)), ..Default::default() });
                }
            }
            at += n;
        }
        at += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip() {
        let mut p = FragmentParagraph::default();
        p.push("gras", &CharStyle { bold: true, ..Default::default() });
        p.push(" normal", &CharStyle::default());
        let f = RichFragment { format: RICH_FORMAT, paragraphs: vec![p, FragmentParagraph::default()] };
        let j = f.to_json();
        assert_eq!(RichFragment::from_json(&j), Some(f.clone()));
        assert_eq!(f.plain_text(), "gras normal\n");
    }
}
