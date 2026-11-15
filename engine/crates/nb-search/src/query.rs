//! Requêtes : analyse, correspondance d'un mot, recherche dans une note (précédent / suivant)
//! et extraits surlignés.

use core::ops::Range;

use nb_model::values::Rect;

use crate::doc::{SearchDoc, SegmentKey};
use crate::fold::{fuzzy_budget, levenshtein_within, tokenize};

/// Mot de requête.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryTerm {
    /// Forme pliée.
    pub text: String,
    /// Correspondance par préfixe (dernier mot en cours de frappe, ou mot suivi de `*`).
    pub prefix: bool,
    /// Distance d'édition tolérée.
    pub fuzzy: usize,
}

/// Requête : tous les mots doivent se trouver dans la note.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Query {
    /// Mots.
    pub terms: Vec<QueryTerm>,
}

/// Comment un mot de la note correspond à un mot de requête.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchKind {
    /// Approché (faute de frappe).
    Fuzzy,
    /// Préfixe.
    Prefix,
    /// Exact (après pliage).
    Exact,
}

impl MatchKind {
    /// Poids dans le score.
    pub fn weight(self) -> f32 {
        match self {
            MatchKind::Exact => 1.0,
            MatchKind::Prefix => 0.8,
            MatchKind::Fuzzy => 0.6,
        }
    }
}

impl QueryTerm {
    /// Correspondance d'un mot plié.
    pub fn matches(&self, token: &str) -> Option<MatchKind> {
        if token == self.text {
            Some(MatchKind::Exact)
        } else if self.prefix && token.starts_with(&self.text) {
            Some(MatchKind::Prefix)
        } else if self.fuzzy > 0 && levenshtein_within(token, &self.text, self.fuzzy).is_some() {
            Some(MatchKind::Fuzzy)
        } else {
            None
        }
    }
}

impl Query {
    /// Analyse une saisie : mots pliés ; le dernier mot est un préfixe pendant la frappe (pas
    /// d'espace final), tout mot suivi de `*` aussi ; tolérance aux fautes selon la longueur.
    pub fn parse(input: &str) -> Query {
        let tokens = tokenize(input);
        let chars: Vec<char> = input.chars().collect();
        let typing = !input.ends_with(char::is_whitespace);
        let n = tokens.len();
        let terms = tokens
            .into_iter()
            .enumerate()
            .map(|(i, t)| {
                let star = chars.get(t.span.end) == Some(&'*');
                QueryTerm { fuzzy: fuzzy_budget(&t.term), prefix: star || (typing && i + 1 == n), text: t.term }
            })
            .collect();
        Query { terms }
    }

    /// Vrai si la requête ne contient aucun mot.
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }
}

/// Correspondance dans un segment.
#[derive(Clone, Debug, PartialEq)]
pub struct FindHit {
    /// Segment.
    pub key: SegmentKey,
    /// Plage de caractères dans le texte du segment.
    pub range: Range<usize>,
    /// Boîtes des caractères (surlignage sur le canevas), si connues.
    pub boxes: Vec<Rect>,
    /// Qualité.
    pub kind: MatchKind,
}

/// Toutes les correspondances d'une note, dans l'ordre de lecture.
pub fn find_all(doc: &SearchDoc, q: &Query) -> Vec<FindHit> {
    let mut out = Vec::new();
    for seg in &doc.segments {
        for t in tokenize(&seg.text) {
            if let Some(kind) = q.terms.iter().filter_map(|qt| qt.matches(&t.term)).max() {
                let boxes = seg.boxes.get(t.span.clone()).map(<[Rect]>::to_vec).unwrap_or_default();
                out.push(FindHit { key: seg.key, range: t.span, boxes, kind });
            }
        }
    }
    out
}

/// Recherche dans une note avec navigation (⌘G / ⌘⇧G).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FindCursor {
    /// Correspondances.
    pub hits: Vec<FindHit>,
    /// Correspondance courante.
    pub current: Option<usize>,
}

impl FindCursor {
    /// Lance une recherche ; la première correspondance devient courante.
    pub fn new(doc: &SearchDoc, input: &str) -> Self {
        let hits = find_all(doc, &Query::parse(input));
        let current = (!hits.is_empty()).then_some(0);
        FindCursor { hits, current }
    }

    /// Correspondance courante.
    pub fn hit(&self) -> Option<&FindHit> {
        self.hits.get(self.current?)
    }

    /// Suivante (revient au début).
    pub fn next_hit(&mut self) -> Option<&FindHit> {
        let n = self.hits.len();
        self.current = self.current.map(|c| (c + 1) % n.max(1));
        self.hit()
    }

    /// Précédente (revient à la fin).
    pub fn prev_hit(&mut self) -> Option<&FindHit> {
        let n = self.hits.len();
        self.current = self.current.map(|c| (c + n - 1) % n.max(1));
        self.hit()
    }
}

/// Extrait surligné d'un segment.
#[derive(Clone, Debug, PartialEq)]
pub struct Snippet {
    /// Segment.
    pub key: SegmentKey,
    /// Texte de l'extrait (avec « … » aux coupures).
    pub text: String,
    /// Plages surlignées, en caractères dans `text`.
    pub highlights: Vec<Range<usize>>,
    /// Position (caractères) du début de l'extrait dans le segment.
    pub offset: usize,
}

/// Extraits d'une note : au plus `max` segments, fenêtre de `width` caractères centrée sur les
/// correspondances.
pub fn snippets(doc: &SearchDoc, q: &Query, max: usize, width: usize) -> Vec<Snippet> {
    let hits = find_all(doc, q);
    let mut out: Vec<Snippet> = Vec::new();
    for seg in &doc.segments {
        if out.len() >= max {
            break;
        }
        let seg_hits: Vec<&FindHit> = hits.iter().filter(|h| h.key == seg.key).collect();
        let Some(first) = seg_hits.first() else { continue };
        let chars: Vec<char> = seg.text.chars().collect();
        let start = first.range.start.saturating_sub(width / 3);
        let start = (0..=start).rev().find(|i| *i == 0 || chars[*i - 1].is_whitespace()).unwrap_or(start);
        let end = (start + width).min(chars.len());
        let mut text = String::new();
        let lead = usize::from(start > 0);
        if start > 0 {
            text.push('…');
        }
        text.extend(&chars[start..end]);
        if end < chars.len() {
            text.push('…');
        }
        let highlights = seg_hits
            .iter()
            .filter(|h| h.range.start >= start && h.range.end <= end)
            .map(|h| h.range.start - start + lead..h.range.end - start + lead)
            .collect();
        out.push(Snippet { key: seg.key, text, highlights, offset: start });
    }
    out
}
