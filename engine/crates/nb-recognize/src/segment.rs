//! Segmentation de l'encre en **lignes** puis en **mots**, à partir des traits seuls.
//!
//! * Hauteur de référence `H` : médiane des hauteurs des traits « principaux » (les points,
//!   virgules et accents en sont exclus), par page puis par ligne.
//! * Lignes : profil de projection vertical de l'encre, plages au-dessus de 6 % du maximum
//!   local ; chaque trait va à la plage de son centre (voir [`segment`]). Les colonnes côte à
//!   côte ne sont pas séparées (limite connue).
//! * Mots : les traits d'une ligne sont regroupés par recouvrement horizontal ; les écarts
//!   entre groupes sont classés en deux familles (seuil d'Otsu) — écart entre lettres et
//!   espace entre mots —, avec repli sur `0,5 H` quand les écarts ne sont pas bimodaux.

use crate::ink::{BBox, InkStroke};
use serde::{Deserialize, Serialize};

/// Réglages.
#[derive(Clone, Copy, Debug)]
pub struct SegmentOptions {
    /// Seuil d'espace entre mots de repli (× hauteur de ligne).
    pub word_gap: f32,
    /// Bornes du seuil appris (× hauteur de ligne).
    pub word_gap_min: f32,
    pub word_gap_max: f32,
}

impl Default for SegmentOptions {
    fn default() -> Self {
        SegmentOptions { word_gap: 0.5, word_gap_min: 0.22, word_gap_max: 1.2 }
    }
}

/// Mot (groupe de traits).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WordGroup {
    /// Rangs dans le tableau de traits d'entrée.
    pub strokes: Vec<usize>,
    pub bbox: BBox,
}

/// Ligne d'écriture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    /// Rangs des traits (ordre gauche → droite).
    pub strokes: Vec<usize>,
    pub words: Vec<WordGroup>,
    pub bbox: BBox,
    /// Hauteur de référence de la ligne (pt).
    pub height: f32,
}

/// Résultat de la segmentation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Segmentation {
    pub lines: Vec<Line>,
    /// Hauteur de référence de la page (pt).
    pub height: f32,
}

fn median(mut v: Vec<f32>) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

/// Seuil d'Otsu sur une liste d'écarts ; `None` si les deux familles ne sont pas séparées.
fn otsu(gaps: &[f32]) -> Option<f32> {
    if gaps.len() < 2 {
        return None;
    }
    let mut g = gaps.to_vec();
    g.sort_by(|a, b| a.total_cmp(b));
    let n = g.len() as f32;
    let total: f32 = g.iter().sum();
    let mut best = (0.0f32, None);
    let mut sum_low = 0.0;
    for k in 1..g.len() {
        sum_low += g[k - 1];
        let (w0, w1) = (k as f32 / n, 1.0 - k as f32 / n);
        let (m0, m1) = (sum_low / k as f32, (total - sum_low) / (n - k as f32));
        let between = w0 * w1 * (m0 - m1) * (m0 - m1);
        if between > best.0 && g[k] > g[k - 1] {
            best = (between, Some((k, m0, m1)));
        }
    }
    let (k, m0, m1) = best.1?;
    // Familles distinctes : la haute est nettement au-dessus de la basse.
    if m1 > 1.8 * m0.max(0.0) + 1e-3 {
        Some(0.5 * (g[k - 1] + g[k]))
    } else {
        None
    }
}

/// Découpe une ligne (rangs de traits) en mots.
pub fn split_words(strokes: &[InkStroke], line: &[usize], height: f32, opt: &SegmentOptions) -> Vec<WordGroup> {
    let mut idx: Vec<(usize, BBox)> = line.iter().map(|&i| (i, strokes[i].bbox())).collect();
    idx.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
    // Groupes par recouvrement horizontal.
    let tol = 0.04 * height;
    let mut clusters: Vec<WordGroup> = Vec::new();
    for (i, b) in idx {
        match clusters.last_mut() {
            Some(c) if b.x0 <= c.bbox.x1 + tol => {
                c.strokes.push(i);
                c.bbox = c.bbox.union(&b);
            }
            _ => clusters.push(WordGroup { strokes: vec![i], bbox: b }),
        }
    }
    if clusters.len() <= 1 {
        return clusters;
    }
    let gaps: Vec<f32> = clusters.windows(2).map(|w| (w[1].bbox.x0 - w[0].bbox.x1).max(0.0)).collect();
    let fallback = opt.word_gap * height;
    let t = match otsu(&gaps) {
        Some(t) => t.clamp(opt.word_gap_min * height, opt.word_gap_max * height),
        None => {
            // Écarts homogènes : soit tout un mot (petits écarts), soit un mot par groupe.
            fallback
        }
    };
    let mut words: Vec<WordGroup> = Vec::new();
    for (k, c) in clusters.into_iter().enumerate() {
        if k > 0 && gaps[k - 1] <= t {
            let w = words.last_mut().expect("mot précédent");
            w.strokes.extend(c.strokes);
            w.bbox = w.bbox.union(&c.bbox);
        } else {
            words.push(c);
        }
    }
    words
}

/// Segmente les traits d'une page (ou d'une sélection) en lignes et mots.
///
/// Lignes : **profil de projection vertical** de l'encre (points rééchantillonnés tous les
/// 0,5 pt, lissé sur ~ un quart de hauteur de ligne) ; une ligne = une plage où la densité
/// dépasse 6 % de son maximum local. Robuste aux traits fragmentés, aux points, accents et
/// jambages. Chaque trait va à la plage qui contient son centre (ou la plus proche) ; les
/// plages minces (points isolés) rejoignent la plus proche.
pub fn segment(strokes: &[InkStroke], opt: &SegmentOptions) -> Segmentation {
    let boxes: Vec<BBox> = strokes.iter().map(|s| s.bbox()).collect();
    let valid: Vec<usize> = (0..strokes.len()).filter(|&i| !boxes[i].is_empty()).collect();
    if valid.is_empty() {
        return Segmentation::default();
    }
    let mut page = BBox::EMPTY;
    for &i in &valid {
        page = page.union(&boxes[i]);
    }
    // Échelle : médiane des hauteurs des traits « longs » (les fragments et points exclus).
    let mut lens: Vec<(f32, f32)> = valid.iter().map(|&i| (strokes[i].length(), boxes[i].height())).collect();
    lens.sort_by(|a, b| a.0.total_cmp(&b.0));
    let long: Vec<f32> = lens[lens.len() / 2..].iter().map(|x| x.1).collect();
    let h = median(long).max(2.0);

    // Profil vertical.
    let bin = 0.5f32;
    let n = ((page.height() / bin).ceil() as usize + 1).max(1);
    let mut prof = vec![0f32; n];
    for &i in &valid {
        let pts = &strokes[i].points;
        let mut add = |y: f32, w: f32| {
            let k = (((y - page.y0) / bin) as usize).min(n - 1);
            prof[k] += w;
        };
        if pts.len() == 1 {
            add(pts[0].y, 1.0);
        }
        for w2 in pts.windows(2) {
            let (a, b) = (w2[0], w2[1]);
            let d = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
            let m = (d / bin).ceil().max(1.0) as usize;
            for k in 0..m {
                let t = k as f32 / m as f32;
                add(a.y + (b.y - a.y) * t, d / m as f32);
            }
        }
    }
    let rad = ((0.25 * h / bin) as usize).max(1);
    let mut smooth = vec![0f32; n];
    let mut acc = 0f32;
    for k in 0..n + rad {
        if k < n {
            acc += prof[k];
        }
        if k > 2 * rad && k - 2 * rad - 1 < n {
            acc -= prof[k - 2 * rad - 1];
        }
        if k >= rad && k - rad < n {
            smooth[k - rad] = acc;
        }
    }
    // Plages au-dessus du seuil (relatif au maximum dans une fenêtre de ± 2 hauteurs).
    let win = ((2.0 * h / bin) as usize).max(1);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut start: Option<usize> = None;
    for k in 0..n {
        let lo = k.saturating_sub(win);
        let hi = (k + win).min(n - 1);
        let local = smooth[lo..=hi].iter().copied().fold(0.0, f32::max);
        let on = smooth[k] > 0.06 * local && smooth[k] > 0.0;
        match (on, start) {
            (true, None) => start = Some(k),
            (false, Some(s0)) => {
                runs.push((s0, k));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s0) = start {
        runs.push((s0, n));
    }
    if runs.is_empty() {
        runs.push((0, n));
    }
    // Plages minces (points, accents isolés) fusionnées avec la voisine la plus proche.
    loop {
        let heights: Vec<usize> = runs.iter().map(|r| r.1 - r.0).collect();
        let med = median(heights.iter().map(|&x| x as f32).collect());
        let Some(k) = (0..runs.len()).find(|&k| (heights[k] as f32) < 0.35 * med && runs.len() > 1) else { break };
        let gap_prev = if k > 0 { runs[k].0 - runs[k - 1].1 } else { usize::MAX };
        let gap_next = if k + 1 < runs.len() { runs[k + 1].0 - runs[k].1 } else { usize::MAX };
        if gap_prev <= gap_next {
            runs[k - 1].1 = runs[k].1;
        } else {
            runs[k + 1].0 = runs[k].0;
        }
        runs.remove(k);
    }
    let to_y = |k: usize| page.y0 + k as f32 * bin;
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); runs.len()];
    for &i in &valid {
        let cy = boxes[i].cy();
        let k = runs
            .iter()
            .enumerate()
            .map(|(k, r)| {
                let (y0, y1) = (to_y(r.0), to_y(r.1));
                (k, if cy < y0 { y0 - cy } else if cy > y1 { cy - y1 } else { 0.0 })
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
            .unwrap_or(0);
        members[k].push(i);
    }
    let lines = members
        .into_iter()
        .filter(|m| !m.is_empty())
        .map(|mut m| {
            m.sort_by(|&a, &b| boxes[a].x0.total_cmp(&boxes[b].x0));
            let mut bb = BBox::EMPTY;
            for &i in &m {
                bb = bb.union(&boxes[i]);
            }
            // Hauteur de corps : médiane des traits longs de la ligne, bornée par la page.
            let mut ls: Vec<(f32, f32)> = m.iter().map(|&i| (strokes[i].length(), boxes[i].height())).collect();
            ls.sort_by(|a, b| a.0.total_cmp(&b.0));
            let lh = median(ls[ls.len() / 2..].iter().map(|x| x.1).collect()).clamp(0.5 * h, 2.0 * h);
            let words = split_words(strokes, &m, lh, opt);
            Line { strokes: m, words, bbox: bb, height: lh }
        })
        .collect();
    Segmentation { lines, height: h }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::sid;

    fn rect_stroke(id: u32, x: f32, y: f32, w: f32, h: f32) -> InkStroke {
        InkStroke::from_xy(sid(id), &[(x, y), (x + w, y + h * 0.5), (x, y + h), (x + w, y + h)])
    }

    #[test]
    fn two_lines_three_words() {
        let mut s = Vec::new();
        let mut id = 0;
        // Ligne 1 : « ab cd » ; ligne 2 : « efg ».
        for (x, y) in [(0.0, 0.0), (12.0, 0.0), (40.0, 0.0), (52.0, 0.0), (0.0, 40.0), (12.0, 40.0), (24.0, 40.0)] {
            s.push(rect_stroke(id, x, y, 10.0, 16.0));
            id += 1;
        }
        // Point d'un i au-dessus de la ligne 2.
        s.push(InkStroke::from_xy(sid(id), &[(30.0, 33.0), (31.0, 34.0)]));
        let seg = segment(&s, &SegmentOptions::default());
        assert_eq!(seg.lines.len(), 2, "{seg:?}");
        assert_eq!(seg.lines[0].words.len(), 2);
        assert_eq!(seg.lines[1].words.len(), 1);
        assert!(seg.lines[1].strokes.contains(&7));
    }

    #[test]
    fn otsu_threshold() {
        assert!(otsu(&[1.0, 1.2, 0.8, 9.0, 10.0]).is_some());
        assert!(otsu(&[1.0, 1.1, 1.2, 0.9]).is_none());
    }
}
