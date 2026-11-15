//! Instantané d'un champ de texte riche de `nb-model`, en positions visibles.
//!
//! `nb-model` résout le texte en paragraphes stylés ([`RichText::paragraphs`]) ; l'instantané y
//! ajoute les rangs (en scalaires Unicode, l'unité des ops) et les correspondances avec les
//! octets UTF-8 utilisés par parley.
//!
//! Rangs : le caractère visible *i* du champ a le rang *i* ; un paragraphe de rang de début *s*
//! et de longueur *n* est suivi de son saut de ligne au rang *s + n* (sauf le dernier).

use std::ops::Range;

use nb_model::ids::CharId;
use nb_model::text::{CharStyle, ListKind, ParagraphStyle, RichText};

/// Suite stylée d'un paragraphe (rangs relatifs au paragraphe).
#[derive(Clone, Debug, PartialEq)]
pub struct StyledRun {
    /// Plage de caractères relative au paragraphe.
    pub range: Range<usize>,
    /// Style.
    pub style: CharStyle,
}

/// Paragraphe d'un instantané.
#[derive(Clone, Debug, PartialEq)]
pub struct ParaSnapshot {
    /// Rang du premier caractère dans le champ.
    pub start: usize,
    /// Texte (sans le saut de ligne final).
    pub text: String,
    /// Nombre de caractères (scalaires).
    pub char_len: usize,
    /// Suites stylées couvrant tout le texte.
    pub runs: Vec<StyledRun>,
    /// Style de paragraphe.
    pub style: ParagraphStyle,
    /// Clé du paragraphe (saut de ligne qui le précède).
    pub key: Option<CharId>,
}

impl ParaSnapshot {
    /// Rang de fin (exclu, avant le saut de ligne).
    pub fn end(&self) -> usize {
        self.start + self.char_len
    }

    /// Octet UTF-8 d'un rang relatif.
    pub fn byte_of(&self, char_index: usize) -> usize {
        self.text.char_indices().nth(char_index).map_or(self.text.len(), |(b, _)| b)
    }

    /// Rang relatif d'un octet UTF-8 (arrondi au caractère précédent).
    pub fn char_of(&self, byte: usize) -> usize {
        let byte = byte.min(self.text.len());
        self.text.char_indices().take_while(|(b, _)| *b < byte).count()
    }

    /// Style du caractère de rang relatif `i` (style de fin de paragraphe si `i` = longueur).
    pub fn style_at(&self, i: usize) -> Option<&CharStyle> {
        self.runs.iter().find(|r| r.range.contains(&i)).map(|r| &r.style)
    }

    /// Vrai pour un paragraphe de liste (puce, numéro, case).
    pub fn is_list(&self) -> bool {
        matches!(self.style.list, ListKind::Bullet | ListKind::Number | ListKind::CheckBox)
    }
}

/// Instantané d'un champ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldSnapshot {
    /// Paragraphes (au moins un).
    pub paragraphs: Vec<ParaSnapshot>,
    /// Nombre total de caractères visibles (sauts de ligne compris).
    pub len: usize,
}

impl FieldSnapshot {
    /// Instantané d'un champ `nb-model`.
    pub fn from_rich_text(text: &RichText) -> Self {
        let mut paragraphs = Vec::new();
        let mut start = 0usize;
        for p in text.paragraphs() {
            let mut s = String::new();
            let mut runs = Vec::with_capacity(p.runs.len());
            let mut n = 0usize;
            for r in &p.runs {
                let len = r.text.chars().count();
                s.push_str(&r.text);
                runs.push(StyledRun { range: n..n + len, style: r.style.clone() });
                n += len;
            }
            paragraphs.push(ParaSnapshot { start, text: s, char_len: n, runs, style: p.style.clone(), key: p.leading });
            start += n + 1;
        }
        if paragraphs.is_empty() {
            paragraphs.push(ParaSnapshot {
                start: 0,
                text: String::new(),
                char_len: 0,
                runs: Vec::new(),
                style: ParagraphStyle::default(),
                key: None,
            });
            start = 1;
        }
        FieldSnapshot { paragraphs, len: start - 1 }
    }

    /// Instantané d'un texte brut (tests, aperçus).
    pub fn from_plain(text: &str) -> Self {
        let mut paragraphs = Vec::new();
        let mut start = 0;
        for line in text.split('\n') {
            let n = line.chars().count();
            let runs = if n > 0 { vec![StyledRun { range: 0..n, style: CharStyle::default() }] } else { Vec::new() };
            paragraphs.push(ParaSnapshot {
                start,
                text: line.to_owned(),
                char_len: n,
                runs,
                style: ParagraphStyle::default(),
                key: None,
            });
            start += n + 1;
        }
        FieldSnapshot { paragraphs, len: start - 1 }
    }

    /// Indice du paragraphe qui contient le rang `pos` (un rang de saut de ligne appartient au
    /// paragraphe qu'il termine).
    pub fn para_index_at(&self, pos: usize) -> usize {
        let i = self.paragraphs.partition_point(|p| p.start <= pos);
        i.saturating_sub(1)
    }

    /// Paragraphe qui contient `pos`.
    pub fn para_at(&self, pos: usize) -> &ParaSnapshot {
        &self.paragraphs[self.para_index_at(pos)]
    }

    /// Indices des paragraphes intersectant `[start, end)` (au moins celui de `start`).
    pub fn para_range(&self, range: Range<usize>) -> Range<usize> {
        let a = self.para_index_at(range.start);
        let b = self.para_index_at(range.end.max(range.start + 1) - 1).max(a);
        a..b + 1
    }

    /// Texte brut d'une plage.
    pub fn text_in(&self, range: Range<usize>) -> String {
        let mut out = String::new();
        for i in self.para_range(range.clone()) {
            let p = &self.paragraphs[i];
            let a = range.start.max(p.start) - p.start;
            let b = range.end.min(p.end()).max(p.start) - p.start;
            if a < b {
                out.extend(p.text.chars().skip(a).take(b - a));
            }
            if range.end > p.end() && i + 1 < self.paragraphs.len() && range.start <= p.end() {
                out.push('\n');
            }
        }
        out
    }

    /// Texte brut complet.
    pub fn plain_text(&self) -> String {
        self.paragraphs.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join("\n")
    }

    /// Caractère au rang `pos`.
    pub fn char_at(&self, pos: usize) -> Option<char> {
        if pos >= self.len {
            return None;
        }
        let p = self.para_at(pos);
        if pos == p.end() {
            Some('\n')
        } else {
            p.text.chars().nth(pos - p.start)
        }
    }

    /// Style du caractère qui précède `pos` dans son paragraphe (style de saisie), sinon celui
    /// du premier caractère.
    pub fn typing_style_at(&self, pos: usize) -> CharStyle {
        let p = self.para_at(pos);
        let rel = pos - p.start;
        rel.checked_sub(1)
            .and_then(|i| p.style_at(i))
            .or_else(|| p.style_at(rel))
            .cloned()
            .unwrap_or_default()
    }
}

impl ParaSnapshot {
    /// Fusionne les suites voisines de même style (forme produite par `nb-model`).
    fn normalize_runs(&mut self) {
        let mut out: Vec<StyledRun> = Vec::with_capacity(self.runs.len());
        for r in self.runs.drain(..) {
            if r.range.is_empty() {
                continue;
            }
            match out.last_mut() {
                Some(l) if l.style == r.style && l.range.end == r.range.start => l.range.end = r.range.end,
                _ => out.push(r),
            }
        }
        self.runs = out;
    }
}

impl FieldSnapshot {
    /// Applique localement l'insertion de `text` (sans saut de ligne) en `pos`, avec le style
    /// résolu `style` : évite de relire tout le champ après une frappe.
    pub fn apply_insert(&mut self, pos: usize, text: &str, style: &CharStyle) {
        debug_assert!(!text.contains('\n'));
        let n = text.chars().count();
        if n == 0 {
            return;
        }
        let pi = self.para_index_at(pos);
        let p = &mut self.paragraphs[pi];
        let rel = pos - p.start;
        let b = p.byte_of(rel);
        p.text.insert_str(b, text);
        let mut runs = Vec::with_capacity(p.runs.len() + 2);
        let mut placed = false;
        for r in p.runs.drain(..) {
            if r.range.end <= rel {
                runs.push(r);
            } else if r.range.start >= rel {
                if !placed {
                    runs.push(StyledRun { range: rel..rel + n, style: style.clone() });
                    placed = true;
                }
                runs.push(StyledRun { range: r.range.start + n..r.range.end + n, style: r.style });
            } else {
                runs.push(StyledRun { range: r.range.start..rel, style: r.style.clone() });
                runs.push(StyledRun { range: rel..rel + n, style: style.clone() });
                placed = true;
                runs.push(StyledRun { range: rel + n..r.range.end + n, style: r.style });
            }
        }
        if !placed {
            runs.push(StyledRun { range: rel..rel + n, style: style.clone() });
        }
        p.runs = runs;
        p.char_len += n;
        p.normalize_runs();
        for q in &mut self.paragraphs[pi + 1..] {
            q.start += n;
        }
        self.len += n;
    }

    /// Applique localement la suppression de `range` (sauts de ligne compris : les paragraphes
    /// fusionnent et gardent le style du premier). Les styles des caractères restants ne
    /// changent pas : une pierre tombale garde sa place dans le RGA.
    pub fn apply_delete(&mut self, range: Range<usize>) {
        if range.is_empty() || range.end > self.len {
            return;
        }
        let (a, b) = (range.start, range.end);
        let pa = self.para_index_at(a);
        let pb = self.para_index_at(b);
        let left = &self.paragraphs[pa];
        let right = &self.paragraphs[pb];
        let (la, rb) = (a - left.start, b - right.start);
        let mut merged = ParaSnapshot {
            start: left.start,
            text: String::new(),
            char_len: 0,
            runs: Vec::new(),
            style: left.style.clone(),
            key: left.key,
        };
        merged.text.push_str(&left.text[..left.byte_of(la)]);
        for r in &left.runs {
            let e = r.range.end.min(la);
            if r.range.start < e {
                merged.runs.push(StyledRun { range: r.range.start..e, style: r.style.clone() });
            }
        }
        merged.text.push_str(&right.text[right.byte_of(rb)..]);
        for r in &right.runs {
            let s = r.range.start.max(rb);
            if s < r.range.end {
                merged.runs.push(StyledRun { range: s - rb + la..r.range.end - rb + la, style: r.style.clone() });
            }
        }
        merged.char_len = la + (right.char_len - rb);
        merged.normalize_runs();
        self.paragraphs.splice(pa..=pb, [merged]);
        let d = b - a;
        for q in &mut self.paragraphs[pa + 1..] {
            q.start -= d;
        }
        self.len -= d;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_snapshot_ranks() {
        let s = FieldSnapshot::from_plain("ab\n\ncdé");
        assert_eq!(s.len, 7);
        assert_eq!(s.paragraphs.len(), 3);
        assert_eq!(s.para_index_at(2), 0);
        assert_eq!(s.para_index_at(3), 1);
        assert_eq!(s.para_index_at(4), 2);
        assert_eq!(s.text_in(1..6), "b\n\ncd");
        assert_eq!(s.char_at(2), Some('\n'));
        assert_eq!(s.paragraphs[2].byte_of(3), 4);
        assert_eq!(s.paragraphs[2].char_of(4), 3);
    }

    #[test]
    fn local_patches() {
        let mut s = FieldSnapshot::from_plain("abc\ndef\nghi");
        let bold = CharStyle { bold: true, ..Default::default() };
        s.apply_insert(5, "XY", &bold);
        assert_eq!(s.plain_text(), "abc\ndXYef\nghi");
        assert_eq!(s.paragraphs[1].runs.len(), 3);
        assert_eq!(s.paragraphs[2].start, 10);
        s.apply_delete(2..6);
        assert_eq!(s.plain_text(), "abYef\nghi");
        assert_eq!(s.paragraphs.len(), 2);
        assert_eq!(s.paragraphs[0].runs.len(), 3);
        assert_eq!(s.paragraphs[1].start, 6);
        s.apply_delete(3..9);
        assert_eq!(s.plain_text(), "abY");
        assert_eq!(s.len, 3);
        assert_eq!(s, {
            let mut t = FieldSnapshot::from_plain("abY");
            t.paragraphs[0].runs = vec![
                StyledRun { range: 0..2, style: CharStyle::default() },
                StyledRun { range: 2..3, style: bold.clone() },
            ];
            t
        });
    }
}
