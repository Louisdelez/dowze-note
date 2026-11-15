//! Image → encre : vectorise une photo ou un scan (écriture, croquis) en traits d'encre réels.
//!
//! Étapes : niveaux de gris (alpha composé sur blanc), seuil d'Otsu (encre sombre sur fond clair,
//! ou l'inverse), suppression des taches, carte des distances (chanfrein 3-4) pour l'épaisseur,
//! squelette de Zhang–Suen (lignes médianes), suivi du squelette en polylignes coupées aux
//! extrémités et aux jonctions, simplification de Ramer–Douglas–Peucker puis lissage de Chaikin,
//! couleur moyenne de l'encre le long de chaque trait. Les traits sont ensuite posés sur la page
//! comme des traits de stylo (largeur fixe), en une seule étape d'annulation.

use nb_ink::{Brush, InkConstants, Rect, Stroke, StrokePoint, Vec2};
use nb_model::ids::EntityId;

/// Réglages.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorizeOptions {
    /// Plus grand côté traité (px) : l'image est réduite au-delà.
    pub max_side: u32,
    /// Encre sombre sur fond clair (sinon l'inverse : craie sur tableau noir).
    pub dark_on_light: bool,
    /// Décalage du seuil d'Otsu (niveaux de gris, négatif = plus strict).
    pub threshold_bias: i32,
    /// Taches de moins de `min_area` pixels ignorées.
    pub min_area: usize,
    /// Traits plus courts (px) ignorés.
    pub min_length: f32,
    /// Tolérance de simplification (px).
    pub tolerance: f32,
    /// Nombre maximal de traits (les plus longs sont gardés).
    pub max_strokes: usize,
}

impl Default for VectorizeOptions {
    fn default() -> Self {
        VectorizeOptions { max_side: 1024, dark_on_light: true, threshold_bias: 0, min_area: 12, min_length: 6.0, tolerance: 0.8, max_strokes: 4000 }
    }
}

/// Trait vectorisé, en pixels de l'image d'origine.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorStroke {
    pub points: Vec<Vec2>,
    /// Épaisseur moyenne (px).
    pub width: f32,
    /// Couleur moyenne de l'encre, `0xRRGGBBAA`.
    pub color: u32,
}

impl VectorStroke {
    /// Longueur (px).
    pub fn length(&self) -> f32 {
        self.points.windows(2).map(|w| w[0].distance(w[1])).sum()
    }
}

/// Vectorise une image encodée (PNG, JPEG, GIF, WebP). Renvoie aussi sa taille (px).
pub fn vectorize_image_bytes(bytes: &[u8], opts: &VectorizeOptions) -> Option<(Vec<VectorStroke>, (u32, u32))> {
    let d = crate::images::decode(bytes, u32::MAX)?;
    Some((vectorize(&d.pixels, d.width, d.height, opts), (d.width, d.height)))
}

/// Vectorise une image RGBA 8 bits (`w × h`).
pub fn vectorize(rgba: &[u8], w: u32, h: u32, opts: &VectorizeOptions) -> Vec<VectorStroke> {
    let (w0, h0) = (w as usize, h as usize);
    if w0 == 0 || h0 == 0 || rgba.len() < w0 * h0 * 4 {
        return Vec::new();
    }
    // Réduction (moyenne par boîte) au-delà de `max_side`.
    let f = ((w.max(h) as f32) / opts.max_side.max(16) as f32).max(1.0);
    let (w, h) = (((w0 as f32) / f).round().max(1.0) as usize, ((h0 as f32) / f).round().max(1.0) as usize);
    let mut gray = vec![0u8; w * h];
    let mut color = vec![[0u8; 3]; w * h];
    for y in 0..h {
        for x in 0..w {
            let (sx0, sy0) = ((x as f32 * f) as usize, (y as f32 * f) as usize);
            let (sx1, sy1) = ((((x + 1) as f32 * f) as usize).clamp(sx0 + 1, w0), (((y + 1) as f32 * f) as usize).clamp(sy0 + 1, h0));
            let (mut acc, mut rgb, mut n) = (0f32, [0f32; 3], 0f32);
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let p = &rgba[(sy * w0 + sx) * 4..][..4];
                    let a = p[3] as f32 / 255.0;
                    let c = [p[0] as f32 * a + 255.0 * (1.0 - a), p[1] as f32 * a + 255.0 * (1.0 - a), p[2] as f32 * a + 255.0 * (1.0 - a)];
                    acc += 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
                    for k in 0..3 {
                        rgb[k] += c[k];
                    }
                    n += 1.0;
                }
            }
            gray[y * w + x] = (acc / n).round() as u8;
            color[y * w + x] = [(rgb[0] / n) as u8, (rgb[1] / n) as u8, (rgb[2] / n) as u8];
        }
    }
    // Seuil d'Otsu.
    let t = (otsu(&gray) as i32 + opts.threshold_bias).clamp(1, 254) as u8;
    let mut ink: Vec<bool> = gray.iter().map(|&g| if opts.dark_on_light { g < t } else { g > t }).collect();
    remove_specks(&mut ink, w, h, opts.min_area);
    let dist = chamfer(&ink, w, h);
    let mut skel = ink.clone();
    zhang_suen(&mut skel, w, h);
    prune_spurs(&mut skel, w, h, &dist);
    let paths = trace(&skel, w, h);
    let mut out: Vec<VectorStroke> = Vec::new();
    for path in paths {
        let pts: Vec<Vec2> = path.iter().map(|&i| nb_ink::vec2((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)).collect();
        let len: f32 = pts.windows(2).map(|p| p[0].distance(p[1])).sum();
        if len * f < opts.min_length {
            continue;
        }
        // Épaisseur : 2 × distance au fond (chanfrein / 3), moyenne le long du squelette.
        let width = path.iter().map(|&i| dist[i] as f32 / 3.0).sum::<f32>() / path.len() as f32 * 2.0 - 1.0;
        let mut rgb = [0f32; 3];
        for &i in &path {
            for k in 0..3 {
                rgb[k] += color[i][k] as f32;
            }
        }
        let n = path.len() as f32;
        let col = ((rgb[0] / n) as u32) << 24 | ((rgb[1] / n) as u32) << 16 | ((rgb[2] / n) as u32) << 8 | 0xff;
        let simplified = chaikin(&rdp(&pts, opts.tolerance / f));
        out.push(VectorStroke { points: simplified.iter().map(|p| nb_ink::vec2(p.x * f, p.y * f)).collect(), width: (width.max(1.0)) * f, color: col });
    }
    out.sort_by(|a, b| b.length().total_cmp(&a.length()));
    out.truncate(opts.max_strokes);
    out
}

/// Pose des traits vectorisés dans `target` (pt de document, proportions de l'image gardées,
/// centrés), sur la page sous le centre de `target`. `color` remplace la couleur détectée.
/// Une seule étape d'annulation. Renvoie les entités créées.
pub fn insert_vectorized(ed: &mut crate::EditorController, strokes: &[VectorStroke], image_size: (u32, u32), target: Rect, color: Option<crate::types::Color>) -> Vec<EntityId> {
    if strokes.is_empty() || ed.pages.is_empty() {
        return Vec::new();
    }
    let (iw, ih) = (image_size.0.max(1) as f32, image_size.1.max(1) as f32);
    let s = (target.width() / iw).min(target.height() / ih);
    let (ox, oy) = (target.min.x + (target.width() - iw * s) * 0.5, target.min.y + (target.height() - ih * s) * 0.5);
    let center = nb_ink::vec2((target.min.x + target.max.x) * 0.5, (target.min.y + target.max.y) * 0.5);
    ed.ensure_page();
    let page = &ed.pages[ed.page_at_doc(center)];
    let (pid, porigin) = (page.id, page.rect.min);
    let c = InkConstants::default();
    let mut payloads = Vec::new();
    for vs in strokes {
        if vs.points.len() < 2 {
            continue;
        }
        let mut brush = Brush::ballpoint(&c);
        brush.width = (vs.width * s).clamp(0.3, 40.0);
        let rgba = color.map(|c| c.0).unwrap_or(vs.color);
        brush.color = nb_ink::Rgba8::rgba((rgba >> 24) as u8, (rgba >> 16) as u8, (rgba >> 8) as u8, 255);
        let pts: Vec<StrokePoint> = vs.points.iter().map(|p| StrokePoint::new(nb_ink::vec2(ox + p.x * s - porigin.x, oy + p.y * s - porigin.y), brush.width)).collect();
        let stroke = Stroke::new(brush, pts);
        payloads.push(nb_ink::model::create_ink(pid, &stroke, None, None, &c));
    }
    ed.close_group();
    let ids = ed.note.commit_group(payloads);
    ed.bump();
    ids
}

// ------------------------------------------------------------------ traitement d'image

/// Seuil d'Otsu (maximise la variance inter-classes).
fn otsu(gray: &[u8]) -> u8 {
    let mut hist = [0u64; 256];
    for &g in gray {
        hist[g as usize] += 1;
    }
    let total = gray.len() as f64;
    let sum: f64 = hist.iter().enumerate().map(|(i, &n)| i as f64 * n as f64).sum();
    let (mut sum_b, mut w_b, mut best, mut t) = (0f64, 0f64, -1f64, 128u8);
    for (i, &n) in hist.iter().enumerate() {
        w_b += n as f64;
        if w_b == 0.0 {
            continue;
        }
        let w_f = total - w_b;
        if w_f == 0.0 {
            break;
        }
        sum_b += i as f64 * n as f64;
        let (m_b, m_f) = (sum_b / w_b, (sum - sum_b) / w_f);
        let between = w_b * w_f * (m_b - m_f).powi(2);
        if between > best {
            best = between;
            t = i as u8;
        }
    }
    t.saturating_add(1)
}

fn neighbours(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = ((i % w) as i64, (i / w) as i64);
    const D: [(i64, i64); 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];
    D.iter().filter_map(move |(dx, dy)| {
        let (nx, ny) = (x + dx, y + dy);
        (nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64).then_some(ny as usize * w + nx as usize)
    })
}

/// Composantes (8-connexité) de moins de `min_area` pixels effacées.
fn remove_specks(ink: &mut [bool], w: usize, h: usize, min_area: usize) {
    let mut seen = vec![false; ink.len()];
    let mut stack = Vec::new();
    let mut comp = Vec::new();
    for s in 0..ink.len() {
        if !ink[s] || seen[s] {
            continue;
        }
        comp.clear();
        stack.push(s);
        seen[s] = true;
        while let Some(i) = stack.pop() {
            comp.push(i);
            for n in neighbours(i, w, h) {
                if ink[n] && !seen[n] {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        if comp.len() < min_area {
            for &i in &comp {
                ink[i] = false;
            }
        }
    }
}

/// Distance au fond (chanfrein 3-4, deux passes).
fn chamfer(ink: &[bool], w: usize, h: usize) -> Vec<u16> {
    const INF: u16 = u16::MAX / 2;
    let mut d: Vec<u16> = ink.iter().map(|&b| if b { INF } else { 0 }).collect();
    let at = |d: &Vec<u16>, x: i64, y: i64| -> u16 { if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 { 0 } else { d[y as usize * w + x as usize] } };
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let i = y as usize * w + x as usize;
            if d[i] == 0 {
                continue;
            }
            let v = [at(&d, x - 1, y) + 3, at(&d, x, y - 1) + 3, at(&d, x - 1, y - 1) + 4, at(&d, x + 1, y - 1) + 4];
            d[i] = d[i].min(*v.iter().min().unwrap_or(&INF));
        }
    }
    for y in (0..h as i64).rev() {
        for x in (0..w as i64).rev() {
            let i = y as usize * w + x as usize;
            if d[i] == 0 {
                continue;
            }
            let v = [at(&d, x + 1, y) + 3, at(&d, x, y + 1) + 3, at(&d, x + 1, y + 1) + 4, at(&d, x - 1, y + 1) + 4];
            d[i] = d[i].min(*v.iter().min().unwrap_or(&INF));
        }
    }
    d
}

/// Amincissement de Zhang–Suen (squelette d'un pixel d'épaisseur).
fn zhang_suen(img: &mut [bool], w: usize, h: usize) {
    if w < 3 || h < 3 {
        return;
    }
    let mut changed = true;
    let mut del = Vec::new();
    while changed {
        changed = false;
        for step in 0..2 {
            del.clear();
            for y in 1..h - 1 {
                for x in 1..w - 1 {
                    let i = y * w + x;
                    if !img[i] {
                        continue;
                    }
                    // P2..P9 dans le sens horaire depuis le haut.
                    let p = [img[i - w], img[i - w + 1], img[i + 1], img[i + w + 1], img[i + w], img[i + w - 1], img[i - 1], img[i - w - 1]];
                    let b = p.iter().filter(|&&v| v).count();
                    if !(2..=6).contains(&b) {
                        continue;
                    }
                    let a = (0..8).filter(|&k| !p[k] && p[(k + 1) % 8]).count();
                    if a != 1 {
                        continue;
                    }
                    let (p2, p4, p6, p8) = (p[0], p[2], p[4], p[6]);
                    let ok = if step == 0 { !(p2 && p4 && p6) && !(p4 && p6 && p8) } else { !(p2 && p4 && p8) && !(p2 && p6 && p8) };
                    if ok {
                        del.push(i);
                    }
                }
            }
            for &i in &del {
                img[i] = false;
            }
            changed |= !del.is_empty();
        }
    }
}

/// Supprime les ergots du squelette (branches courtes d'une extrémité libre à une jonction,
/// laissées aux bouts et aux coins des traits épais), puis recommence tant qu'il en reste.
fn prune_spurs(skel: &mut [bool], w: usize, h: usize, dist: &[u16]) {
    for _ in 0..4 {
        let deg = |skel: &[bool], i: usize| groups(skel, i, w, h);
        let mut removed = false;
        for path in trace(skel, w, h) {
            if path.len() < 2 {
                continue;
            }
            let (a, b) = (path[0], path[path.len() - 1]);
            let (da, db) = (deg(skel, a), deg(skel, b));
            let spur = (da == 1 && db >= 3) || (db == 1 && da >= 3);
            if !spur {
                continue;
            }
            // Épaisseur locale à la jonction : un ergot plus court que le trait est épais.
            let j = if da >= 3 { a } else { b };
            let limit = (dist[j] as f32 / 3.0 * 1.6).max(3.0);
            if (path.len() as f32) <= limit {
                for &i in &path {
                    if i != j {
                        skel[i] = false;
                    }
                }
                removed = true;
            }
        }
        if !removed {
            break;
        }
    }
}

/// Nombre de groupes de voisins (passages 0 → 1 autour du pixel, 8 voisins dans l'ordre) :
/// 0 isolé, 1 extrémité, 2 ligne, 3 ou plus jonction. Contrairement au simple nombre de
/// voisins, un escalier en diagonale compte comme une ligne.
fn groups(skel: &[bool], i: usize, w: usize, h: usize) -> usize {
    let (x, y) = ((i % w) as i64, (i / w) as i64);
    const D: [(i64, i64); 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];
    let on = |k: usize| {
        let (nx, ny) = (x + D[k].0, y + D[k].1);
        nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64 && skel[ny as usize * w + nx as usize]
    };
    let n = (0..8).filter(|&k| !on(k) && on((k + 1) % 8)).count();
    if n == 0 && (0..8).all(on) {
        2
    } else {
        n
    }
}

/// Suit le squelette : polylignes d'une extrémité ou jonction à la suivante, puis boucles.
/// Chaque pixel hors jonction appartient à une seule polyligne.
fn trace(skel: &[bool], w: usize, h: usize) -> Vec<Vec<usize>> {
    let node: Vec<bool> = (0..skel.len()).map(|i| skel[i] && groups(skel, i, w, h) != 2).collect();
    let mut visited = vec![false; skel.len()];
    let mut out = Vec::new();
    let step = |cur: usize, prev: usize, start: usize, visited: &[bool], len: usize| -> Option<usize> {
        neighbours(cur, w, h)
            .filter(|&n| skel[n] && n != prev && (!visited[n] || (n == start && len > 2)))
            .min_by_key(|&n| {
                // 4-voisins d’abord (évite les raccourcis en diagonale).
                let (dx, dy) = ((n % w) as i64 - (cur % w) as i64, (n / w) as i64 - (cur / w) as i64);
                dx.abs() + dy.abs()
            })
    };
    let walk = |start: usize, first: usize, visited: &mut Vec<bool>| -> Vec<usize> {
        let mut path = vec![start, first];
        if !node[first] {
            visited[first] = true;
        }
        let (mut prev, mut cur) = (start, first);
        while !node[cur] {
            let Some(n) = step(cur, prev, start, visited, path.len()) else { break };
            path.push(n);
            if n == start {
                break;
            }
            if !node[n] {
                visited[n] = true;
            }
            prev = cur;
            cur = n;
        }
        path
    };
    for i in 0..skel.len() {
        if !node[i] {
            continue;
        }
        let ns: Vec<usize> = neighbours(i, w, h).filter(|&n| skel[n]).collect();
        if ns.is_empty() {
            out.push(vec![i]);
            continue;
        }
        for n in ns {
            // Deux jonctions voisines : un seul segment.
            if node[n] {
                if n > i {
                    out.push(vec![i, n]);
                }
                continue;
            }
            if !visited[n] {
                out.push(walk(i, n, &mut visited));
            }
        }
    }
    // Boucles fermées (aucune extrémité ni jonction).
    for i in 0..skel.len() {
        if skel[i] && !node[i] && !visited[i] {
            visited[i] = true;
            if let Some(n) = neighbours(i, w, h).find(|&n| skel[n] && !visited[n]) {
                out.push(walk(i, n, &mut visited));
            }
        }
    }
    out
}

/// Ramer–Douglas–Peucker.
fn rdp(pts: &[Vec2], eps: f32) -> Vec<Vec2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    let ab = b - a;
    let len = ab.length().max(1e-6);
    let (mut idx, mut dmax) = (0, 0f32);
    for (i, p) in pts.iter().enumerate().take(pts.len() - 1).skip(1) {
        let d = if a.distance(b) < 1e-6 { p.distance(a) } else { ((*p - a).x * ab.y - (*p - a).y * ab.x).abs() / len };
        if d > dmax {
            dmax = d;
            idx = i;
        }
    }
    if dmax > eps {
        let mut l = rdp(&pts[..=idx], eps);
        let r = rdp(&pts[idx..], eps);
        l.pop();
        l.extend(r);
        l
    } else {
        vec![a, b]
    }
}

/// Un passage de Chaikin (extrémités conservées).
fn chaikin(pts: &[Vec2]) -> Vec<Vec2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    let mut out = vec![pts[0]];
    for w in pts.windows(2) {
        out.push(w[0].lerp(w[1], 0.25));
        out.push(w[0].lerp(w[1], 0.75));
    }
    out.push(pts[pts.len() - 1]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Image blanche avec un trait horizontal épais (6 px) et un cercle (rayon 30, 4 px).
    fn synthetic() -> (Vec<u8>, u32, u32) {
        let (w, h) = (200u32, 120u32);
        let mut px = vec![255u8; (w * h * 4) as usize];
        let mut set = |x: i32, y: i32| {
            if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                let i = ((y as u32 * w + x as u32) * 4) as usize;
                px[i..i + 3].copy_from_slice(&[20, 30, 160]);
            }
        };
        for x in 20..100 {
            for y in 27..33 {
                set(x, y);
            }
        }
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let d = (((x - 150) * (x - 150) + (y - 70) * (y - 70)) as f32).sqrt();
                if (d - 30.0).abs() <= 2.0 {
                    set(x, y);
                }
            }
        }
        (px, w, h)
    }

    #[test]
    fn line_and_circle_become_two_centre_line_strokes() {
        let (px, w, h) = synthetic();
        let strokes = vectorize(&px, w, h, &VectorizeOptions::default());
        assert!(!strokes.is_empty() && strokes.len() <= 4, "{} traits : {:?}", strokes.len(), strokes.iter().map(|s| (s.length(), s.points.first(), s.points.last())).collect::<Vec<_>>());
        // Le cercle : le plus long (≈ 2π·30 ≈ 188 px), centré en (150, 70).
        let circle = &strokes[0];
        assert!((circle.length() - 188.0).abs() < 25.0, "longueur {}", circle.length());
        let c = circle.points.iter().fold(Vec2::ZERO, |a, p| a + *p) * (1.0 / circle.points.len() as f32);
        assert!(c.distance(nb_ink::vec2(150.0, 70.0)) < 6.0, "centre {c:?}");
        // Le trait : ≈ 80 px de long sur la ligne médiane y = 30, épaisseur ≈ 6.
        let line = strokes.iter().find(|s| s.points.iter().all(|p| p.x < 110.0)).expect("trait horizontal");
        assert!((line.length() - 75.0).abs() < 12.0, "longueur {}", line.length());
        assert!(line.points.iter().all(|p| (p.y - 30.0).abs() < 2.0));
        assert!((line.width - 6.0).abs() < 2.5, "épaisseur {}", line.width);
        // Couleur bleue de l'encre.
        assert!(line.color >> 8 & 0xff > 120 && line.color >> 24 < 60, "{:08x}", line.color);
    }

    #[test]
    fn specks_are_dropped_and_options_respected() {
        let (w, h) = (64u32, 64u32);
        let mut px = vec![255u8; (w * h * 4) as usize];
        for (x, y) in [(10, 10), (11, 10), (40, 50)] {
            let i = ((y * w + x) * 4) as usize;
            px[i..i + 3].copy_from_slice(&[0, 0, 0]);
        }
        assert!(vectorize(&px, w, h, &VectorizeOptions::default()).is_empty());
        let (px, w, h) = synthetic();
        let one = vectorize(&px, w, h, &VectorizeOptions { max_strokes: 1, ..Default::default() });
        assert_eq!(one.len(), 1);
        // Réduction : mêmes traits, en pixels d'origine.
        let small = vectorize(&px, w, h, &VectorizeOptions { max_side: 100, ..Default::default() });
        assert!((small[0].length() - 188.0).abs() < 30.0, "{}", small[0].length());
    }

    #[test]
    fn insertion_creates_ink_in_one_undo_step() {
        let (px, w, h) = synthetic();
        let strokes = vectorize(&px, w, h, &VectorizeOptions::default());
        let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(6));
        ed.resize(800.0, 1000.0);
        let page = ed.pages[0].rect;
        let target = Rect::new(page.min.x + 100.0, page.min.y + 100.0, page.min.x + 300.0, page.min.y + 220.0);
        let ids = insert_vectorized(&mut ed, &strokes, (w, h), target, None);
        assert_eq!(ids.len(), strokes.len());
        let inks = |ed: &crate::EditorController| ed.note.state().live_entities().filter(|e| matches!(e.body, nb_model::entities::EntityBody::Ink(_))).count();
        assert_eq!(inks(&ed), strokes.len());
        // Placés dans la cible.
        let e = ed.note.state().live_entity(ids[0]).unwrap();
        let o = e.placement.as_ref().unwrap().origin.value;
        assert!(o.x >= 90.0 && o.x <= 310.0 && o.y >= 90.0 && o.y <= 230.0, "{o:?}");
        ed.undo();
        assert_eq!(inks(&ed), 0);
    }
}
