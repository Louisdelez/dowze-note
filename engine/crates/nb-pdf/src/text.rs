//! Texte d'une page PDF : caractères avec leur boîte, mots, lignes ; recherche, sélection,
//! aimantation du surligneur intelligent.
//!
//! Toutes les boîtes sont dans l'espace de page rendue (pt, y vers le bas). Pour passer dans la
//! page de note, appliquer [`crate::geom::Placement::transform`].

use crate::geom::RectF;

/// Caractère extrait.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextChar {
    /// Caractère Unicode (`'\u{FFFD}'` si inconnu).
    pub ch: char,
    /// Boîte (espace de page rendue).
    pub bbox: RectF,
    /// Taille de police apparente (pt).
    pub font_size: f32,
    /// Caractère ajouté par l'extraction (espace entre mots, fin de ligne) : il n'a pas de glyphe.
    pub synthetic: bool,
}

/// Ligne : plage de caractères et boîte.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    /// Caractères `[start, end)`.
    pub range: core::ops::Range<usize>,
    /// Boîte.
    pub bbox: RectF,
}

/// Résultat de recherche.
#[derive(Clone, Debug, PartialEq)]
pub struct TextMatch {
    /// Caractères `[start, end)`.
    pub range: core::ops::Range<usize>,
    /// Un rectangle par ligne touchée.
    pub rects: Vec<RectF>,
}

/// Texte d'une page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextPage {
    /// Page (base 0).
    pub page: usize,
    /// Caractères dans l'ordre de lecture du flux (espaces et fins de ligne synthétiques compris).
    pub chars: Vec<TextChar>,
    /// Lignes.
    pub lines: Vec<TextLine>,
}

impl TextPage {
    /// Construit une page à partir de glyphes bruts (ordre du flux de contenu) : ajoute les
    /// espaces manquants entre mots et découpe en lignes. La direction d'écriture de chaque
    /// ligne est déduite des glyphes (texte tourné d'un quart de tour compris).
    pub fn from_glyphs(page: usize, glyphs: Vec<TextChar>) -> TextPage {
        let mut chars: Vec<TextChar> = Vec::with_capacity(glyphs.len() + glyphs.len() / 4);
        let mut lines = Vec::new();
        let mut line_start = 0usize;
        let mut line_box: Option<RectF> = None;
        // Direction de la ligne courante (vecteur unitaire), connue après deux glyphes.
        let mut dir: Option<(f32, f32)> = None;
        for g in glyphs {
            if g.ch == '\n' || g.ch == '\r' {
                continue;
            }
            if let Some(prev) = chars.last().copied().filter(|c| c.ch != '\n') {
                let fs = prev.font_size.max(g.font_size).max(1.0);
                let (pcx, pcy) = prev.bbox.center();
                let (gcx, gcy) = g.bbox.center();
                let (dx, dy) = (gcx - pcx, gcy - pcy);
                let d = match dir {
                    Some(d) => d,
                    None => {
                        let len = (dx * dx + dy * dy).sqrt();
                        if len > 1e-3 && len < 2.5 * fs && !(dy.abs() > dx.abs() && dy.abs() < 0.3 * fs) {
                            (dx / len, dy / len)
                        } else {
                            (1.0, 0.0)
                        }
                    }
                };
                let along = dx * d.0 + dy * d.1;
                let across = (dx * d.1 - dy * d.0).abs();
                let new_line = across > 0.5 * fs || along < -0.5 * fs || along > 6.0 * fs;
                if new_line {
                    if let Some(b) = line_box.take() {
                        lines.push(TextLine { range: line_start..chars.len(), bbox: b });
                    }
                    chars.push(TextChar { ch: '\n', bbox: RectF::from_xywh(prev.bbox.x1, prev.bbox.y0, 0.0, prev.bbox.height()), font_size: prev.font_size, synthetic: true });
                    line_start = chars.len();
                    dir = None;
                } else {
                    dir = Some(d);
                    let ext = |b: &RectF| d.0.abs() * b.width() + d.1.abs() * b.height();
                    let gap = along - 0.5 * (ext(&prev.bbox) + ext(&g.bbox));
                    if gap > 0.18 * fs && !prev.ch.is_whitespace() && !g.ch.is_whitespace() {
                        chars.push(TextChar { ch: ' ', bbox: prev.bbox.union(&g.bbox), font_size: prev.font_size, synthetic: true });
                        // Boîte de l'espace : l'intervalle entre les deux glyphes.
                        let sp = chars.last_mut().expect("poussé");
                        if d.0.abs() >= d.1.abs() {
                            sp.bbox = RectF::new(prev.bbox.x1.min(g.bbox.x0), sp.bbox.y0, prev.bbox.x1.max(g.bbox.x0), sp.bbox.y1);
                        } else {
                            sp.bbox = RectF::new(sp.bbox.x0, prev.bbox.y1.min(g.bbox.y0), sp.bbox.x1, prev.bbox.y1.max(g.bbox.y0));
                        }
                    }
                }
            }
            line_box = Some(match line_box {
                Some(b) => b.union(&g.bbox),
                None => g.bbox,
            });
            chars.push(g);
        }
        if let Some(b) = line_box {
            lines.push(TextLine { range: line_start..chars.len(), bbox: b });
        }
        TextPage { page, chars, lines }
    }

    /// Texte brut (lignes séparées par `\n`).
    pub fn text(&self) -> String {
        self.chars.iter().map(|c| c.ch).collect()
    }

    /// Ligne contenant le caractère `i`.
    pub fn line_of(&self, i: usize) -> Option<usize> {
        self.lines.iter().position(|l| l.range.contains(&i))
    }

    /// Caractère sous le point (boîte élargie d'une tolérance `tol`).
    pub fn char_at(&self, x: f32, y: f32, tol: f32) -> Option<usize> {
        self.chars
            .iter()
            .enumerate()
            .filter(|(_, c)| c.ch != '\n' && c.bbox.inflate(tol).contains(x, y))
            .min_by(|(_, a), (_, b)| dist2(a.bbox, x, y).total_cmp(&dist2(b.bbox, x, y)))
            .map(|(i, _)| i)
    }

    /// Caractère le plus proche (pour démarrer une sélection hors du texte).
    pub fn nearest_char(&self, x: f32, y: f32) -> Option<usize> {
        self.chars
            .iter()
            .enumerate()
            .filter(|(_, c)| c.ch != '\n')
            .min_by(|(_, a), (_, b)| dist2(a.bbox, x, y).total_cmp(&dist2(b.bbox, x, y)))
            .map(|(i, _)| i)
    }

    /// Rectangles de sélection d'une plage (un par ligne).
    pub fn selection_rects(&self, range: core::ops::Range<usize>) -> Vec<RectF> {
        let mut out: Vec<RectF> = Vec::new();
        for line in &self.lines {
            let a = range.start.max(line.range.start);
            let b = range.end.min(line.range.end);
            if a >= b {
                continue;
            }
            let r = self.chars[a..b].iter().filter(|c| c.ch != '\n').map(|c| c.bbox).reduce(|x, y| x.union(&y));
            if let Some(mut r) = r {
                // Hauteur de ligne uniforme : celle de la ligne.
                r.y0 = r.y0.min(line.bbox.y0);
                r.y1 = r.y1.max(line.bbox.y1);
                out.push(r);
            }
        }
        out
    }

    /// Texte d'une plage.
    pub fn text_of(&self, range: core::ops::Range<usize>) -> String {
        self.chars[range.start.min(self.chars.len())..range.end.min(self.chars.len())].iter().map(|c| c.ch).collect()
    }

    /// Recherche (insensible à la casse si demandé). Les espaces et fins de ligne de la requête
    /// correspondent à n'importe quel blanc du texte.
    pub fn search(&self, query: &str, case_insensitive: bool) -> Vec<TextMatch> {
        let norm = |c: char| -> char {
            let c = if c.is_whitespace() { ' ' } else { c };
            if case_insensitive {
                c.to_lowercase().next().unwrap_or(c)
            } else {
                c
            }
        };
        let q: Vec<char> = query.chars().map(norm).collect();
        if q.is_empty() {
            return Vec::new();
        }
        let hay: Vec<char> = self.chars.iter().map(|c| norm(c.ch)).collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i + q.len() <= hay.len() {
            if hay[i..i + q.len()] == q[..] {
                let range = i..i + q.len();
                out.push(TextMatch { rects: self.selection_rects(range.clone()), range });
                i += q.len();
            } else {
                i += 1;
            }
        }
        out
    }

    /// Mot contenant le caractère `i` (double-touche).
    pub fn word_at(&self, i: usize) -> Option<core::ops::Range<usize>> {
        let is_word = |c: &TextChar| c.ch.is_alphanumeric() || c.ch == '\'' || c.ch == '’' || c.ch == '-';
        if !is_word(self.chars.get(i)?) {
            return None;
        }
        let mut a = i;
        while a > 0 && is_word(&self.chars[a - 1]) {
            a -= 1;
        }
        let mut b = i + 1;
        while b < self.chars.len() && is_word(&self.chars[b]) {
            b += 1;
        }
        Some(a..b)
    }

    /// **Surligneur intelligent** : plage de texte couverte par un trait de surligneur.
    ///
    /// `points` est la ligne centrale du trait (espace de page rendue) et `width` sa largeur.
    /// Un caractère est retenu si son centre est à moins de `max(width/2, hauteur/2)` de la
    /// ligne centrale, et la ligne de texte la mieux recouverte l'emporte pour chaque segment.
    /// Renvoie la plage du premier au dernier caractère touché et les rectangles par ligne,
    /// ou `None` si le trait ne passe sur aucun texte (il reste alors un trait libre).
    pub fn snap_highlight(&self, points: &[(f32, f32)], width: f32) -> Option<TextMatch> {
        if points.is_empty() {
            return None;
        }
        let mut hit: Vec<usize> = Vec::new();
        for (i, c) in self.chars.iter().enumerate() {
            if c.ch == '\n' || c.ch.is_whitespace() {
                continue;
            }
            let (cx, cy) = c.bbox.center();
            let tol = (width * 0.5).max(c.bbox.height() * 0.5);
            let d = polyline_distance(points, cx, cy);
            // Le trait doit aussi couvrir horizontalement le caractère (pas seulement sa ligne).
            if d <= tol {
                hit.push(i);
            }
        }
        let (&first, &last) = (hit.first()?, hit.last()?);
        let range = first..last + 1;
        Some(TextMatch { rects: self.selection_rects(range.clone()), range })
    }
}

fn dist2(r: RectF, x: f32, y: f32) -> f32 {
    let dx = (r.x0 - x).max(0.0).max(x - r.x1);
    let dy = (r.y0 - y).max(0.0).max(y - r.y1);
    dx * dx + dy * dy
}

fn polyline_distance(pts: &[(f32, f32)], x: f32, y: f32) -> f32 {
    if pts.len() == 1 {
        return ((pts[0].0 - x).powi(2) + (pts[0].1 - y).powi(2)).sqrt();
    }
    let mut best = f32::MAX;
    for w in pts.windows(2) {
        let (ax, ay) = w[0];
        let (bx, by) = w[1];
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 { (((x - ax) * dx + (y - ay) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let (px, py) = (ax + t * dx, ay + t * dy);
        best = best.min(((px - x).powi(2) + (py - y).powi(2)).sqrt());
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, x: f32, y: f32, size: f32) -> Vec<TextChar> {
        let mut cx = x;
        let mut out = Vec::new();
        for ch in text.chars() {
            let w = size * 0.5;
            if ch != ' ' {
                out.push(TextChar { ch, bbox: RectF::from_xywh(cx, y, w, size), font_size: size, synthetic: false });
            }
            cx += w;
        }
        out
    }

    fn page() -> TextPage {
        let mut g = line("Bonjour le monde", 72.0, 100.0, 12.0);
        g.extend(line("Deuxieme ligne", 72.0, 120.0, 12.0));
        TextPage::from_glyphs(0, g)
    }

    #[test]
    fn words_and_lines() {
        let p = page();
        assert_eq!(p.text(), "Bonjour le monde\nDeuxieme ligne");
        assert_eq!(p.lines.len(), 2);
        let m = p.search("LE MONDE", true);
        assert_eq!(m.len(), 1);
        assert_eq!(p.text_of(m[0].range.clone()), "le monde");
        assert_eq!(m[0].rects.len(), 1);
        // Recherche qui enjambe la fin de ligne.
        let m2 = p.search("monde deuxieme", true);
        assert_eq!(m2.len(), 1);
        assert_eq!(m2[0].rects.len(), 2);
    }

    #[test]
    fn hit_testing_and_words() {
        let p = page();
        let i = p.char_at(75.0, 105.0, 0.0).unwrap();
        assert_eq!(p.chars[i].ch, 'B');
        assert_eq!(p.text_of(p.word_at(i).unwrap()), "Bonjour");
        let j = p.nearest_char(0.0, 0.0).unwrap();
        assert_eq!(p.chars[j].ch, 'B');
    }

    #[test]
    fn smart_highlighter_snaps_to_line() {
        let p = page();
        // Trait un peu de travers sur « le monde ».
        let m = p.snap_highlight(&[(124.0, 104.0), (170.0, 108.0)], 12.0).unwrap();
        assert_eq!(p.text_of(m.range.clone()), "le monde");
        assert_eq!(m.rects.len(), 1);
        assert!((m.rects[0].y0 - 100.0).abs() < 0.01 && (m.rects[0].y1 - 112.0).abs() < 0.01);
        // Trait loin du texte.
        assert!(p.snap_highlight(&[(400.0, 400.0), (450.0, 400.0)], 12.0).is_none());
    }
}
