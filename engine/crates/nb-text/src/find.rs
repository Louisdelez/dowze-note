//! Recherche et remplacement dans le texte d'un champ ou d'une note entière.
//!
//! Comparaison caractère à caractère après repli (casse, accents) qui garde la correspondance
//! 1:1 des rangs : les plages trouvées sont directement des rangs du champ.

use std::ops::Range;

use nb_model::ids::EntityId;
use nb_model::state::{NoteState, TextKey};

use crate::geometry::range_line_rects;
use crate::layout::FieldLayout;
use crate::snapshot::FieldSnapshot;

/// Options de recherche.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    /// Respecter la casse.
    pub case_sensitive: bool,
    /// Mot entier seulement.
    pub whole_word: bool,
    /// Respecter les accents (sinon « e » trouve « é »).
    pub diacritic_sensitive: bool,
}

fn fold_char(c: char, o: FindOptions) -> char {
    let c = if o.case_sensitive { c } else { c.to_lowercase().next().unwrap_or(c) };
    if o.diacritic_sensitive {
        return c;
    }
    match c {
        'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => 'a',
        'À' | 'Â' | 'Ä' | 'Á' | 'Ã' | 'Å' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'î' | 'ï' | 'í' | 'ì' => 'i',
        'Î' | 'Ï' | 'Í' | 'Ì' => 'I',
        'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
        'Ô' | 'Ö' | 'Ó' | 'Ò' | 'Õ' => 'O',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'Ù' | 'Û' | 'Ü' | 'Ú' => 'U',
        'ç' => 'c',
        'Ç' => 'C',
        'ñ' => 'n',
        'Ñ' => 'N',
        'ÿ' => 'y',
        '’' | '‘' => '\'',
        '“' | '”' => '"',
        c => c,
    }
}

/// Toutes les occurrences de `query` dans le champ (sans chevauchement, dans l'ordre).
pub fn find_all(snap: &FieldSnapshot, query: &str, opts: FindOptions) -> Vec<Range<usize>> {
    let q: Vec<char> = query.chars().map(|c| fold_char(c, opts)).collect();
    if q.is_empty() {
        return Vec::new();
    }
    let hay: Vec<char> = snap.plain_text().chars().map(|c| fold_char(c, opts)).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + q.len() <= hay.len() {
        if hay[i..i + q.len()] == q[..] {
            let ok = !opts.whole_word || {
                let before = i.checked_sub(1).map(|j| hay[j]);
                let after = hay.get(i + q.len()).copied();
                before.is_none_or(|c| !c.is_alphanumeric()) && after.is_none_or(|c| !c.is_alphanumeric())
            };
            if ok {
                out.push(i..i + q.len());
                i += q.len();
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Occurrence dans une note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteMatch {
    /// Champ (corps, bloc, cellule).
    pub field: TextKey,
    /// Plage dans le champ.
    pub range: Range<usize>,
}

/// Recherche dans tous les champs de texte vivants d'une note (corps d'abord, puis blocs dans
/// l'ordre des pages).
pub fn find_in_note(state: &NoteState, query: &str, opts: FindOptions) -> Vec<NoteMatch> {
    let mut out = Vec::new();
    for key in crate::textonly::text_fields_in_order(state) {
        let Some(t) = state.texts.get(&key) else { continue };
        let snap = FieldSnapshot::from_rich_text(t);
        out.extend(find_all(&snap, query, opts).into_iter().map(|range| NoteMatch { field: key, range }));
    }
    out
}

/// État de la barre de recherche (slice `FindInNoteInput`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FindState {
    /// Requête.
    pub query: String,
    /// Options.
    pub options: FindOptions,
    /// Occurrences.
    pub matches: Vec<Range<usize>>,
    /// Occurrence courante.
    pub current: Option<usize>,
}

impl FindState {
    /// Relance la recherche ; l'occurrence courante devient la première après `from`.
    pub fn update(&mut self, snap: &FieldSnapshot, query: &str, options: FindOptions, from: usize) {
        self.query = query.to_owned();
        self.options = options;
        self.matches = find_all(snap, query, options);
        self.current = if self.matches.is_empty() { None } else { Some(self.matches.iter().position(|m| m.start >= from).unwrap_or(0)) };
    }

    /// Occurrence suivante (⌘G), circulaire.
    pub fn next_match(&mut self) -> Option<Range<usize>> {
        let n = self.matches.len();
        if n == 0 {
            return None;
        }
        let i = self.current.map_or(0, |c| (c + 1) % n);
        self.current = Some(i);
        Some(self.matches[i].clone())
    }

    /// Occurrence précédente (⌘⇧G), circulaire.
    pub fn previous_match(&mut self) -> Option<Range<usize>> {
        let n = self.matches.len();
        if n == 0 {
            return None;
        }
        let i = self.current.map_or(n - 1, |c| (c + n - 1) % n);
        self.current = Some(i);
        Some(self.matches[i].clone())
    }

    /// Rectangles de surlignage des occurrences (courante en premier).
    pub fn highlight_rects(&self, layout: &FieldLayout) -> Vec<(nb_model::values::Rect, bool)> {
        let mut v = Vec::new();
        for (i, m) in self.matches.iter().enumerate() {
            for (r, _) in range_line_rects(layout, m.clone(), false) {
                v.push((r, Some(i) == self.current));
            }
        }
        v
    }
}

/// Champ `EntityId` d'une clé (pour l'éditeur) ; `None` pour une cellule sans entité connue.
pub fn field_of(state: &NoteState, key: TextKey) -> Option<EntityId> {
    match key {
        TextKey::Body => Some(nb_model::op::BODY_TEXT),
        TextKey::Entity(e) => Some(e),
        TextKey::Cell { table, row, column } => {
            let b = state.block(table)?;
            b.table.as_ref()?.cell(row, column)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_and_words() {
        let s = FieldSnapshot::from_plain("Élève, élevé ; eleve\nleve");
        let o = FindOptions::default();
        assert_eq!(find_all(&s, "eleve", o), vec![0..5, 7..12, 15..20]);
        assert_eq!(find_all(&s, "élève", FindOptions { diacritic_sensitive: true, ..o }), vec![0..5]);
        assert_eq!(find_all(&s, "Élève", FindOptions { diacritic_sensitive: true, case_sensitive: true, ..o }), vec![0..5]);
        assert_eq!(find_all(&s, "leve", FindOptions { whole_word: true, ..o }), vec![21..25]);
        let mut st = FindState::default();
        st.update(&s, "e", o, 8);
        assert_eq!(st.matches[st.current.unwrap()].start, 9);
        let n = st.matches.len();
        st.current = Some(n - 1);
        assert_eq!(st.next_match().unwrap().start, 0);
    }
}
