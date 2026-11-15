//! Point d'accroche du correcteur orthographique (réglage « Check Spelling »).
//!
//! Le correcteur vient de la plateforme (NSSpellChecker sur Apple, Windows.Globalization /
//! ISpellChecker, Hunspell sous Linux, `Intl`/navigateur sur le Web) : la coquille implémente
//! [`SpellChecker`]. Ce module découpe le champ par paragraphes, met les résultats en cache par
//! texte, ignore code, liens et le mot en cours de frappe, et renvoie des rangs du champ que
//! l'éditeur passe à la mise en page (soulignement ondulé).

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::ops::Range;

use nb_model::text::ListKind;
use unicode_segmentation::UnicodeSegmentation;

use crate::snapshot::FieldSnapshot;

/// Correcteur fourni par la plateforme.
pub trait SpellChecker {
    /// Plages (octets UTF-8 de `text`) mal orthographiées.
    fn misspelled(&self, text: &str, language: Option<&str>) -> Vec<Range<usize>>;
    /// Suggestions pour un mot.
    fn suggestions(&self, _word: &str, _language: Option<&str>) -> Vec<String> {
        Vec::new()
    }
}

/// Correcteur par liste de mots (tests, repli hors ligne) : tout mot alphabétique de deux
/// lettres ou plus absent de la liste est signalé.
#[derive(Clone, Debug, Default)]
pub struct WordListChecker {
    words: HashSet<String>,
}

impl WordListChecker {
    /// Correcteur à partir d'une liste.
    pub fn new<'a>(words: impl IntoIterator<Item = &'a str>) -> Self {
        WordListChecker { words: words.into_iter().map(str::to_lowercase).collect() }
    }
}

impl SpellChecker for WordListChecker {
    fn misspelled(&self, text: &str, _language: Option<&str>) -> Vec<Range<usize>> {
        text.split_word_bound_indices()
            .filter(|(_, w)| w.chars().count() >= 2 && w.chars().all(char::is_alphabetic) && !self.words.contains(&w.to_lowercase()))
            .map(|(i, w)| i..i + w.len())
            .collect()
    }

    fn suggestions(&self, word: &str, _language: Option<&str>) -> Vec<String> {
        // Distance d'édition 1 sur la liste (suffisant pour un repli).
        let w = word.to_lowercase();
        let mut v: Vec<String> = self.words.iter().filter(|c| edit1(&w, c)).cloned().collect();
        v.sort();
        v
    }
}

fn edit1(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let (mut i, mut j, mut d) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        d += 1;
        if d > 1 {
            return false;
        }
        match a.len().cmp(&b.len()) {
            std::cmp::Ordering::Greater => i += 1,
            std::cmp::Ordering::Less => j += 1,
            std::cmp::Ordering::Equal => {
                i += 1;
                j += 1;
            }
        }
    }
    d + (a.len() - i) + (b.len() - j) <= 1
}

/// Cache des résultats par paragraphe.
#[derive(Clone, Debug, Default)]
pub struct SpellCache {
    by_text: HashMap<u64, Vec<Range<usize>>>,
}

impl SpellCache {
    /// Plages fautives du champ (rangs). `caret` : le mot touchant le curseur est ignoré tant
    /// qu'on le tape.
    pub fn check(&mut self, checker: &dyn SpellChecker, snap: &FieldSnapshot, language: Option<&str>, caret: Option<usize>) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        for p in &snap.paragraphs {
            if p.style.list == ListKind::CodeBlock || p.text.is_empty() {
                continue;
            }
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (&p.text, language).hash(&mut h);
            let key = h.finish();
            let bytes = self.by_text.entry(key).or_insert_with(|| checker.misspelled(&p.text, language)).clone();
            for b in bytes {
                let a = p.char_of(b.start);
                let e = p.char_of(b.end);
                // Pas de correction dans le code en ligne ni les liens.
                let skip = p.runs.iter().any(|r| (r.style.code || r.style.link.is_some()) && r.range.start < e && a < r.range.end);
                let at_caret = caret.is_some_and(|c| c >= p.start + a && c <= p.start + e);
                if !skip && !at_caret {
                    out.push(p.start + a..p.start + e);
                }
            }
        }
        if self.by_text.len() > 4096 {
            self.by_text.clear();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_list_checker() {
        let c = WordListChecker::new(["une", "faute", "ici"]);
        let s = FieldSnapshot::from_plain("une fote ici\nfaute");
        let mut cache = SpellCache::default();
        assert_eq!(cache.check(&c, &s, None, None), vec![4..8]);
        assert!(cache.check(&c, &s, None, Some(8)).is_empty());
        assert_eq!(c.suggestions("fote", None), Vec::<String>::new());
        assert_eq!(c.suggestions("faut", None), vec!["faute".to_owned()]);
    }
}
