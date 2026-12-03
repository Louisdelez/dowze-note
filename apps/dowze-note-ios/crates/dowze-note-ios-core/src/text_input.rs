//! Modèle de `UITextInput` (saisie au clavier matériel et virtuel, IME, dictée, Scribble).
//!
//! UIKit parle en **positions UTF-16** (`NSString`) et place le texte en composition (« texte
//! marqué » : kana, pinyin, accents morts, Scribble en cours) **dans** le document. `nb-text`
//! parle en **rangs de scalaires Unicode** et garde la composition hors du modèle
//! (`TextEditor::set_preedit`). [`TextInputSession`] fait la traduction :
//!
//! * document vu par UIKit = texte validé avec le texte marqué inséré à sa place ;
//! * toutes les méthodes prennent et rendent des positions UTF-16 du document ;
//! * le moteur ([`TextBackend`]) ne reçoit que des rangs de scalaires du texte validé.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

/// Rang de scalaire → position UTF-16.
pub fn utf16_of_rank(s: &str, rank: usize) -> usize {
    s.chars().take(rank).map(char::len_utf16).sum()
}

/// Position UTF-16 → rang de scalaire (arrondi vers le bas au milieu d'une paire de
/// substitution).
pub fn rank_of_utf16(s: &str, off: usize) -> usize {
    let mut u = 0;
    for (i, c) in s.chars().enumerate() {
        let n = u + c.len_utf16();
        if n > off {
            return i;
        }
        u = n;
    }
    s.chars().count()
}

/// Longueur UTF-16.
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Sous-chaîne par rangs de scalaires.
pub fn slice_ranks(s: &str, r: Range<usize>) -> String {
    s.chars().skip(r.start).take(r.end.saturating_sub(r.start)).collect()
}

/// Moteur de texte (le `TextEditor` de `nb-text` dans la coquille, une chaîne dans les tests).
pub trait TextBackend {
    /// Texte validé.
    fn text(&self) -> String;
    /// Sélection (rangs de scalaires, ordonnée).
    fn selection(&self) -> Range<usize>;
    fn set_selection(&mut self, r: Range<usize>);
    /// Remplace une plage ; le curseur se place après le texte inséré.
    fn replace(&mut self, r: Range<usize>, text: &str);
    /// Composition en cours à la position du curseur (`cursor` : sélection dans `text`).
    fn set_preedit(&mut self, text: &str, cursor: Option<Range<usize>>);
    /// Valide la composition avec `text` (peut différer du texte marqué).
    fn commit_preedit(&mut self, text: &str);
    fn cancel_preedit(&mut self);
}

#[derive(Clone, Debug, PartialEq)]
struct Marked {
    /// Rang (texte validé) où la composition est insérée.
    at: usize,
    text: String,
    /// Sélection dans le texte marqué (rangs).
    sel: Range<usize>,
}

/// Direction (`UITextLayoutDirection` / `UITextStorageDirection`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// Session `UITextInput` sur un moteur.
#[derive(Debug)]
pub struct TextInputSession<B: TextBackend> {
    pub backend: B,
    marked: Option<Marked>,
}

impl<B: TextBackend> TextInputSession<B> {
    pub fn new(backend: B) -> Self {
        TextInputSession { backend, marked: None }
    }

    /// Document tel que UIKit le voit.
    pub fn document(&self) -> String {
        let t = self.backend.text();
        match &self.marked {
            None => t,
            Some(m) => {
                let mut s = slice_ranks(&t, 0..m.at);
                s.push_str(&m.text);
                s.push_str(&slice_ranks(&t, m.at..usize::MAX));
                s
            }
        }
    }

    /// Longueur UTF-16 du document (`endOfDocument`).
    pub fn len(&self) -> usize {
        utf16_len(&self.document())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `hasText`.
    pub fn has_text(&self) -> bool {
        !self.is_empty()
    }

    fn doc_range_of_ranks(&self, r: Range<usize>) -> Range<usize> {
        let d = self.document();
        utf16_of_rank(&d, r.start)..utf16_of_rank(&d, r.end)
    }

    /// `markedTextRange` (UTF-16 du document).
    pub fn marked_range(&self) -> Option<Range<usize>> {
        let m = self.marked.as_ref()?;
        let n = m.text.chars().count();
        Some(self.doc_range_of_ranks(m.at..m.at + n))
    }

    /// `selectedTextRange` (UTF-16 du document).
    pub fn selected_range(&self) -> Range<usize> {
        match &self.marked {
            Some(m) => self.doc_range_of_ranks(m.at + m.sel.start..m.at + m.sel.end),
            None => self.doc_range_of_ranks(self.backend.selection()),
        }
    }

    /// `textInRange:`.
    pub fn text_in_range(&self, r: Range<usize>) -> String {
        let d = self.document();
        let a = rank_of_utf16(&d, r.start);
        let b = rank_of_utf16(&d, r.end.max(r.start));
        slice_ranks(&d, a..b)
    }

    /// Position UTF-16 du document → rang du texte validé (une position dans la composition
    /// tombe sur son début).
    fn committed_rank(&self, pos: usize) -> usize {
        let d = self.document();
        let r = rank_of_utf16(&d, pos);
        match &self.marked {
            None => r,
            Some(m) => {
                let n = m.text.chars().count();
                if r <= m.at {
                    r
                } else if r < m.at + n {
                    m.at
                } else {
                    r - n
                }
            }
        }
    }

    /// `setSelectedTextRange:`.
    pub fn set_selected_range(&mut self, r: Range<usize>) {
        if let (Some(mr), Some(m)) = (self.marked_range(), self.marked.clone()) {
            if r.start >= mr.start && r.end <= mr.end {
                let a = rank_of_utf16(&m.text, r.start - mr.start);
                let b = rank_of_utf16(&m.text, r.end - mr.start);
                self.marked.as_mut().unwrap().sel = a..b;
                self.backend.set_preedit(&m.text, Some(a..b));
                return;
            }
            // Sélection hors composition : on la valide d'abord (comportement d'UITextView).
            let (a, b) = (self.committed_rank(r.start), self.committed_rank(r.end));
            self.unmark_text();
            self.backend.set_selection(a..b);
            return;
        }
        let (a, b) = (self.committed_rank(r.start), self.committed_rank(r.end));
        self.backend.set_selection(a.min(b)..a.max(b));
    }

    /// `setMarkedText:selectedRange:` (`sel` en UTF-16 dans `text`).
    pub fn set_marked_text(&mut self, text: &str, sel: Range<usize>) {
        if text.is_empty() {
            if self.marked.take().is_some() {
                self.backend.cancel_preedit();
            }
            return;
        }
        let at = match &self.marked {
            Some(m) => m.at,
            None => {
                let s = self.backend.selection();
                if !s.is_empty() {
                    self.backend.replace(s.clone(), "");
                }
                s.start
            }
        };
        let a = rank_of_utf16(text, sel.start);
        let b = rank_of_utf16(text, sel.end.max(sel.start));
        self.marked = Some(Marked { at, text: text.to_owned(), sel: a..b });
        self.backend.set_preedit(text, Some(a..b));
    }

    /// `unmarkText` : la composition devient du texte validé.
    pub fn unmark_text(&mut self) {
        if let Some(m) = self.marked.take() {
            self.backend.commit_preedit(&m.text);
        }
    }

    /// `insertText:` (clavier, dictée, Scribble validé).
    pub fn insert_text(&mut self, s: &str) {
        if self.marked.take().is_some() {
            self.backend.commit_preedit(s);
        } else {
            let r = self.backend.selection();
            self.backend.replace(r, s);
        }
    }

    /// `deleteBackward`.
    pub fn delete_backward(&mut self) {
        if let Some(m) = self.marked.clone() {
            let mut g: Vec<&str> = m.text.graphemes(true).collect();
            g.pop();
            let t: String = g.concat();
            let n = utf16_len(&t);
            self.set_marked_text(&t, n..n);
            return;
        }
        let r = self.backend.selection();
        if !r.is_empty() {
            self.backend.replace(r, "");
            return;
        }
        if r.start == 0 {
            return;
        }
        // Graphème précédent (émoji composé, lettre décomposée).
        let t = self.backend.text();
        let before = slice_ranks(&t, 0..r.start);
        let last = before.graphemes(true).next_back().map(|g| g.chars().count()).unwrap_or(1);
        self.backend.replace(r.start - last..r.start, "");
    }

    /// `replaceRange:withText:` (correcteur, Scribble, menu « Remplacer »).
    pub fn replace_range(&mut self, r: Range<usize>, text: &str) {
        let (a, b) = (self.committed_rank(r.start), self.committed_rank(r.end));
        self.unmark_text();
        self.backend.replace(a.min(b)..a.max(b), text);
    }

    /// `positionFromPosition:offset:` (UTF-16, bornée au document ; `None` hors bornes comme
    /// UIKit l'attend).
    pub fn position_from(&self, pos: usize, offset: isize) -> Option<usize> {
        let p = pos as isize + offset;
        (0..=self.len() as isize).contains(&p).then_some(p as usize)
    }

    /// `positionFromPosition:inDirection:offset:` pour gauche/droite, par graphèmes (les
    /// déplacements verticaux demandent la mise en page : la coquille les traite).
    pub fn position_in_direction(&self, pos: usize, dir: Direction, offset: usize) -> Option<usize> {
        let d = self.document();
        let mut bounds: Vec<usize> = d.grapheme_indices(true).map(|(i, _)| utf16_len(&d[..i])).collect();
        bounds.push(utf16_len(&d));
        let idx = bounds.iter().position(|b| *b >= pos).unwrap_or(bounds.len() - 1);
        match dir {
            Direction::Right => bounds.get(idx + offset).copied().or(Some(*bounds.last().unwrap())),
            Direction::Left => Some(bounds[idx.saturating_sub(offset)]),
            Direction::Up | Direction::Down => None,
        }
    }

    /// Bornes du mot à une position (`tokenizer` simplifié, double-tap).
    pub fn word_range_at(&self, pos: usize) -> Range<usize> {
        let d = self.document();
        for (i, w) in d.split_word_bound_indices() {
            let a = utf16_len(&d[..i]);
            let b = a + utf16_len(w);
            if pos >= a && pos < b && w.chars().any(char::is_alphanumeric) {
                return a..b;
            }
        }
        pos..pos
    }
}

/// Moteur simple (tests, champs de la coquille sans `nb-text`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlainBackend {
    pub text: String,
    pub sel: Range<usize>,
    pub preedit: Option<String>,
}

impl TextBackend for PlainBackend {
    fn text(&self) -> String {
        self.text.clone()
    }
    fn selection(&self) -> Range<usize> {
        self.sel.clone()
    }
    fn set_selection(&mut self, r: Range<usize>) {
        let n = self.text.chars().count();
        self.sel = r.start.min(n)..r.end.min(n);
    }
    fn replace(&mut self, r: Range<usize>, text: &str) {
        let mut s = slice_ranks(&self.text, 0..r.start);
        s.push_str(text);
        s.push_str(&slice_ranks(&self.text, r.end..usize::MAX));
        self.text = s;
        let c = r.start + text.chars().count();
        self.sel = c..c;
    }
    fn set_preedit(&mut self, text: &str, _cursor: Option<Range<usize>>) {
        self.preedit = Some(text.to_owned());
    }
    fn commit_preedit(&mut self, text: &str) {
        self.preedit = None;
        let r = self.sel.clone();
        self.replace(r, text);
    }
    fn cancel_preedit(&mut self) {
        self.preedit = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(t: &str, caret: usize) -> TextInputSession<PlainBackend> {
        TextInputSession::new(PlainBackend { text: t.into(), sel: caret..caret, preedit: None })
    }

    #[test]
    fn utf16_conversions() {
        let s = "a😀é";
        assert_eq!(utf16_len(s), 4);
        assert_eq!(utf16_of_rank(s, 2), 3);
        assert_eq!(rank_of_utf16(s, 3), 2);
        assert_eq!(rank_of_utf16(s, 2), 1); // milieu de la paire de substitution
        assert_eq!(rank_of_utf16(s, 99), 3);
    }

    #[test]
    fn typing_and_deleting() {
        let mut s = session("", 0);
        s.insert_text("Bonjour 😀");
        assert_eq!(s.document(), "Bonjour 😀");
        assert_eq!(s.selected_range(), 10..10);
        s.delete_backward();
        assert_eq!(s.document(), "Bonjour ");
        s.set_selected_range(0..3);
        s.insert_text("X");
        assert_eq!(s.document(), "Xjour ");
        // Drapeau (deux scalaires) supprimé d'un coup.
        let mut f = session("ok🇫🇷", 4);
        f.delete_backward();
        assert_eq!(f.document(), "ok");
    }

    #[test]
    fn marked_text_like_japanese_ime() {
        let mut s = session("ab", 1);
        s.set_marked_text("に", 1..1);
        assert_eq!(s.document(), "aにb");
        assert_eq!(s.marked_range(), Some(1..2));
        assert_eq!(s.selected_range(), 2..2);
        s.set_marked_text("にほ", 2..2);
        assert_eq!(s.document(), "aにほb");
        assert_eq!(s.backend.preedit.as_deref(), Some("にほ"));
        // Le texte validé n'a pas changé pendant la composition.
        assert_eq!(s.backend.text, "ab");
        s.delete_backward();
        assert_eq!(s.document(), "aにb");
        s.insert_text("日");
        assert_eq!(s.document(), "a日b");
        assert_eq!(s.marked_range(), None);
        assert_eq!(s.backend.text, "a日b");
        assert_eq!(s.selected_range(), 2..2);
        // Composition abandonnée (texte vide).
        s.set_marked_text("x", 1..1);
        s.set_marked_text("", 0..0);
        assert_eq!(s.document(), "a日b");
        assert!(s.backend.preedit.is_none());
    }

    #[test]
    fn unmark_and_replace() {
        let mut s = session("hello", 5);
        s.set_marked_text("´", 1..1);
        s.unmark_text();
        assert_eq!(s.backend.text, "hello´");
        s.replace_range(0..5, "salut");
        assert_eq!(s.document(), "salut´");
        assert_eq!(s.text_in_range(0..2), "sa");
        assert_eq!(s.position_from(2, -3), None);
        assert_eq!(s.position_from(2, 3), Some(5));
        assert_eq!(s.position_in_direction(0, Direction::Right, 1), Some(1));
        assert_eq!(session("deux mots", 0).word_range_at(6), 5..9);
        // Sélection au milieu d'une composition.
        let mut m = session("", 0);
        m.set_marked_text("abc", 3..3);
        m.set_selected_range(1..2);
        assert_eq!(m.selected_range(), 1..2);
        assert!(m.marked_range().is_some());
    }
}
