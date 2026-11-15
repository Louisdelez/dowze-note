//! Index inversé compact, en Rust pur (toutes cibles, dont `wasm32`).

use std::collections::{BTreeMap, HashMap};

use nb_model::ids::Uuid;

use crate::doc::{SearchDoc, SegmentKey};
use crate::fold::tokenize;
use crate::index::SearchIndex;
use crate::query::{MatchKind, Query};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Posting {
    doc: u32,
    tf: u16,
    title_tf: u16,
}

#[derive(Clone, Debug)]
struct DocEntry {
    note: Uuid,
    len: u32,
    terms: Vec<String>,
}

/// Index mémoire : dictionnaire trié (préfixes par intervalle), listes de postings par note,
/// score BM25 avec bonus de titre.
#[derive(Clone, Debug, Default)]
pub struct MemIndex {
    docs: Vec<Option<DocEntry>>,
    free: Vec<u32>,
    ids: HashMap<Uuid, u32>,
    terms: BTreeMap<String, Vec<Posting>>,
    total_len: u64,
    live: usize,
}

const K1: f32 = 1.2;
const B: f32 = 0.75;
const TITLE_BOOST: f32 = 2.0;

impl MemIndex {
    /// Index vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Nombre de mots distincts.
    pub fn term_count(&self) -> usize {
        self.terms.len()
    }

    fn expand(&self, t: &crate::query::QueryTerm) -> Vec<(&String, MatchKind)> {
        let mut out = Vec::new();
        if t.prefix {
            for (k, _) in self.terms.range(t.text.clone()..).take_while(|(k, _)| k.starts_with(&t.text)) {
                out.push((k, if *k == t.text { MatchKind::Exact } else { MatchKind::Prefix }));
            }
        } else if let Some((k, _)) = self.terms.get_key_value(&t.text) {
            out.push((k, MatchKind::Exact));
        }
        if t.fuzzy > 0 {
            for k in self.terms.keys() {
                if out.iter().any(|(x, _)| *x == k) {
                    continue;
                }
                if t.matches(k) == Some(MatchKind::Fuzzy) {
                    out.push((k, MatchKind::Fuzzy));
                }
            }
        }
        out
    }
}

impl SearchIndex for MemIndex {
    fn upsert(&mut self, doc: &SearchDoc) {
        self.remove(doc.note);
        let mut counts: HashMap<String, (u16, u16)> = HashMap::new();
        let mut len = 0u32;
        for seg in &doc.segments {
            let title = seg.key == SegmentKey::Title;
            for t in tokenize(&seg.text) {
                len += 1;
                let e = counts.entry(t.term).or_insert((0, 0));
                e.0 = e.0.saturating_add(1);
                if title {
                    e.1 = e.1.saturating_add(1);
                }
            }
        }
        let id = match self.free.pop() {
            Some(i) => i,
            None => {
                self.docs.push(None);
                (self.docs.len() - 1) as u32
            }
        };
        let mut terms = Vec::with_capacity(counts.len());
        for (term, (tf, title_tf)) in counts {
            let list = self.terms.entry(term.clone()).or_default();
            let p = Posting { doc: id, tf, title_tf };
            match list.binary_search_by_key(&id, |p| p.doc) {
                Ok(i) => list[i] = p,
                Err(i) => list.insert(i, p),
            }
            terms.push(term);
        }
        self.docs[id as usize] = Some(DocEntry { note: doc.note, len, terms });
        self.ids.insert(doc.note, id);
        self.total_len += len as u64;
        self.live += 1;
    }

    fn remove(&mut self, note: Uuid) {
        let Some(id) = self.ids.remove(&note) else { return };
        let Some(entry) = self.docs[id as usize].take() else { return };
        for t in &entry.terms {
            if let Some(list) = self.terms.get_mut(t) {
                if let Ok(i) = list.binary_search_by_key(&id, |p| p.doc) {
                    list.remove(i);
                }
                if list.is_empty() {
                    self.terms.remove(t);
                }
            }
        }
        self.total_len -= entry.len as u64;
        self.live -= 1;
        self.free.push(id);
    }

    fn search_notes(&mut self, q: &Query, limit: usize) -> Vec<(Uuid, f32)> {
        if q.is_empty() || self.live == 0 {
            return Vec::new();
        }
        let n = self.live as f32;
        let avg = (self.total_len as f32 / n).max(1.0);
        let mut acc: HashMap<u32, (f32, usize)> = HashMap::new();
        for (qi, t) in q.terms.iter().enumerate() {
            let mut best: HashMap<u32, f32> = HashMap::new();
            for (term, kind) in self.expand(t) {
                let list = &self.terms[term];
                let df = list.len() as f32;
                let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
                for p in list {
                    let len = self.docs[p.doc as usize].as_ref().map_or(1, |d| d.len) as f32;
                    let tf = p.tf as f32 + (TITLE_BOOST - 1.0) * p.title_tf as f32;
                    let s = kind.weight() * idf * tf * (K1 + 1.0) / (tf + K1 * (1.0 - B + B * len / avg));
                    let e = best.entry(p.doc).or_insert(0.0);
                    if s > *e {
                        *e = s;
                    }
                }
            }
            for (doc, s) in best {
                let e = acc.entry(doc).or_insert((0.0, 0));
                if e.1 == qi {
                    e.0 += s;
                    e.1 += 1;
                }
            }
        }
        let need = q.terms.len();
        let mut hits: Vec<(Uuid, f32)> = acc
            .into_iter()
            .filter(|(_, (_, c))| *c == need)
            .filter_map(|(d, (s, _))| self.docs[d as usize].as_ref().map(|e| (e.note, s)))
            .collect();
        hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        hits.truncate(limit);
        hits
    }

    fn len(&self) -> usize {
        self.live
    }
}
