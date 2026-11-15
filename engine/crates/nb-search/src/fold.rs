//! Normalisation et découpage en mots, communs à l'indexation, aux requêtes et au surlignage.
//!
//! Pliage : minuscules, diacritiques retirés (décomposition NFKD puis suppression des marques
//! combinantes : « Été » → « ete »), ligatures développées (« œ » → « oe », « æ » → « ae »,
//! « ß » → « ss »). Un mot est une suite de caractères alphanumériques ; l'apostrophe sépare
//! (« l'été » → « l », « ete »). Chaque mot garde sa position dans le texte d'origine (en
//! caractères) pour le surlignage.

use core::ops::Range;

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// Mot plié et sa position (en caractères) dans le texte d'origine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    /// Forme pliée.
    pub term: String,
    /// Plage de caractères dans le texte d'origine.
    pub span: Range<usize>,
}

/// Plie un caractère (peut donner zéro, un ou plusieurs caractères).
pub fn fold_char(c: char, out: &mut String) {
    match c {
        'œ' | 'Œ' => out.push_str("oe"),
        'æ' | 'Æ' => out.push_str("ae"),
        'ß' | 'ẞ' => out.push_str("ss"),
        'ı' => out.push('i'),
        _ if c.is_ascii() => out.push(c.to_ascii_lowercase()),
        _ => {
            for d in c.to_lowercase().collect::<String>().nfkd() {
                if !is_combining_mark(d) {
                    out.push(d);
                }
            }
        }
    }
}

/// Plie une chaîne entière.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        fold_char(c, &mut out);
    }
    out
}

/// Découpe en mots pliés avec leurs positions.
pub fn tokenize(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut start = 0usize;
    let mut idx = 0usize;
    for c in text.chars() {
        if c.is_alphanumeric() {
            if cur.is_empty() {
                start = idx;
            }
            fold_char(c, &mut cur);
        } else if !cur.is_empty() {
            out.push(Token { term: core::mem::take(&mut cur), span: start..idx });
        }
        idx += 1;
    }
    if !cur.is_empty() {
        out.push(Token { term: cur, span: start..idx });
    }
    out
}

/// Distance d'édition de Levenshtein bornée : `None` si elle dépasse `max`.
pub fn levenshtein_within(a: &str, b: &str, max: usize) -> Option<usize> {
    if a.is_ascii() && b.is_ascii() {
        return lev_slice(a.as_bytes(), b.as_bytes(), max);
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    lev_slice(&a, &b, max)
}

fn lev_slice<T: PartialEq>(a: &[T], b: &[T], max: usize) -> Option<usize> {
    if a.len().abs_diff(b.len()) > max {
        return None;
    }
    const STACK: usize = 64;
    let mut prev_s = [0usize; STACK + 1];
    let mut cur_s = [0usize; STACK + 1];
    let (mut prev_h, mut cur_h);
    let (prev, cur): (&mut [usize], &mut [usize]) = if b.len() <= STACK {
        (&mut prev_s[..=b.len()], &mut cur_s[..=b.len()])
    } else {
        prev_h = vec![0; b.len() + 1];
        cur_h = vec![0; b.len() + 1];
        (&mut prev_h[..], &mut cur_h[..])
    };
    for (j, p) in prev.iter_mut().enumerate() {
        *p = j;
    }
    let (mut prev, mut cur) = (prev, cur);
    for i in 1..=a.len() {
        cur[0] = i;
        let mut row_min = cur[0];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
            row_min = row_min.min(cur[j]);
        }
        if row_min > max {
            return None;
        }
        core::mem::swap(&mut prev, &mut cur);
    }
    (prev[b.len()] <= max).then_some(prev[b.len()])
}

/// Distance tolérée pour un mot de requête : 0 sous 5 lettres, 1 jusqu'à 8, 2 au-delà.
pub fn fuzzy_budget(term: &str) -> usize {
    match term.chars().count() {
        0..=4 => 0,
        5..=8 => 1,
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_folding_and_spans() {
        assert_eq!(fold("Été À l'ŒUVRE, ça va Straße"), "ete a l'oeuvre, ca va strasse");
        let t = tokenize("L'été dernier, Noël");
        let terms: Vec<&str> = t.iter().map(|x| x.term.as_str()).collect();
        assert_eq!(terms, vec!["l", "ete", "dernier", "noel"]);
        assert_eq!(t[1].span, 2..5);
        assert_eq!(t[3].span, 15..19);
        assert_eq!(tokenize("😀 x²"), vec![Token { term: "x2".into(), span: 2..4 }]);
    }

    #[test]
    fn bounded_levenshtein() {
        assert_eq!(levenshtein_within("photosynthese", "photosyntese", 2), Some(1));
        assert_eq!(levenshtein_within("chat", "chien", 1), None);
        assert_eq!(levenshtein_within("abc", "abc", 0), Some(0));
        assert_eq!(fuzzy_budget("chat"), 0);
        assert_eq!(fuzzy_budget("cellule"), 1);
        assert_eq!(fuzzy_budget("mitochondrie"), 2);
    }
}
