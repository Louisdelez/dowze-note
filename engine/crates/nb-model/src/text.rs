//! Texte riche répliqué : séquence RGA de caractères + marques de style ancrées aux caractères.
//!
//! * Les caractères sont des éléments [`Rga<char>`](crate::rga::Rga), un par **scalaire
//!   Unicode** (pas par unité UTF-16), comme les `SeqId` du format `.ntb`.
//! * Un style est une **marque** `(début, fin, attributs)` dont les bornes sont des
//!   [`Boundary`] ancrées à des identifiants de caractères (pas à des positions) : elles
//!   survivent aux insertions et suppressions concurrentes. Pour chaque attribut, la marque
//!   vivante d'identifiant le plus grand qui couvre le caractère l'emporte (LWW par attribut et
//!   par caractère). Une marque « effacer » remet les attributs à leur valeur par défaut pour
//!   les marques plus anciennes.
//! * Un paragraphe est identifié par le **saut de ligne qui le précède** (aucun pour le
//!   premier), comme `ModifyParagraphStyle` / `UpdateCheckbox` dans `.ntb` : son style est lu à
//!   cette position (position virtuelle de début de texte pour le premier paragraphe).
//!
//! Coordonnées internes : la position 0 est le début virtuel du texte, l'emplacement *i* du
//! parcours complet (pierres tombales comprises) est en position *i + 1*. Une marque couvre
//! les positions `[début, fin)` : `Start` = 0 en début (1 en fin : premier paragraphe seul),
//! `Before(c)` = pos(c), `After(c)` = pos(c) + 1, `End` = n + 1.
//!
//! Les marques sont annulables : elles portent un registre `deleted`.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::ids::{CharId, FxHashMap, OpId};
use crate::lww::{lww_record, Reg};
use crate::rga::Rga;
use crate::values::Color;

/// Borne d'une plage de texte, ancrée à un caractère.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Boundary {
    /// Juste avant le caractère.
    Before(CharId),
    /// Juste après le caractère.
    After(CharId),
    /// Début du texte (`StartOfDoc`). Employé comme fin, ne couvre que le premier paragraphe.
    Start,
    /// Fin du texte (`EndOfDoc`).
    End,
}

impl Boundary {
    /// Caractère référencé, s'il y en a un.
    pub fn char_id(&self) -> Option<CharId> {
        match *self {
            Boundary::Before(c) | Boundary::After(c) => Some(c),
            _ => None,
        }
    }
}

/// Alignement de paragraphe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Alignment {
    /// Selon la direction d'écriture.
    #[default]
    Natural,
    /// Gauche.
    Left,
    /// Centré.
    Center,
    /// Droite.
    Right,
}

/// Décoration de paragraphe (listes, citations, code).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ListKind {
    /// Paragraphe simple.
    #[default]
    None,
    /// Liste à puces.
    Bullet,
    /// Liste numérotée.
    Number,
    /// Liste de cases à cocher.
    CheckBox,
    /// Citation.
    BlockQuote,
    /// Bloc de code.
    CodeBlock,
}

/// Direction d'écriture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WritingDirection {
    /// Déterminée par le contenu.
    #[default]
    Natural,
    /// Gauche à droite.
    LeftToRight,
    /// Droite à gauche.
    RightToLeft,
}

lww_record! {
    /// Style de caractère résolu (valeurs par défaut = texte normal ; `None` = valeur par défaut
    /// de la note pour la police, la taille et la couleur).
    CharStyle / CharStylePatch / CharStyleRegs {
        /// Gras.
        bold: bool = false,
        /// Italique.
        italic: bool = false,
        /// Souligné.
        underline: bool = false,
        /// Barré.
        strikethrough: bool = false,
        /// Surlignage.
        highlight: Option<Color> = None,
        /// Lien.
        link: Option<String> = None,
        /// Couleur du texte.
        color: Option<Color> = None,
        /// Famille de police.
        font_family: Option<String> = None,
        /// Taille de police.
        font_size: Option<f32> = None,
        /// Exposant.
        superscript: bool = false,
        /// Indice.
        subscript: bool = false,
        /// Code en ligne.
        code: bool = false,
    }
}

lww_record! {
    /// Style de paragraphe résolu.
    ParagraphStyle / ParagraphStylePatch / ParagraphStyleRegs {
        /// Niveau d'indentation.
        indent: u8 = 0,
        /// Alignement.
        alignment: Alignment = Alignment::Natural,
        /// Interligne (multiplicateur).
        line_spacing: f32 = 1.0,
        /// Décoration (liste, citation, code).
        list: ListKind = ListKind::None,
        /// Case cochée (listes de cases à cocher).
        checked: bool = false,
        /// Langage du bloc de code (coloration).
        code_language: Option<String> = None,
        /// Direction d'écriture.
        direction: WritingDirection = WritingDirection::Natural,
    }
}

/// Nature d'une marque.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MarkKind {
    /// Attributs de caractère.
    Char(CharStylePatch),
    /// Attributs de paragraphe.
    Paragraph(ParagraphStylePatch),
    /// Efface les styles de caractère plus anciens.
    ClearChar,
    /// Efface les styles de paragraphe plus anciens.
    ClearParagraph,
}

impl MarkKind {
    fn is_paragraph(&self) -> bool {
        matches!(self, MarkKind::Paragraph(_) | MarkKind::ClearParagraph)
    }
}

/// Marque de style.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    /// Début.
    pub start: Boundary,
    /// Fin.
    pub end: Boundary,
    /// Attributs.
    pub kind: MarkKind,
    /// Suppression (annulation).
    pub deleted: Reg<bool>,
}

/// Suite de caractères visibles de même style.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    /// Texte.
    pub text: String,
    /// Style.
    pub style: CharStyle,
    /// Rang (en caractères) du premier caractère dans le champ.
    pub start: usize,
}

/// Paragraphe résolu.
#[derive(Clone, Debug, PartialEq)]
pub struct Paragraph {
    /// Suites de caractères (sans le saut de ligne qui termine le paragraphe).
    pub runs: Vec<TextRun>,
    /// Style du paragraphe.
    pub style: ParagraphStyle,
    /// Saut de ligne qui précède le paragraphe (`None` pour le premier) : sa clé.
    pub leading: Option<CharId>,
}

impl Paragraph {
    /// Texte brut du paragraphe.
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }
}

/// Champ de texte riche.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichText {
    /// Caractères.
    pub chars: Rga<char>,
    /// Marques par op créatrice.
    pub marks: BTreeMap<OpId, Mark>,
}

impl Default for RichText {
    fn default() -> Self {
        RichText { chars: Rga::new(), marks: BTreeMap::new() }
    }
}

impl RichText {
    /// Champ vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Nombre de caractères visibles.
    pub fn len(&self) -> usize {
        self.chars.len()
    }

    /// Vrai si le champ est vide.
    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    /// Texte brut.
    pub fn plain_text(&self) -> String {
        self.chars.iter().map(|(_, c)| *c).collect()
    }

    /// Positions (dans le parcours complet) des emplacements courants de chaque élément, et
    /// liste des emplacements.
    fn positions(&self) -> (Vec<crate::rga::SlotInfo>, FxHashMap<CharId, usize>) {
        let slots: Vec<_> = self.chars.slots().collect();
        let mut pos = FxHashMap::default();
        pos.reserve(slots.len());
        for (i, s) in slots.iter().enumerate() {
            if s.slot == self.chars.slot_of(s.elem) {
                pos.insert(s.elem, i);
            }
        }
        (slots, pos)
    }

    fn gap(b: Boundary, n: usize, pos: &FxHashMap<CharId, usize>, is_end: bool) -> Option<usize> {
        Some(match b {
            Boundary::Start => usize::from(is_end),
            Boundary::End => n + 1,
            Boundary::Before(c) => *pos.get(&c)? + 1,
            Boundary::After(c) => *pos.get(&c)? + 2,
        })
    }

    /// Paragraphes résolus (styles de caractère et de paragraphe appliqués).
    pub fn paragraphs(&self) -> Vec<Paragraph> {
        let (slots, pos) = self.positions();
        let n = slots.len();
        // Événements : (position, ajout?, id de marque).
        let mut starts: BTreeMap<usize, Vec<OpId>> = BTreeMap::new();
        let mut ends: BTreeMap<usize, Vec<OpId>> = BTreeMap::new();
        for (id, m) in &self.marks {
            if m.deleted.value {
                continue;
            }
            let (Some(s), Some(e)) = (Self::gap(m.start, n, &pos, false), Self::gap(m.end, n, &pos, true)) else {
                continue;
            };
            if s >= e {
                continue;
            }
            starts.entry(s).or_default().push(*id);
            ends.entry(e).or_default().push(*id);
        }

        let mut active_char: BTreeSet<OpId> = BTreeSet::new();
        let mut active_para: BTreeSet<OpId> = BTreeSet::new();
        let mut char_style = CharStyle::default();
        let mut char_dirty = false;

        let mut paragraphs = Vec::new();
        let mut runs: Vec<TextRun> = Vec::new();
        let mut para_style = ParagraphStyle::default();
        let mut leading: Option<CharId> = None;
        let mut visible_index = 0usize;

        // Position 0 : début virtuel (clé du premier paragraphe) ; position i + 1 : slots[i].
        for idx in 0..=n {
            if let Some(ids) = ends.get(&idx) {
                for id in ids {
                    if self.marks[id].kind.is_paragraph() {
                        active_para.remove(id);
                    } else {
                        active_char.remove(id);
                        char_dirty = true;
                    }
                }
            }
            if let Some(ids) = starts.get(&idx) {
                for id in ids {
                    if self.marks[id].kind.is_paragraph() {
                        active_para.insert(*id);
                    } else {
                        active_char.insert(*id);
                        char_dirty = true;
                    }
                }
            }
            let Some(info) = idx.checked_sub(1).map(|i| slots[i]) else {
                para_style = self.resolve_para(&active_para);
                continue;
            };
            if !info.visible {
                continue;
            }
            let ch = *self.chars.get(info.elem).expect("élément visible présent");
            if ch == '\n' {
                paragraphs.push(Paragraph {
                    runs: core::mem::take(&mut runs),
                    style: core::mem::replace(&mut para_style, self.resolve_para(&active_para)),
                    leading: leading.replace(info.elem),
                });
                visible_index += 1;
                continue;
            }
            if char_dirty {
                char_style = self.resolve_char(&active_char);
                char_dirty = false;
            }
            match runs.last_mut() {
                Some(r) if r.style == char_style => r.text.push(ch),
                _ => runs.push(TextRun { text: ch.to_string(), style: char_style.clone(), start: visible_index }),
            }
            visible_index += 1;
        }
        paragraphs.push(Paragraph { runs, style: para_style, leading });
        paragraphs
    }

    /// Suites de caractères stylés de tout le champ (sauts de ligne exclus).
    pub fn runs(&self) -> Vec<TextRun> {
        self.paragraphs().into_iter().flat_map(|p| p.runs).collect()
    }

    fn resolve_char(&self, active: &BTreeSet<OpId>) -> CharStyle {
        let mut acc = CharStylePatch::default();
        for id in active.iter().rev() {
            match &self.marks[id].kind {
                MarkKind::Char(p) => acc.fill_missing(p),
                MarkKind::ClearChar => break,
                _ => {}
            }
            if acc.is_full() {
                break;
            }
        }
        let mut style = CharStyle::default();
        style.apply_patch(&acc);
        style
    }

    fn resolve_para(&self, active: &BTreeSet<OpId>) -> ParagraphStyle {
        let mut acc = ParagraphStylePatch::default();
        for id in active.iter().rev() {
            match &self.marks[id].kind {
                MarkKind::Paragraph(p) => acc.fill_missing(p),
                MarkKind::ClearParagraph => break,
                _ => {}
            }
            if acc.is_full() {
                break;
            }
        }
        let mut style = ParagraphStyle::default();
        style.apply_patch(&acc);
        style
    }

    /// Identifiants des caractères visibles du rang `start` (inclus) à `end` (exclu).
    pub fn char_range(&self, start: usize, end: usize) -> Vec<CharId> {
        self.chars.ids().skip(start).take(end.saturating_sub(start)).collect()
    }

    /// Clé du paragraphe contenant le caractère visible de rang `index` : le saut de ligne qui
    /// le précède (`None` pour le premier paragraphe).
    pub fn paragraph_key_at(&self, index: usize) -> Option<CharId> {
        self.chars.iter().take(index).filter(|(_, c)| **c == '\n').map(|(id, _)| id).last()
    }

    /// Plage de paragraphes `[début, fin)` (clés, au sens de `ModifyParagraphStyle`) qui couvre
    /// les paragraphes intersectant les rangs visibles `[start, end)`. `None` = début / fin du
    /// texte.
    pub fn paragraph_range(&self, start: usize, end: usize) -> (Option<CharId>, Option<CharId>) {
        let first = self.paragraph_key_at(start);
        let last = end.max(start + 1) - 1;
        let next = self.chars.iter().skip(last).find(|(_, c)| **c == '\n').map(|(id, _)| id);
        (first, next)
    }

    /// Bornes de marque correspondant à une plage de paragraphes.
    pub fn paragraph_boundaries(start: Option<CharId>, end: Option<CharId>) -> (Boundary, Boundary) {
        (start.map_or(Boundary::Start, Boundary::Before), end.map_or(Boundary::End, Boundary::Before))
    }

    /// Bornes de marque visant un seul paragraphe (case à cocher).
    pub fn single_paragraph_boundaries(key: Option<CharId>) -> (Boundary, Boundary) {
        match key {
            Some(nl) => (Boundary::Before(nl), Boundary::After(nl)),
            None => (Boundary::Start, Boundary::Start),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::SiteId;

    fn op(s: u16, c: u32) -> OpId {
        OpId::new(SiteId(s), c)
    }

    fn mark(id: OpId, start: Boundary, end: Boundary, kind: MarkKind) -> (OpId, Mark) {
        (id, Mark { start, end, kind, deleted: Reg::new(false, id) })
    }

    fn sample() -> RichText {
        let mut t = RichText::new();
        // « hello\nworld »
        t.chars.insert(None, op(1, 2).item(0), "hello\nworld".chars()).unwrap();
        t
    }

    #[test]
    fn paragraphs_and_plain_text() {
        let t = sample();
        assert_eq!(t.plain_text(), "hello\nworld");
        assert_eq!(t.len(), 11);
        let p = t.paragraphs();
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].text(), "hello");
        assert_eq!(p[0].leading, None);
        assert_eq!(p[1].text(), "world");
        assert_eq!(p[1].leading, Some(op(1, 2).item(5)));
        assert_eq!(RichText::new().paragraphs().len(), 1);
        // Les emojis hors plan de base comptent pour un seul élément.
        let mut e = RichText::new();
        e.chars.insert(None, op(1, 3).item(0), "a😀b".chars()).unwrap();
        assert_eq!(e.len(), 3);
    }

    #[test]
    fn marks_lww_per_attribute_and_clear() {
        let mut t = sample();
        let c = |i: u32| op(1, 2).item(i);
        let bold = CharStylePatch { bold: Some(true), ..Default::default() };
        let ital = CharStylePatch { italic: Some(true), bold: Some(false), ..Default::default() };
        t.marks.extend([
            mark(op(2, 10), Boundary::Before(c(0)), Boundary::After(c(4)), MarkKind::Char(bold)),
            mark(op(3, 11), Boundary::Before(c(2)), Boundary::After(c(6)), MarkKind::Char(ital)),
        ]);
        let runs = t.runs();
        let texts: Vec<_> = runs.iter().map(|r| (r.text.as_str(), r.style.bold, r.style.italic)).collect();
        assert_eq!(texts, vec![("he", true, false), ("llo", false, true), ("w", false, true), ("orld", false, false)]);
        t.marks.extend([mark(op(4, 12), Boundary::Start, Boundary::End, MarkKind::ClearChar)]);
        assert!(t.runs().iter().all(|r| r.style == CharStyle::default()));
        t.marks.get_mut(&op(4, 12)).unwrap().deleted.set(true, op(4, 13));
        assert!(t.runs()[0].style.bold);
    }

    #[test]
    fn expanding_mark_covers_typed_char() {
        let mut t = sample();
        let c = |i: u32| op(1, 2).item(i);
        let bold = CharStylePatch { bold: Some(true), ..Default::default() };
        // Gras sur « hello », fin = Before('\n') : extensible.
        t.marks.extend([mark(op(2, 10), Boundary::Before(c(0)), Boundary::Before(c(5)), MarkKind::Char(bold))]);
        t.chars.insert(Some(c(4)), op(2, 11).item(0), ['!']).unwrap();
        let p = t.paragraphs();
        assert_eq!(p[0].runs.len(), 1);
        assert_eq!(p[0].runs[0].text, "hello!");
        assert!(p[0].runs[0].style.bold);
    }

    #[test]
    fn paragraph_style_keyed_by_leading_newline() {
        let mut t = sample();
        let nl = op(1, 2).item(5);
        assert_eq!(t.paragraph_key_at(3), None);
        assert_eq!(t.paragraph_key_at(5), None); // le saut de ligne termine le 1er paragraphe
        assert_eq!(t.paragraph_key_at(6), Some(nl));
        assert_eq!(t.paragraph_range(7, 8), (Some(nl), None));
        assert_eq!(t.paragraph_range(0, 2), (None, Some(nl)));
        let (s, e) = RichText::paragraph_boundaries(Some(nl), None);
        let list = ParagraphStylePatch { list: Some(ListKind::CheckBox), ..Default::default() };
        t.marks.extend([mark(op(2, 10), s, e, MarkKind::Paragraph(list))]);
        let p = t.paragraphs();
        assert_eq!(p[0].style.list, ListKind::None);
        assert_eq!(p[1].style.list, ListKind::CheckBox);
        // Case du premier paragraphe seul.
        let (s, e) = RichText::single_paragraph_boundaries(None);
        let checked = ParagraphStylePatch { checked: Some(true), ..Default::default() };
        t.marks.extend([mark(op(2, 11), s, e, MarkKind::Paragraph(checked))]);
        let p = t.paragraphs();
        assert!(p[0].style.checked && !p[1].style.checked);
        // Coupure du 2e paragraphe : la nouvelle moitié hérite du style de liste.
        t.chars.insert(Some(op(1, 2).item(7)), op(2, 12).item(0), ['\n']).unwrap();
        let p = t.paragraphs();
        assert_eq!(p.len(), 3);
        assert_eq!(p[1].text(), "wo");
        assert_eq!(p[1].style.list, ListKind::CheckBox);
        assert_eq!(p[2].style.list, ListKind::CheckBox);
        // Un saut de ligne inséré au tout début ne propage pas la case du 1er paragraphe.
        t.chars.insert(None, op(2, 13).item(0), ['\n']).unwrap();
        let p = t.paragraphs();
        assert!(p[0].style.checked);
        assert!(!p[1].style.checked);
    }
}
