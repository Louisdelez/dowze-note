//! **Encre manuscrite de test** générée à partir de polices du système (fonction `synth`).
//!
//! Pas de jeu de données d'écriture sous licence libre utilisable ici (IAM : recherche non
//! commerciale ; ce banc n'en utilise aucun) : on fabrique de l'encre « en ligne » à partir des
//! glyphes de polices installées (Bradley Hand, Noteworthy, Chalkboard… sur macOS ; elles ne
//! sont ni copiées ni distribuées, seulement lues pour produire des tracés de test) :
//!
//! 1. contour du glyphe (skrifa) rempli à 96 px/em (tiny-skia) ;
//! 2. **squelette** (amincissement de Zhang–Suen) puis suivi en polylignes (une ligne centrale
//!    par branche : c'est un tracé de stylo, pas un contour) ; ergots courts retirés ;
//! 3. **gigue** : inclinaison de l'écriture, ondulation de la ligne de base, échelle et décalage
//!    par lettre, bruit lissé sur chaque point, espaces entre mots variables ;
//! 4. horodatage à ~240 Hz et ordre des traits gauche → droite (comme un stylet).
//!
//! Le même module rend du texte imprimé en image (OCR) et des formules simples.

use std::collections::HashMap;

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

use crate::ink::{InkPoint, InkStroke};
use crate::raster::GrayImage;
use nb_ink::synth::Rng;
use nb_model::ids::{EntityId, SiteId};

const EM_PX: f32 = 96.0;

struct PathPen(tiny_skia::PathBuilder, f32, f32);

impl OutlinePen for PathPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x + self.1, self.2 - y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x + self.1, self.2 - y);
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to(cx + self.1, self.2 - cy, x + self.1, self.2 - y);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.cubic_to(a + self.1, self.2 - b, c + self.1, self.2 - d, x + self.1, self.2 - y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

/// Police chargée (fichier `.ttf`/`.ttc`, indice dans la collection).
pub struct SynthFont {
    data: Vec<u8>,
    index: u32,
    pub name: String,
    cache: HashMap<char, Glyph>,
}

/// Glyphe squelettisé, en unités d'em (y vers le bas, ligne de base à 0).
#[derive(Clone, Debug, Default)]
struct Glyph {
    strokes: Vec<Vec<(f32, f32)>>,
    advance: f32,
}

impl SynthFont {
    pub fn load(path: &str, index: u32) -> Option<Self> {
        let data = std::fs::read(path).ok()?;
        FontRef::from_index(&data, index).ok()?;
        let name = std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        Some(SynthFont { data, index, name, cache: HashMap::new() })
    }

    /// Vrai si tous les caractères (hors espaces) ont un glyphe.
    pub fn covers(&self, text: &str) -> bool {
        let Ok(f) = FontRef::from_index(&self.data, self.index) else { return false };
        let cmap = f.charmap();
        text.chars().filter(|c| !c.is_whitespace()).all(|c| cmap.map(c).is_some())
    }

    fn glyph(&mut self, c: char) -> Glyph {
        if let Some(g) = self.cache.get(&c) {
            return g.clone();
        }
        let g = self.make_glyph(c).unwrap_or_default();
        self.cache.insert(c, g.clone());
        g
    }

    fn make_glyph(&self, c: char) -> Option<Glyph> {
        let f = FontRef::from_index(&self.data, self.index).ok()?;
        let gid = f.charmap().map(c)?;
        let advance = f.glyph_metrics(Size::new(EM_PX), LocationRef::default()).advance_width(gid).unwrap_or(EM_PX * 0.5) / EM_PX;
        let outline = f.outline_glyphs().get(gid)?;
        let (w, h) = ((EM_PX * 2.0) as u32, (EM_PX * 1.6) as u32);
        let (ox, base) = (EM_PX * 0.3, EM_PX * 1.15);
        let mut pen = PathPen(tiny_skia::PathBuilder::new(), ox, base);
        outline.draw(DrawSettings::unhinted(Size::new(EM_PX), LocationRef::default()), &mut pen).ok()?;
        let Some(path) = pen.0.finish() else {
            return Some(Glyph { strokes: Vec::new(), advance });
        };
        let mut pm = tiny_skia::Pixmap::new(w, h)?;
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(0, 0, 0, 255);
        pm.fill_path(&path, &paint, tiny_skia::FillRule::EvenOdd, tiny_skia::Transform::identity(), None);
        let mut bits: Vec<bool> = pm.pixels().iter().map(|p| p.alpha() > 110).collect();
        thin(&mut bits, w as usize, h as usize);
        let paths = trace(&bits, w as usize, h as usize);
        let strokes = paths
            .into_iter()
            .filter(|p| p.len() >= 3)
            .map(|p| rdp(&p.iter().map(|&(x, y)| ((x as f32 - ox) / EM_PX, (y as f32 - base) / EM_PX)).collect::<Vec<_>>(), 0.006))
            .collect();
        Some(Glyph { strokes, advance })
    }
}

/// Amincissement de Zhang–Suen (squelette 8-connexe).
fn thin(img: &mut [bool], w: usize, h: usize) {
    let at = |img: &[bool], x: isize, y: isize| -> bool { x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && img[y as usize * w + x as usize] };
    loop {
        let mut changed = false;
        for step in 0..2 {
            let mut del = Vec::new();
            for y in 0..h as isize {
                for x in 0..w as isize {
                    if !at(img, x, y) {
                        continue;
                    }
                    let p = [at(img, x, y - 1), at(img, x + 1, y - 1), at(img, x + 1, y), at(img, x + 1, y + 1), at(img, x, y + 1), at(img, x - 1, y + 1), at(img, x - 1, y), at(img, x - 1, y - 1)];
                    let b = p.iter().filter(|v| **v).count();
                    if !(2..=6).contains(&b) {
                        continue;
                    }
                    let a = (0..8).filter(|&i| !p[i] && p[(i + 1) % 8]).count();
                    if a != 1 {
                        continue;
                    }
                    let (c1, c2) = if step == 0 { (p[0] && p[2] && p[4], p[2] && p[4] && p[6]) } else { (p[0] && p[2] && p[6], p[0] && p[4] && p[6]) };
                    if !c1 && !c2 {
                        del.push(y as usize * w + x as usize);
                    }
                }
            }
            if !del.is_empty() {
                changed = true;
                for i in del {
                    img[i] = false;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// Suit le squelette en polylignes (pixels) : marche gloutonne depuis les extrémités (pixels
/// qui ont le moins de voisins), voisins 4-connexes d'abord ; une branche qui part d'un pixel
/// déjà suivi (jonction) commence sur ce pixel, sans trou ; les morceaux bout à bout sont
/// recollés.
fn trace(img: &[bool], w: usize, h: usize) -> Vec<Vec<(usize, usize)>> {
    let on = |x: isize, y: isize| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && img[y as usize * w + x as usize];
    const N4: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    const N8: [(isize, isize); 4] = [(1, -1), (1, 1), (-1, 1), (-1, -1)];
    let nbrs = |x: usize, y: usize| -> Vec<(usize, usize)> {
        N4.iter().chain(N8.iter()).filter_map(|&(dx, dy)| {
            let (nx, ny) = (x as isize + dx, y as isize + dy);
            on(nx, ny).then_some((nx as usize, ny as usize))
        }).collect()
    };
    let mut visited = vec![false; w * h];
    let mut pixels: Vec<(usize, usize, usize)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if img[y * w + x] {
                pixels.push((nbrs(x, y).len(), x, y));
            }
        }
    }
    pixels.sort();
    let mut paths: Vec<Vec<(usize, usize)>> = Vec::new();
    loop {
        // Départ : pixel non suivi qui a le moins de voisins non suivis.
        let start = pixels
            .iter()
            .filter(|p| !visited[p.2 * w + p.1])
            .min_by_key(|p| nbrs(p.1, p.2).iter().filter(|q| !visited[q.1 * w + q.0]).count())
            .map(|p| (p.1, p.2));
        let Some(s) = start else { break };
        let mut path = Vec::new();
        // Raccord à un pixel déjà suivi (jonction) pour ne pas laisser de trou.
        if let Some(j) = nbrs(s.0, s.1).into_iter().find(|q| visited[q.1 * w + q.0]) {
            path.push(j);
        }
        let mut cur = s;
        loop {
            visited[cur.1 * w + cur.0] = true;
            path.push(cur);
            let next = nbrs(cur.0, cur.1).into_iter().find(|q| !visited[q.1 * w + q.0]);
            match next {
                Some(q) => cur = q,
                None => {
                    // Fin : boucle fermée ou retour sur une jonction déjà suivie.
                    if let Some(j) = nbrs(cur.0, cur.1).into_iter().find(|q| visited[q.1 * w + q.0] && path.len() > 3 && Some(q) != path.get(path.len() - 2) && *q == path[0]) {
                        path.push(j);
                    }
                    break;
                }
            }
        }
        paths.push(path);
    }
    // Recollage bout à bout (extrémités voisines).
    let adj = |a: (usize, usize), b: (usize, usize)| (a.0 as isize - b.0 as isize).abs() <= 1 && (a.1 as isize - b.1 as isize).abs() <= 1;
    let mut merged = true;
    while merged {
        merged = false;
        'outer: for i in 0..paths.len() {
            for j in 0..paths.len() {
                if i == j {
                    continue;
                }
                let (ie, js) = (*paths[i].last().unwrap_or(&(0, 0)), paths[j][0]);
                if adj(ie, js) || ie == js {
                    let tail = paths.remove(j);
                    let i = if j < i { i - 1 } else { i };
                    paths[i].extend(tail);
                    merged = true;
                    break 'outer;
                }
            }
        }
    }
    let spur = (EM_PX * 0.04) as usize;
    paths.retain(|p| p.len() > spur);
    paths
}

/// Douglas–Peucker.
fn rdp(p: &[(f32, f32)], eps: f32) -> Vec<(f32, f32)> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    if dx.hypot(dy) < eps {
        // Boucle fermée : coupure au point le plus éloigné du départ.
        let far = (1..p.len() - 1).max_by(|&i, &j| (p[i].0 - a.0).hypot(p[i].1 - a.1).total_cmp(&(p[j].0 - a.0).hypot(p[j].1 - a.1))).unwrap_or(1);
        let mut l = rdp(&p[..=far], eps);
        let r = rdp(&p[far..], eps);
        l.pop();
        l.extend(r);
        return l;
    }
    let len = (dx * dx + dy * dy).sqrt().max(1e-9);
    let (mut imax, mut dmax) = (0, 0.0);
    for (i, q) in p.iter().enumerate().take(p.len() - 1).skip(1) {
        let d = ((q.0 - a.0) * dy - (q.1 - a.1) * dx).abs() / len;
        if d > dmax {
            dmax = d;
            imax = i;
        }
    }
    if dmax > eps {
        let mut l = rdp(&p[..=imax], eps);
        let r = rdp(&p[imax..], eps);
        l.pop();
        l.extend(r);
        l
    } else {
        vec![a, b]
    }
}

/// Réglages de la gigue.
#[derive(Clone, Copy, Debug)]
pub struct Jitter {
    /// Inclinaison (cisaillement, radians), tirée dans ±slant autour de `slant_bias`.
    pub slant: f32,
    pub slant_bias: f32,
    /// Ondulation de la ligne de base (× taille).
    pub baseline: f32,
    /// Variation d'échelle par lettre.
    pub scale: f32,
    /// Bruit par point (× taille).
    pub noise: f32,
    /// Espace entre mots (× taille) : [min, max].
    pub word_space: (f32, f32),
    /// Espacement des lettres (× avance).
    pub tracking: f32,
}

impl Default for Jitter {
    fn default() -> Self {
        Jitter { slant: 0.12, slant_bias: 0.08, baseline: 0.04, scale: 0.08, noise: 0.0025, word_space: (0.35, 0.6), tracking: 1.0 }
    }
}

impl Jitter {
    pub fn none() -> Self {
        Jitter { slant: 0.0, slant_bias: 0.0, baseline: 0.0, scale: 0.0, noise: 0.0, word_space: (0.35, 0.35), tracking: 1.0 }
    }
}

/// Vérité terrain d'une ligne : (mot, identifiants de ses traits).
pub type LineTruth = Vec<(String, Vec<EntityId>)>;

/// Générateur.
pub struct Writer {
    pub font: SynthFont,
    pub jitter: Jitter,
    pub rng: Rng,
    next_id: u32,
    pub t: f64,
}

impl Writer {
    pub fn new(font: SynthFont, seed: u32) -> Self {
        Writer { font, jitter: Jitter::default(), rng: Rng::new(seed), next_id: 1, t: 0.0 }
    }

    fn id(&mut self) -> EntityId {
        let id = EntityId::new(SiteId(7), self.next_id);
        self.next_id += 1;
        id
    }

    /// Écrit une ligne de texte : `origin` = début de la ligne de base (pt), `size` = corps (pt).
    /// Renvoie les traits et, par mot, les identifiants des traits (vérité terrain).
    pub fn write_line(&mut self, text: &str, origin: (f32, f32), size: f32) -> (Vec<InkStroke>, LineTruth) {
        let j = self.jitter;
        let slant = j.slant_bias + self.rng.range(-j.slant, j.slant);
        let phase = self.rng.range(0.0, std::f32::consts::TAU);
        let freq = self.rng.range(0.5, 1.5);
        let mut x = origin.0;
        let mut out = Vec::new();
        let mut truth: Vec<(String, Vec<EntityId>)> = Vec::new();
        for (wi, word) in text.split_whitespace().enumerate() {
            if wi > 0 {
                x += size * self.rng.range(j.word_space.0, j.word_space.1);
            }
            let mut ids = Vec::new();
            for c in word.chars() {
                let g = self.font.glyph(c);
                let k = 1.0 + self.rng.range(-j.scale, j.scale);
                let dy = self.rng.range(-0.02, 0.02) * size;
                let base_y = origin.1 + (phase + x / size * 0.35 * freq).sin() * j.baseline * size + dy;
                let mut strokes = g.strokes.clone();
                strokes.sort_by(|a, b| {
                    let (ax, bx) = (a.iter().map(|p| p.0).fold(f32::MAX, f32::min), b.iter().map(|p| p.0).fold(f32::MAX, f32::min));
                    ax.total_cmp(&bx)
                });
                for s in strokes {
                    let id = self.id();
                    let mut pts = Vec::new();
                    // Bruit lissé : marche aléatoire amortie.
                    let (mut nx, mut ny) = (0.0f32, 0.0f32);
                    // Rééchantillonnage ~ tous les 0,02 em (vitesse de stylet régulière).
                    let mut dense = Vec::new();
                    for w2 in s.windows(2) {
                        let (a, b) = (w2[0], w2[1]);
                        let n = (((b.0 - a.0).hypot(b.1 - a.1)) / 0.02).ceil().max(1.0) as usize;
                        for i in 0..n {
                            let t = i as f32 / n as f32;
                            dense.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                        }
                    }
                    if let Some(l) = s.last() {
                        dense.push(*l);
                    }
                    for (gx, gy) in dense {
                        nx = 0.96 * nx + self.rng.range(-1.0, 1.0) * j.noise;
                        ny = 0.96 * ny + self.rng.range(-1.0, 1.0) * j.noise;
                        let (ex, ey) = (gx * k + nx, gy * k + ny);
                        let px = x + (ex - ey * slant) * size;
                        let py = base_y + ey * size;
                        pts.push(InkPoint { x: px, y: py, t: self.t });
                        self.t += 1000.0 / 240.0;
                    }
                    self.t += self.rng.range(60.0, 160.0) as f64;
                    ids.push(id);
                    out.push(InkStroke { id, points: pts, width: size * 0.06 });
                }
                x += g.advance * size * k * j.tracking;
            }
            truth.push((word.to_owned(), ids));
            self.t += self.rng.range(150.0, 400.0) as f64;
        }
        (out, truth)
    }

    /// Écrit plusieurs lignes (interligne `leading` × taille).
    pub fn write_page(&mut self, lines: &[&str], origin: (f32, f32), size: f32, leading: f32) -> (Vec<InkStroke>, Vec<LineTruth>) {
        let mut all = Vec::new();
        let mut truth = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            let x = origin.0 + self.rng.range(-0.15, 0.15) * size;
            let (s, t) = self.write_line(l, (x, origin.1 + i as f32 * leading * size), size);
            all.extend(s);
            truth.push(t);
        }
        (all, truth)
    }
}

/// Texte imprimé rendu en image (OCR) : glyphes remplis, noir sur blanc. `px` = corps en px.
pub fn print_image(font: &SynthFont, lines: &[&str], px: f32, width: u32) -> GrayImage {
    let Ok(f) = FontRef::from_index(&font.data, font.index) else { return GrayImage::white(1, 1) };
    let leading = px * 1.5;
    let h = (lines.len() as f32 * leading + px) as u32 + 20;
    let mut pm = tiny_skia::Pixmap::new(width, h).expect("image");
    pm.fill(tiny_skia::Color::WHITE);
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(20, 20, 20, 255);
    let gm = f.glyph_metrics(Size::new(px), LocationRef::default());
    for (i, l) in lines.iter().enumerate() {
        let mut x = 20.0;
        let base = 10.0 + px + i as f32 * leading;
        for c in l.chars() {
            let Some(gid) = f.charmap().map(c) else { continue };
            if let Some(o) = f.outline_glyphs().get(gid) {
                let mut pen = PathPen(tiny_skia::PathBuilder::new(), x, base);
                if o.draw(DrawSettings::unhinted(Size::new(px), LocationRef::default()), &mut pen).is_ok() {
                    if let Some(p) = pen.0.finish() {
                        pm.fill_path(&p, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
                    }
                }
            }
            x += gm.advance_width(gid).unwrap_or(px * 0.5);
        }
    }
    GrayImage { width, height: h, data: pm.pixels().iter().map(|p| p.demultiply().red()).collect() }
}

/// Polices de test disponibles sur cette machine (chemin, indice, nom court).
pub fn system_fonts() -> Vec<(&'static str, u32)> {
    let candidates: &[(&str, u32)] = &[
        ("/System/Library/Fonts/Supplemental/Bradley Hand Bold.ttf", 0),
        ("/System/Library/Fonts/Noteworthy.ttc", 0),
        ("/System/Library/Fonts/Supplemental/Chalkboard.ttc", 0),
        ("/System/Library/Fonts/MarkerFelt.ttc", 0),
        ("/System/Library/Fonts/Supplemental/ChalkboardSE.ttc", 0),
        ("/System/Library/Fonts/Supplemental/SnellRoundhand.ttc", 0),
    ];
    candidates.iter().copied().filter(|(p, _)| std::path::Path::new(p).exists()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loops_survive_skeleton() {
        let Some((path, idx)) = system_fonts().into_iter().next() else { return };
        let mut f = SynthFont::load(path, idx).unwrap();
        for c in ['o', 'e', 'a', 'l', 'x'] {
            let g = f.glyph(c);
            let ext: Vec<(f32, f32)> = g.strokes.iter().map(|s| {
                let xs = s.iter().map(|p| p.0);
                let w = xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min);
                (w, s.len() as f32)
            }).collect();
            eprintln!("{c}: {} traits {:?}", g.strokes.len(), ext);
            let w = g.strokes.iter().flat_map(|s| s.iter().map(|p| p.0)).fold(f32::MIN, f32::max) - g.strokes.iter().flat_map(|s| s.iter().map(|p| p.0)).fold(f32::MAX, f32::min);
            assert!(w > if c == 'l' { 0.05 } else { 0.2 }, "{c} : largeur {w}");
        }
    }
}
