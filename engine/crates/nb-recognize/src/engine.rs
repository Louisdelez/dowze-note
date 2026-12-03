//! Reconnaissance d'une page ou d'une sélection : segmentation, appel du moteur, **rattachement
//! des mots aux traits**, sorties pour `nb-search` et pour la conversion en texte.

use crate::ink::{bbox_of, BBox, InkStroke, StrokeId};
use crate::lang::Language;
use crate::recognizer::{HandwritingRecognizer, LineHyp, LineInput, RecognizeError};
use crate::segment::{segment, Line, SegmentOptions};
use nb_model::ids::PageId;
use serde::{Deserialize, Serialize};

/// Mot reconnu, rattaché à son encre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecognizedWord {
    pub text: String,
    pub alternatives: Vec<String>,
    pub confidence: Option<f32>,
    pub bbox: BBox,
    pub strokes: Vec<StrokeId>,
}

/// Ligne reconnue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecognizedLine {
    pub text: String,
    pub words: Vec<RecognizedWord>,
    pub bbox: BBox,
}

/// Résultat pour une page ou une sélection.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PageRecognition {
    pub lines: Vec<RecognizedLine>,
    /// Langue (BCP 47).
    pub language: String,
    /// Moteur utilisé.
    pub backend: String,
}

impl PageRecognition {
    /// Texte (une ligne d'écriture = une ligne de texte) : sortie de « Convertir → Texte ».
    pub fn text(&self) -> String {
        self.lines.iter().map(|l| l.text.as_str()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n")
    }

    /// Texte en un seul paragraphe (lignes jointes par des espaces, césures « -⏎ » recollées).
    pub fn paragraph(&self) -> String {
        let mut out = String::new();
        for l in self.lines.iter().map(|l| l.text.trim()).filter(|t| !t.is_empty()) {
            if out.ends_with('-') && l.chars().next().is_some_and(|c| c.is_lowercase()) {
                out.pop();
            } else if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(l);
        }
        out
    }

    /// Entrée de `nb-search` (recherche dans l'écriture avec surlignage de l'encre).
    pub fn to_search(&self, page: PageId) -> nb_search::HandwritingResult {
        nb_search::HandwritingResult {
            page,
            language: self.language.clone(),
            words: self
                .lines
                .iter()
                .flat_map(|l| &l.words)
                .map(|w| nb_search::RecognizedWord { text: w.text.clone(), bbox: w.bbox.to_rect(), strokes: w.strokes.clone(), alternatives: w.alternatives.clone() })
                .collect(),
        }
    }

    /// Mots qui contiennent un trait donné.
    pub fn words_of_stroke(&self, id: StrokeId) -> impl Iterator<Item = &RecognizedWord> {
        self.lines.iter().flat_map(|l| &l.words).filter(move |w| w.strokes.contains(&id))
    }
}

/// Rattache les mots d'une hypothèse de ligne aux traits de la ligne.
///
/// 1. Le moteur donne les traits (par page) : gardés.
/// 2. Le moteur donne la boîte du mot (Vision) : chaque trait va au mot dont la boîte le
///    recouvre le plus horizontalement.
/// 3. Texte seul (TrOCR) : chaque **mot segmenté** par Dowze Note va au mot reconnu dont la portion
///    du texte (proportionnelle au nombre de caractères) contient son centre ; nombres égaux →
///    correspondance un à un.
pub fn align_line(hyp: &LineHyp, strokes: &[InkStroke], line: &Line) -> RecognizedLine {
    let n = hyp.words.len();
    let mut assign: Vec<Vec<usize>> = vec![Vec::new(); n];
    if n == 0 {
        return RecognizedLine { text: hyp.text.clone(), words: Vec::new(), bbox: line.bbox };
    }
    if hyp.words.iter().all(|w| !w.strokes.is_empty()) {
        // Cas 1.
        for (k, w) in hyp.words.iter().enumerate() {
            assign[k] = line.strokes.iter().copied().filter(|&i| w.strokes.contains(&strokes[i].id)).collect();
        }
    } else if hyp.words.iter().all(|w| w.bbox.is_some()) {
        // Cas 2.
        for &i in &line.strokes {
            let b = strokes[i].bbox();
            let best = hyp
                .words
                .iter()
                .enumerate()
                .map(|(k, w)| {
                    let wb = w.bbox.unwrap_or(BBox::EMPTY);
                    let ov = b.h_overlap(&wb);
                    let dist = (b.cx() - wb.cx()).abs();
                    (k, ov, dist)
                })
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.2.total_cmp(&a.2)))
                .map(|(k, _, _)| k)
                .unwrap_or(0);
            assign[best].push(i);
        }
    } else if line.words.len() == n {
        for (k, g) in line.words.iter().enumerate() {
            assign[k] = g.strokes.clone();
        }
    } else {
        // Cas 3 : portions de texte ↔ positions horizontales.
        let lens: Vec<f32> = hyp.words.iter().map(|w| w.text.chars().count().max(1) as f32).collect();
        let total: f32 = lens.iter().sum::<f32>() + (n as f32 - 1.0).max(0.0);
        let mut spans = Vec::with_capacity(n);
        let mut acc = 0.0;
        for l in &lens {
            spans.push((acc / total, (acc + l) / total));
            acc += l + 1.0;
        }
        let (x0, w) = (line.bbox.x0, line.bbox.width().max(1e-3));
        for g in &line.words {
            let u = (g.bbox.cx() - x0) / w;
            let k = spans
                .iter()
                .enumerate()
                .map(|(k, (s, e))| (k, if u < *s { s - u } else if u > *e { u - e } else { 0.0 }))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(k, _)| k)
                .unwrap_or(0);
            assign[k].extend(&g.strokes);
        }
        // Mots sans encre (le moteur en a vu plus que Dowze Note) : groupe au milieu de leur portion.
        for k in 0..n {
            if assign[k].is_empty() {
                let mid = 0.5 * (spans[k].0 + spans[k].1);
                if let Some(g) = line.words.iter().min_by(|a, b| ((a.bbox.cx() - x0) / w - mid).abs().total_cmp(&((b.bbox.cx() - x0) / w - mid).abs())) {
                    assign[k] = g.strokes.clone();
                }
            }
        }
    }
    let words = hyp
        .words
        .iter()
        .zip(assign)
        .map(|(w, idx)| {
            let mut ids: Vec<StrokeId> = idx.iter().map(|&i| strokes[i].id).collect();
            ids.sort();
            ids.dedup();
            let bb = if idx.is_empty() { w.bbox.unwrap_or(line.bbox) } else { bbox_of(idx.iter().map(|&i| &strokes[i])) };
            RecognizedWord { text: w.text.clone(), alternatives: w.alternatives.clone(), confidence: w.confidence, bbox: bb, strokes: ids }
        })
        .collect();
    RecognizedLine { text: hyp.text.clone(), words, bbox: line.bbox }
}

/// Reconnaissance avec un moteur donné.
pub struct Recognizer {
    pub backend: Box<dyn HandwritingRecognizer>,
    pub segment: SegmentOptions,
}

impl Recognizer {
    pub fn new(backend: Box<dyn HandwritingRecognizer>) -> Self {
        Recognizer { backend, segment: SegmentOptions::default() }
    }

    /// Reconnaît des traits (page entière ou sélection).
    pub fn recognize(&mut self, strokes: &[InkStroke], lang: &Language) -> Result<PageRecognition, RecognizeError> {
        let backend = self.backend.info().id;
        if strokes.is_empty() {
            return Ok(PageRecognition { lines: Vec::new(), language: lang.tag.into(), backend });
        }
        if !self.backend.supports(lang) {
            return Err(RecognizeError::UnsupportedLanguage(lang.tag.into()));
        }
        let seg = segment(strokes, &self.segment);
        if let Some(r) = self.backend.recognize_page(strokes, lang) {
            // Le moteur segmente lui-même : les lignes de Dowze Note servent seulement aux boîtes.
            let hyps = r?;
            let lines = hyps
                .iter()
                .map(|h| {
                    let idx: Vec<usize> = (0..strokes.len()).filter(|&i| h.words.iter().any(|w| w.strokes.contains(&strokes[i].id))).collect();
                    let bbox = bbox_of(idx.iter().map(|&i| &strokes[i]));
                    let line = Line { strokes: idx, words: Vec::new(), bbox, height: seg.height };
                    align_line(h, strokes, &line)
                })
                .collect();
            return Ok(PageRecognition { lines, language: lang.tag.into(), backend });
        }
        let mut lines = Vec::with_capacity(seg.lines.len());
        for line in &seg.lines {
            let input = LineInput { strokes, line: &line.strokes, words: &line.words, height: line.height, bbox: line.bbox };
            let hyp = self.backend.recognize_line(&input, lang)?;
            lines.push(align_line(&hyp, strokes, line));
        }
        Ok(PageRecognition { lines, language: lang.tag.into(), backend })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recognizer::WordHyp;
    use crate::segment::WordGroup;
    use crate::test_util::sid;

    fn stroke(id: u32, x: f32) -> InkStroke {
        InkStroke::from_xy(sid(id), &[(x, 0.0), (x + 8.0, 10.0)])
    }

    fn line_of(strokes: &[InkStroke], groups: &[&[usize]]) -> Line {
        let words: Vec<WordGroup> = groups.iter().map(|g| WordGroup { strokes: g.to_vec(), bbox: bbox_of(g.iter().map(|&i| &strokes[i])) }).collect();
        Line { strokes: (0..strokes.len()).collect(), words, bbox: bbox_of(strokes), height: 10.0 }
    }

    #[test]
    fn align_proportional() {
        // « hello world » : Dowze Note voit 3 groupes (h-ello, world), le moteur 2 mots.
        let s: Vec<InkStroke> = vec![stroke(1, 0.0), stroke(2, 12.0), stroke(3, 60.0)];
        let line = line_of(&s, &[&[0], &[1], &[2]]);
        let hyp = LineHyp::from_text("hello world", None);
        let r = align_line(&hyp, &s, &line);
        assert_eq!(r.words[0].strokes, vec![sid(1), sid(2)]);
        assert_eq!(r.words[1].strokes, vec![sid(3)]);
    }

    #[test]
    fn align_by_boxes() {
        let s: Vec<InkStroke> = vec![stroke(1, 0.0), stroke(2, 12.0), stroke(3, 60.0)];
        let line = line_of(&s, &[&[0, 1, 2]]);
        let w = |t: &str, x0: f32, x1: f32| WordHyp { text: t.into(), alternatives: vec![], confidence: None, bbox: Some(BBox::new(x0, 0.0, x1, 10.0)), strokes: vec![] };
        let hyp = LineHyp { text: "ab c".into(), words: vec![w("ab", 0.0, 22.0), w("c", 55.0, 70.0)], confidence: None };
        let r = align_line(&hyp, &s, &line);
        assert_eq!(r.words[0].strokes, vec![sid(1), sid(2)]);
        assert_eq!(r.words[1].strokes, vec![sid(3)]);
    }

    #[test]
    fn search_output() {
        let s: Vec<InkStroke> = vec![stroke(1, 0.0)];
        let line = line_of(&s, &[&[0]]);
        let r = align_line(&LineHyp::from_text("mot", Some(0.9)), &s, &line);
        let p = PageRecognition { lines: vec![r], language: "fr".into(), backend: "x".into() };
        let page = nb_model::ids::ItemId { op: sid(9), index: 0 };
        let h = p.to_search(page);
        assert_eq!(h.words[0].text, "mot");
        assert_eq!(h.words[0].strokes, vec![sid(1)]);
        assert_eq!(p.text(), "mot");
    }
}
