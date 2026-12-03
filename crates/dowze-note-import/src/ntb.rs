//! Import Notability `.ntb` (format natif récent), implémenté d'après
//! `docs/FORMATS_NOTABILITY.md` (§5).
//!
//! Le `.ntb` est un ZIP plat : `noteBundle` est un tampon FlatBuffers (sans
//! identifiant de fichier) qui contient un **journal d'événements** à rejouer
//! dans l'ordre : création de pages, traits d'encre, formes, blocs (images,
//! boîtes de texte, post-it), insertions de texte de type CRDT, puis
//! masquages et déplacements. Les coordonnées sont locales à chaque page.
//!
//! Le lecteur FlatBuffers est écrit à la main (pas de `flatc`) et contrôle les
//! bornes à chaque lecture : un fichier corrompu donne des champs absents,
//! jamais une lecture hors du tampon.

use crate::notability::{
    base_title, ellipse_pts, FlowParams, f16_to_f32, layer_of, layout_flow_text, make_stroke, nearest_paper_color, page_geometry,
    quad_to_cubic, sample_cubic, text_box, width_multiplier, Band, Bands, CharStyle, Package, PaperLook, PdfCache, Placed,
    RawPt, RawStroke,
};
use crate::{ImportError, Result};
use dowze_note_core::{Asset, Color, Element, ImageEl, InkKind, Note, PageBackground, Paper, PaperStyle, Rect, ShapeKind};
use std::collections::{BTreeMap, HashMap, HashSet};

// ===========================================================================
// Lecteur FlatBuffers minimal
// ===========================================================================

fn rd<const N: usize>(b: &[u8], p: usize) -> Option<[u8; N]> {
    b.get(p..p.checked_add(N)?)?.try_into().ok()
}
fn u16_at(b: &[u8], p: usize) -> Option<u16> {
    rd::<2>(b, p).map(u16::from_le_bytes)
}
fn u32_at(b: &[u8], p: usize) -> Option<u32> {
    rd::<4>(b, p).map(u32::from_le_bytes)
}
fn f32_at(b: &[u8], p: usize) -> Option<f32> {
    rd::<4>(b, p).map(f32::from_le_bytes)
}

/// Table FlatBuffers : position, vtable et taille de la vtable.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Table<'a> {
    buf: &'a [u8],
    pos: usize,
    vt: usize,
    vt_len: usize,
}

impl<'a> Table<'a> {
    /// Table à la position `pos` (`i32` à `pos` : `vtable = pos − i32`).
    pub fn at(buf: &'a [u8], pos: usize) -> Option<Self> {
        let soff = rd::<4>(buf, pos).map(i32::from_le_bytes)?;
        let vt = pos as i64 - soff as i64;
        if vt < 0 {
            return None;
        }
        let vt = vt as usize;
        let vt_len = u16_at(buf, vt)? as usize;
        if vt_len < 4 || vt.checked_add(vt_len)? > buf.len() {
            return None;
        }
        Some(Self { buf, pos, vt, vt_len })
    }
    /// Table racine : `u32` à l'offset 0.
    pub fn root(buf: &'a [u8]) -> Option<Self> {
        Self::at(buf, u32_at(buf, 0)? as usize)
    }
    /// Position absolue du champ `k` (`None` = absent).
    pub fn field(&self, k: usize) -> Option<usize> {
        let o = 4 + 2 * k;
        if o + 2 > self.vt_len {
            return None;
        }
        let off = u16_at(self.buf, self.vt + o)? as usize;
        if off == 0 {
            return None;
        }
        Some(self.pos + off)
    }
    pub fn u8(&self, k: usize) -> Option<u8> {
        self.buf.get(self.field(k)?).copied()
    }
    #[allow(dead_code)]
    pub fn u16(&self, k: usize) -> Option<u16> {
        u16_at(self.buf, self.field(k)?)
    }
    pub fn u32(&self, k: usize) -> Option<u32> {
        u32_at(self.buf, self.field(k)?)
    }
    pub fn u64(&self, k: usize) -> Option<u64> {
        rd::<8>(self.buf, self.field(k)?).map(u64::from_le_bytes)
    }
    pub fn f32(&self, k: usize) -> Option<f32> {
        f32_at(self.buf, self.field(k)?).filter(|v| v.is_finite())
    }
    /// Struct en ligne de `n` octets.
    pub fn bytes(&self, k: usize, n: usize) -> Option<&'a [u8]> {
        let p = self.field(k)?;
        self.buf.get(p..p.checked_add(n)?)
    }
    pub fn vec2(&self, k: usize) -> Option<(f32, f32)> {
        let b = self.bytes(k, 8)?;
        let (x, y) = (f32_at(b, 0)?, f32_at(b, 4)?);
        (x.is_finite() && y.is_finite()).then_some((x, y))
    }
    /// Trois `u32` (EntityRef + index, PageRef, TextPos).
    pub fn u32x3(&self, k: usize) -> Option<[u32; 3]> {
        let b = self.bytes(k, 12)?;
        Some([u32_at(b, 0)?, u32_at(b, 4)?, u32_at(b, 8)?])
    }
    pub fn entity(&self, k: usize) -> Option<(u32, u32)> {
        let b = self.bytes(k, 8)?;
        Some((u32_at(b, 0)?, u32_at(b, 4)?))
    }
    /// Cible d'un champ référence (`pos + u32(pos)`).
    fn target(&self, k: usize) -> Option<usize> {
        let p = self.field(k)?;
        p.checked_add(u32_at(self.buf, p)? as usize)
    }
    pub fn table(&self, k: usize) -> Option<Table<'a>> {
        Table::at(self.buf, self.target(k)?)
    }
    /// Vecteur : (début des éléments, nombre d'éléments).
    fn vector(&self, k: usize) -> Option<(usize, usize)> {
        let t = self.target(k)?;
        let n = u32_at(self.buf, t)? as usize;
        Some((t + 4, n))
    }
    pub fn byte_vec(&self, k: usize) -> Option<&'a [u8]> {
        let (s, n) = self.vector(k)?;
        self.buf.get(s..s.checked_add(n)?)
    }
    pub fn string(&self, k: usize) -> Option<String> {
        self.byte_vec(k).map(|b| String::from_utf8_lossy(b).into_owned())
    }
    /// Vecteur de structs en ligne de `size` octets.
    pub fn structs(&self, k: usize, size: usize) -> Vec<&'a [u8]> {
        let Some((s, n)) = self.vector(k) else { return Vec::new() };
        let n = n.min(self.buf.len() / size.max(1));
        (0..n).filter_map(|i| self.buf.get(s + i * size..s + (i + 1) * size)).collect()
    }
    /// Vecteur de tables.
    pub fn tables(&self, k: usize) -> Vec<Table<'a>> {
        let Some((s, n)) = self.vector(k) else { return Vec::new() };
        let n = n.min(self.buf.len() / 4);
        (0..n)
            .filter_map(|i| {
                let e = s + 4 * i;
                Table::at(self.buf, e.checked_add(u32_at(self.buf, e)? as usize)?)
            })
            .collect()
    }
}

fn color_of(b: &[u8]) -> Color {
    Color::rgba(b[0], b[1], b[2], b[3])
}

// ===========================================================================
// Chemins d'encre (§5.8)
// ===========================================================================

/// Décode un chemin d'encre `.ntb` en sous-chemins échantillonnés, en
/// coordonnées **locales** (relatives à l'origine, avant rotation et échelle).
/// Chaque moveTo commence un nouveau sous-chemin (gommage partiel).
/// Renvoie aussi `true` si la longueur consommée correspond exactement.
pub(crate) fn decode_path(d: &[u8], kind: InkKind) -> Option<(Vec<Vec<RawPt>>, bool)> {
    let prec = *d.first()?;
    let count = u16_at(d, 1)? as usize;
    let sz = if prec == 0 { 2 } else { 4 };
    let scalar = |p: usize| -> Option<f32> {
        if prec == 0 {
            u16_at(d, p).map(f16_to_f32)
        } else {
            f32_at(d, p)
        }
    };
    let mut c = 3usize;
    let mut out: Vec<Vec<RawPt>> = Vec::new();
    let mut cur: Vec<RawPt> = Vec::new();
    for _ in 0..count {
        let cmd = *d.get(c)?;
        c += 1;
        let k = match cmd {
            0 | 4 => 6,
            1 | 5 => 4,
            2 | 3 | 6 | 7 => 2,
            _ => return None,
        };
        let mut v = [0f32; 6];
        for (j, slot) in v.iter_mut().enumerate().take(k) {
            *slot = scalar(c + j * sz)?;
        }
        c += k * sz;
        let m = if cmd < 4 {
            let force = f16_to_f32(u16_at(d, c)?);
            let frac = f16_to_f32(u16_at(d, c + 2)?);
            d.get(c + 5)?;
            c += 6;
            width_multiplier(kind, force, frac)
        } else {
            1.0
        };
        let last = cur.last().copied().unwrap_or(RawPt::new(0.0, 0.0, m));
        match cmd {
            3 | 7 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                cur.push(RawPt::new(v[0], v[1], m));
            }
            0 | 4 => {
                if cur.is_empty() {
                    cur.push(last);
                }
                sample_cubic(&mut cur, last, (v[0], v[1]), (v[2], v[3]), RawPt::new(v[4], v[5], m));
            }
            1 | 5 => {
                if cur.is_empty() {
                    cur.push(last);
                }
                let (a, b) = quad_to_cubic((last.x, last.y), (v[0], v[1]), (v[2], v[3]));
                sample_cubic(&mut cur, last, a, b, RawPt::new(v[2], v[3], m));
            }
            _ => {
                if cur.is_empty() {
                    cur.push(last);
                }
                cur.push(RawPt::new(v[0], v[1], m));
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    Some((out, c == d.len()))
}

// ===========================================================================
// Modèle rejoué
// ===========================================================================

type Key = (u32, u32);

#[derive(Debug, Clone)]
struct Placement {
    page: [u32; 3],
    origin: (f32, f32),
    rot: f32,
    scale: (f32, f32),
    z: f64,
}

#[derive(Debug, Clone)]
enum Body {
    Ink { kind: InkKind, shape: Option<ShapeKind>, dashed: bool, color: Color, width: f32, paths: Vec<Vec<RawPt>> },
    Image { hash: String, name: String, size: (f32, f32) },
    Block { size: (f32, f32), paper: Option<Color> },
}

#[derive(Debug, Clone)]
struct Entity {
    key: Key,
    place: Placement,
    body: Body,
    hidden: bool,
    created: i64,
}

/// Fond de page décodé (`PageBackground`).
#[derive(Debug, Clone, Default)]
struct Background {
    size: Option<(f32, f32)>,
    look: Option<PaperLook>,
    /// (empreinte SHA-512 en hexadécimal, première page source base 0, nombre de pages).
    pdf: Option<(String, u32, u32)>,
}

fn parse_background(t: Table) -> Background {
    let mut bg = Background { size: t.vec2(3).filter(|s| s.0 > 1.0 && s.1 > 1.0), ..Default::default() };
    if let Some(p) = t.table(0) {
        let spacing = p.f32(1).unwrap_or(0.0);
        let color = p.bytes(4, 4).map(color_of).map(nearest_paper_color).unwrap_or(dowze_note_core::PaperColor::White);
        let style = if spacing > 0.0 { PaperStyle::Lined } else { PaperStyle::Blank };
        bg.look = Some(PaperLook { style, color, spacing });
    }
    if let Some(pdf) = t.table(1) {
        if let Some(hash) = pdf.table(0).and_then(|m| m.bytes(0, 64)) {
            bg.pdf = Some((hex(hash), pdf.u32(4).unwrap_or(0), pdf.u32(3).unwrap_or(1).max(1)));
        }
    }
    bg
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[derive(Debug, Clone)]
struct PageSlot {
    key: Key,
    bg: Option<Background>,
    /// Index dans la plage créée par l'événement.
    index: u32,
}

#[derive(Debug, Clone)]
struct TChar {
    id: (u32, u32, u32),
    ch: char,
    style: CharStyle,
}

/// Texte d'un conteneur (corps principal = `None`, boîte = `Some(clé)`).
#[derive(Default)]
struct TextStore {
    containers: HashMap<Option<Key>, Vec<TChar>>,
}

impl TextStore {
    fn insert(&mut self, container: Option<Key>, anchor: Option<[u32; 3]>, op: Key, text: &str, default: &CharStyle) {
        let list = self.containers.entry(container).or_default();
        let pos = match anchor {
            None => 0,
            Some(a) => list.iter().position(|c| c.id == (a[0], a[1], a[2])).map(|i| i + 1).unwrap_or(list.len()),
        };
        let style = if pos > 0 { list[pos - 1].style.clone() } else { list.first().map(|c| c.style.clone()).unwrap_or_else(|| default.clone()) };
        let mut off = 0u32;
        let new: Vec<TChar> = text
            .chars()
            .map(|ch| {
                let c = TChar { id: (op.0, op.1, off), ch, style: style.clone() };
                off += ch.len_utf16() as u32;
                c
            })
            .collect();
        list.splice(pos..pos, new);
    }
    /// Index d'une borne `Boundary` (16 octets).
    fn boundary(list: &[TChar], b: &[u8]) -> Option<usize> {
        let (actor, ev, off, ty) = (u32_at(b, 0)?, u32_at(b, 4)?, u32_at(b, 8)?, *b.get(12)?);
        match ty {
            2 => Some(0),
            3 => Some(list.len()),
            _ => list.iter().position(|c| c.id == (actor, ev, off)),
        }
    }
}

/// État du rejeu.
struct Replay {
    entities: Vec<Entity>,
    index: HashMap<Key, usize>,
    pages: Vec<PageSlot>,
    default_bg: Background,
    default_style: CharStyle,
    text: TextStore,
    title: Option<String>,
    unknown: BTreeMap<u8, usize>,
    warnings: Vec<String>,
}

impl Replay {
    fn new() -> Self {
        Self {
            entities: Vec::new(),
            index: HashMap::new(),
            pages: Vec::new(),
            default_bg: Background::default(),
            default_style: CharStyle::default(),
            text: TextStore::default(),
            title: None,
            unknown: BTreeMap::new(),
            warnings: Vec::new(),
        }
    }

    fn add(&mut self, e: Entity) {
        self.index.insert(e.key, self.entities.len());
        self.entities.push(e);
    }

    fn with_entity(&mut self, key: Key, f: impl FnOnce(&mut Entity)) {
        if let Some(&i) = self.index.get(&key) {
            f(&mut self.entities[i]);
        }
    }

    fn op(&mut self, key: Key, ts: i64, ty: u8, p: Table) {
        match ty {
            1 => {
                // SetMetadata : le dernier gagne.
                if let Some(bg) = p.table(1).and_then(|s| s.table(0)) {
                    let bg = parse_background(bg);
                    if bg.size.is_some() || bg.look.is_some() || bg.pdf.is_some() {
                        self.default_bg = bg;
                    }
                }
                if let Some(f) = p.string(4).filter(|s| !s.is_empty()) {
                    self.default_style.set_font_name(&f);
                }
                if let Some(s) = p.f32(5).filter(|s| *s > 1.0) {
                    self.default_style.size = s;
                }
                if let Some(t) = p.table(0).and_then(|s| s.string(0)).filter(|s| !s.trim().is_empty()) {
                    self.title = Some(t);
                }
            }
            3 => {
                let n = p.u32(2).unwrap_or(1).clamp(1, 10_000);
                let bg = p.table(1).map(parse_background);
                let block: Vec<PageSlot> = (0..n).map(|i| PageSlot { key, bg: bg.clone(), index: i }).collect();
                let anchor = p.u32x3(0);
                // Ancre de type `TextPos` : (acteur, id du CreatePage, index dans
                // la plage) = insérer **après** cette page. Si l'index ne
                // désigne aucune page de la plage, après la dernière page de
                // cet événement. (La spécification évoque aussi un « côté »
                // 0/1 ; l'exemple 16.10 n'est cohérent qu'avec l'index.)
                let at = anchor.and_then(|[_, r, idx]| {
                    let exact = self.pages.iter().position(|s| s.key.1 == r && s.index == idx);
                    let last = self.pages.iter().rposition(|s| s.key.1 == r)?;
                    Some(exact.unwrap_or(last) + 1)
                });
                let at = at.unwrap_or(self.pages.len());
                self.pages.splice(at..at, block);
            }
            7 | 8 => {
                let anchor = p.u32x3(0);
                let container = p.entity(2);
                let text = if ty == 8 { p.string(1) } else { p.u32(1).and_then(char::from_u32).map(|c| c.to_string()) };
                if let Some(t) = text {
                    let def = self.default_style.clone();
                    self.text.insert(container, anchor, key, &t, &def);
                }
            }
            12 => {
                let container = p.entity(2);
                let Some(list) = self.text.containers.get_mut(&container) else { return };
                let (Some(a), Some(b)) = (p.bytes(0, 16), p.bytes(1, 16)) else { return };
                let (Some(s), Some(e)) = (TextStore::boundary(list, a), TextStore::boundary(list, b)) else { return };
                let set_bool = |k: usize| p.table(k).and_then(|t| t.u8(0)).map(|v| v != 0);
                let bold = set_bool(3);
                let italic = set_bool(4);
                let underline = set_bool(5);
                let font = p.table(7).and_then(|t| t.string(0)).filter(|s| !s.is_empty());
                let size = p.table(8).and_then(|t| t.f32(0)).filter(|s| *s > 0.5);
                let color = p.table(9).and_then(|t| t.bytes(0, 4)).map(color_of);
                for c in list.iter_mut().take(e).skip(s) {
                    if let Some(f) = &font {
                        c.style.bold = false;
                        c.style.italic = false;
                        c.style.set_font_name(f);
                    }
                    if let Some(v) = bold {
                        c.style.bold = v;
                    }
                    if let Some(v) = italic {
                        c.style.italic = v;
                    }
                    if let Some(v) = underline {
                        c.style.underline = v;
                    }
                    if let Some(v) = size {
                        c.style.size = v;
                    }
                    if let Some(v) = color {
                        c.style.color = v;
                    }
                }
            }
            15 => {
                let tool = p.u8(4).unwrap_or(0);
                let kind = match tool {
                    1 => InkKind::Pencil,
                    2 => InkKind::Highlighter,
                    _ => InkKind::Pen,
                };
                let path = p.byte_vec(9).filter(|b| !b.is_empty()).or_else(|| p.byte_vec(10).filter(|b| !b.is_empty()));
                let Some((paths, exact)) = path.and_then(|d| decode_path(d, kind)) else {
                    self.warnings.push(format!("trait {key:?} : chemin illisible"));
                    return;
                };
                if !exact {
                    self.warnings.push(format!("trait {key:?} : longueur de chemin inattendue"));
                }
                let place = Placement {
                    page: p.u32x3(0).unwrap_or([0, 0, 0]),
                    origin: p.vec2(1).unwrap_or((0.0, 0.0)),
                    rot: p.f32(2).unwrap_or(0.0),
                    scale: p.vec2(3).unwrap_or((1.0, 1.0)),
                    z: p.u64(14).map(|z| z as f64).unwrap_or(ts as f64),
                };
                let body = Body::Ink {
                    kind,
                    shape: None,
                    dashed: matches!(p.u8(5), Some(2) | Some(3)),
                    color: p.bytes(7, 4).map(color_of).unwrap_or(Color::rgb(0, 0, 0)),
                    width: p.f32(8).unwrap_or(1.0).max(0.01),
                    paths,
                };
                self.add(Entity { key, place, body, hidden: false, created: ts });
            }
            18 => {
                let kind = if p.u8(6) == Some(2) { InkKind::Highlighter } else { InkKind::Pen };
                let mut shape = None;
                let mut paths: Vec<Vec<RawPt>> = Vec::new();
                if let Some(s) = p.table(5) {
                    match p.u8(4) {
                        Some(1) => {
                            shape = Some(ShapeKind::Line);
                            if let (Some(a), Some(b)) = (s.vec2(0), s.vec2(3)) {
                                let start = RawPt::new(a.0, a.1, 1.0);
                        let mut v = vec![start];
                                match (s.vec2(1), s.vec2(2)) {
                                    (Some(c1), Some(c2)) => sample_cubic(&mut v, start, c1, c2, RawPt::new(b.0, b.1, 1.0)),
                                    (Some(c), None) => {
                                        let (k1, k2) = quad_to_cubic(a, c, b);
                                        sample_cubic(&mut v, start, k1, k2, RawPt::new(b.0, b.1, 1.0));
                                    }
                                    _ => v.push(RawPt::new(b.0, b.1, 1.0)),
                                }
                                if s.u8(4) == Some(1) {
                                    shape = Some(ShapeKind::Arrow);
                                }
                                paths.push(v);
                            }
                        }
                        Some(2) => {
                            shape = Some(ShapeKind::Polygon);
                            let mut v: Vec<RawPt> = s
                                .structs(0, 8)
                                .into_iter()
                                .filter_map(|b| Some(RawPt::new(f32_at(b, 0)?, f32_at(b, 4)?, 1.0)))
                                .collect();
                            if let Some(f) = v.first().copied() {
                                v.push(f);
                            }
                            paths.push(v);
                        }
                        Some(3) => {
                            let (w, h) = s.vec2(1).unwrap_or((0.0, 0.0));
                            if s.u8(0).unwrap_or(0) == 0 {
                                shape = Some(ShapeKind::Ellipse);
                                paths.push(ellipse_pts(w / 2.0, h / 2.0, w / 2.0, h / 2.0, 0.0));
                            } else {
                                // Sous-type inconnu : rectangle englobant.
                                shape = Some(ShapeKind::Rectangle);
                                paths.push(
                                    [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)].iter().map(|p| RawPt::new(p.0, p.1, 1.0)).collect(),
                                );
                            }
                        }
                        other => self.warnings.push(format!("forme {key:?} : type {other:?} inconnu")),
                    }
                }
                if paths.iter().all(|p| p.is_empty()) {
                    return;
                }
                let place = Placement {
                    page: p.u32x3(0).unwrap_or([0, 0, 0]),
                    origin: p.vec2(1).unwrap_or((0.0, 0.0)),
                    rot: p.f32(2).unwrap_or(0.0),
                    scale: p.vec2(3).unwrap_or((1.0, 1.0)),
                    z: p.u64(12).map(|z| z as f64).unwrap_or(ts as f64),
                };
                let body = Body::Ink {
                    kind,
                    shape,
                    dashed: matches!(p.u8(7), Some(2) | Some(3)),
                    color: p.bytes(9, 4).map(color_of).unwrap_or(Color::rgb(0, 0, 0)),
                    width: p.f32(10).unwrap_or(1.0).max(0.01),
                    paths,
                };
                self.add(Entity { key, place, body, hidden: false, created: ts });
            }
            22 => {
                let place = Placement {
                    page: p.u32x3(2).unwrap_or([0, 0, 0]),
                    origin: p.vec2(3).unwrap_or((0.0, 0.0)),
                    rot: p.f32(4).unwrap_or(0.0),
                    scale: p.vec2(5).unwrap_or((1.0, 1.0)),
                    z: p.u64(9).map(|z| z as f64).unwrap_or(ts as f64),
                };
                let size = p.vec2(6).unwrap_or((100.0, 100.0));
                let body = if let Some(img) = p.table(10) {
                    let meta = img.table(0);
                    let Some(hash) = meta.and_then(|m| m.bytes(0, 64)).map(hex) else { return };
                    let mime = meta.and_then(|m| m.string(2)).unwrap_or_default();
                    if !mime.is_empty() && !mime.starts_with("image/") {
                        return;
                    }
                    Body::Image { hash, name: meta.and_then(|m| m.string(1)).unwrap_or_else(|| "image".into()), size }
                } else {
                    Body::Block { size, paper: p.table(15).and_then(|pa| pa.bytes(4, 4)).map(color_of) }
                };
                self.add(Entity { key, place, body, hidden: false, created: ts });
            }
            17 | 23 => {
                let zk = if ty == 17 { 13 } else { 9 };
                if let Some(z) = p.u64(zk) {
                    for b in p.structs(0, 8) {
                        if let (Some(a), Some(i)) = (u32_at(b, 0), u32_at(b, 4)) {
                            self.with_entity((a, i), |e| e.place.z = z as f64);
                        }
                    }
                }
            }
            24 => {
                for m in p.tables(0) {
                    let Some(target) = m.entity(0) else { continue };
                    let page = m.u32x3(1);
                    let origin = m.vec2(2);
                    let rot = m.f32(3);
                    let scale = m.table(4).and_then(|t| t.vec2(0));
                    let z = m.u64(5);
                    self.with_entity(target, |e| {
                        if let Some(v) = page {
                            e.place.page = v;
                        }
                        if let Some(v) = origin {
                            e.place.origin = v;
                        }
                        if let Some(v) = rot {
                            e.place.rot = v;
                        }
                        if let Some(v) = scale {
                            e.place.scale = v;
                        }
                        if let Some(v) = z {
                            e.place.z = v as f64;
                        }
                    });
                }
            }
            25 => {
                for (k, hidden) in [(0, true), (1, false)] {
                    for b in p.structs(k, 8) {
                        if let (Some(a), Some(i)) = (u32_at(b, 0), u32_at(b, 4)) {
                            self.with_entity((a, i), |e| e.hidden = hidden);
                        }
                    }
                }
            }
            13 => {
                // ModifyParagraphStyle : de « après le caractère 0 » à « jusqu'au caractère 1 » inclus.
                let container = p.entity(7);
                let Some(list) = self.text.containers.get_mut(&container) else { return };
                let find = |r: Option<[u32; 3]>| r.and_then(|r| list.iter().position(|c| c.id == (r[0], r[1], r[2])));
                let s = find(p.u32x3(0)).map(|i| i + 1).unwrap_or(0);
                let e = find(p.u32x3(1)).unwrap_or(list.len().saturating_sub(1));
                // `SetInt` : seul l'octet de poids faible est significatif (vérifié sur l'exemple).
                let level = p.table(2).and_then(|t| t.u8(0));
                let spacing = p.table(4).and_then(|t| t.f32(0)).filter(|v| *v > 0.1);
                let deco = p.table(5).and_then(|t| t.u8(0));
                for c in list.iter_mut().take(e + 1).skip(s) {
                    if let Some(v) = level {
                        c.style.indent = v.min(15);
                    }
                    if let Some(v) = spacing {
                        c.style.line_spacing = v;
                    }
                    if let Some(v) = deco {
                        c.style.list = if v == 1 || v == 2 { v } else { 0 };
                    }
                }
            }
            2 | 14 | 20 => {} // accusés, effacement de style, groupes : rien à dessiner.
            other => *self.unknown.entry(other).or_default() += 1,
        }
    }

    /// Résout une `PageRef` en index de page (§5.7).
    fn resolve_page(&self, r: [u32; 3]) -> usize {
        let [_, id, idx] = r;
        self.pages
            .iter()
            .position(|s| s.key.1 == id && s.index == idx)
            .or_else(|| self.pages.iter().position(|s| s.key.1 == id && s.index == 0))
            .unwrap_or(if (idx as usize) < self.pages.len() { idx as usize } else { 0 })
    }
}

// ===========================================================================
// Import
// ===========================================================================

/// Importe un `.ntb` en note Dowze Note.
pub fn import_ntb(bytes: &[u8], now: i64) -> Result<Note> {
    import_ntb_named(None, bytes, now)
}

/// Comme [`import_ntb`], avec le nom de fichier d'origine (titre de repli).
pub fn import_ntb_named(name: Option<&str>, bytes: &[u8], now: i64) -> Result<Note> {
    let mut pkg = Package::open(bytes)?;
    let bundle = pkg.read_exact("noteBundle").ok_or_else(|| ImportError::Unsupported("noteBundle introuvable : ce n'est pas un .ntb".into()))?;
    let root = Table::root(&bundle).ok_or_else(|| ImportError::Unsupported("noteBundle : table racine illisible".into()))?;

    let mut rp = Replay::new();
    for op in root.tables(6) {
        let Some(key) = op.entity(0) else { continue };
        let ts = op.u64(1).unwrap_or(0) as i64;
        let (Some(ty), Some(payload)) = (op.u8(4), op.table(5)) else { continue };
        rp.op(key, ts, ty, payload);
    }
    if !rp.unknown.is_empty() {
        rp.warnings.push(format!("types d'événements ignorés : {:?}", rp.unknown));
    }

    let title = rp
        .title
        .clone()
        .or_else(|| name.map(base_title))
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| "Note Notability".into());
    let mut note = Note::new(title, Paper::default(), now);
    note.pages.clear();
    if let Some(c) = root.u64(4).filter(|c| *c > 0) {
        note.created = c as i64;
    }
    note.modified = now;
    note.tags.push("notability".into());

    // Pages : sans CreatePage, une page (ou une par page du PDF par défaut).
    if rp.pages.is_empty() {
        let n = rp.default_bg.pdf.as_ref().map(|p| p.2).unwrap_or(1).clamp(1, 2000);
        rp.pages = (0..n).map(|i| PageSlot { key: (0, u32::MAX), bg: None, index: i }).collect();
    }
    let default_size = rp.default_bg.size.unwrap_or((612.0, 792.0));
    // Le pas des lignes `.ntb` est en unités de page : converti en points.
    let raw_look = rp.default_bg.look.unwrap_or_default();
    let default_scale = page_geometry(default_size.0, default_size.1).width_pt / default_size.0;
    let default_look = PaperLook { spacing: raw_look.spacing * default_scale, ..raw_look };
    let mut bands = Bands::new(default_size.0, default_size.1, default_look, 0.0);
    let mut pdfs = PdfCache::new();
    let asset_names: Vec<String> = pkg.names.iter().filter(|n| n.starts_with("assets/")).cloned().collect();
    let find_asset = |hash: &str| asset_names.iter().find(|n| n["assets/".len()..].starts_with(hash)).cloned();
    for slot in &rp.pages {
        let bg = slot.bg.clone().unwrap_or_else(|| rp.default_bg.clone());
        let look = bg.look.unwrap_or(raw_look);
        let mut size = bg.size.unwrap_or(default_size);
        let mut background = None;
        if let Some((hash, first, _)) = &bg.pdf {
            let src = first + slot.index;
            if let Some(entry) = find_asset(hash) {
                let pkg_ref = &mut pkg;
                if let Some((asset, pw, ph)) = pdfs.page(hash, src as usize, || pkg_ref.read_exact(&entry), &mut note) {
                    if bg.size.is_none() {
                        size = (pw, ph);
                    }
                    background = Some(PageBackground { asset, source_page: src });
                }
            } else {
                rp.warnings.push(format!("PDF de fond introuvable ({}…)", &hash[..16.min(hash.len())]));
            }
        }
        let geom = page_geometry(size.0, size.1);
        let top = bands.bottom();
        let scale = geom.width_pt / size.0;
        let look = PaperLook { spacing: look.spacing * scale, ..look };
        bands.list.push(Band {
            top,
            height: size.1,
            scale,
            geom,
            look: if background.is_some() { PaperLook::default() } else { look },
            background,
            bookmarked: false,
        });
    }

    let mut placed: Vec<Placed> = Vec::new();
    let mut image_assets: HashMap<String, String> = HashMap::new();
    let mut seen_boxes: HashSet<Key> = HashSet::new();
    for e in rp.entities.iter().filter(|e| !e.hidden) {
        let bi = rp.resolve_page(e.place.page).min(bands.list.len() - 1);
        let sc = bands.list[bi].scale;
        let Placement { origin, rot, scale: (sx, sy), z, .. } = e.place;
        let (sin, cos) = rot.sin_cos();
        match &e.body {
            Body::Ink { kind, shape, dashed, color, width, paths } => {
                let to_page = |x: f32, y: f32| {
                    let (x, y) = (x * sx, y * sy);
                    ((origin.0 + x * cos - y * sin) * sc, (origin.1 + x * sin + y * cos) * sc)
                };
                let raw = RawStroke {
                    kind: *kind,
                    color: *color,
                    width: width * (sx.abs() + sy.abs()) / 2.0,
                    pts: Vec::new(),
                    dashed: *dashed,
                    shape: *shape,
                    z,
                    created: e.created,
                };
                for path in paths.iter().filter(|p| !p.is_empty()) {
                    let s = make_stroke(&raw, path, to_page, sc);
                    placed.push((bi, layer_of(*kind), z, Element::Stroke(s)));
                }
            }
            Body::Image { hash, name, size } => {
                let asset = match image_assets.get(hash) {
                    Some(a) => Some(a.clone()),
                    None => find_asset(hash).and_then(|n| pkg.read_exact(&n)).and_then(|b| {
                        let mime = crate::image::mime_of(&b)?;
                        let (pw, ph) = crate::image::dimensions(&b).unwrap_or((0, 0));
                        let mut a = Asset::from_bytes(mime, name.clone(), &b);
                        a.width = pw;
                        a.height = ph;
                        let id = note.add_asset(a);
                        image_assets.insert(hash.clone(), id.clone());
                        Some(id)
                    }),
                };
                let Some(asset) = asset else {
                    rp.warnings.push(format!("image introuvable : {name}"));
                    continue;
                };
                let rect = unrotated_rect(origin, (size.0 * sx.abs(), size.1 * sy.abs()), rot, sc);
                let el = ImageEl { id: dowze_note_core::new_id(), rect, asset, rotation: rot.to_degrees(), created: e.created, crop: None };
                placed.push((bi, 0, z, Element::Image(el)));
            }
            Body::Block { size, paper } => {
                seen_boxes.insert(e.key);
                let rect = unrotated_rect(origin, (size.0 * sx.abs(), size.1 * sy.abs()), rot, sc);
                let chars = rp.text.containers.get(&Some(e.key)).cloned().unwrap_or_default();
                let text: String = chars.iter().map(|c| c.ch).collect();
                if text.trim().is_empty() && paper.is_none() {
                    continue;
                }
                let st = chars.iter().find(|c| !c.ch.is_whitespace()).map(|c| c.style.clone()).unwrap_or_else(|| rp.default_style.clone());
                let mut t = text_box(rect, text.trim_end().to_string(), &st, sc);
                t.background = *paper;
                placed.push((bi, 0, z, Element::Text(t)));
            }
        }
    }

    // Texte principal fluide (corps du document).
    if let Some(body) = rp.text.containers.get(&None) {
        let chars: Vec<(char, CharStyle)> = body.iter().map(|c| (c.ch, c.style.clone())).collect();
        if chars.iter().any(|(c, _)| !c.is_whitespace()) {
            let w = default_size.0;
            let snap = (raw_look.spacing > 0.0).then_some(raw_look.spacing);
            let fp = FlowParams { left: w * 5.0 / 192.0, width: w * (1.0 - 10.0 / 192.0), top: 3.0, snap, indent: w * 18.0 / 612.0 };
            for (bi, t) in layout_flow_text(&chars, &mut bands, w, fp) {
                placed.push((bi, 0, -1.0, Element::Text(t)));
            }
        }
    }
    let _ = seen_boxes;
    note.pages = crate::notability::build_pages(&bands, placed);
    Ok(note)
}

/// Rectangle non tourné (en points) d'un bloc dont `pos` est le coin
/// supérieur gauche **visible après rotation** autour du centre (§5.10).
fn unrotated_rect(pos: (f32, f32), size: (f32, f32), rot: f32, sc: f32) -> Rect {
    let (l, h) = size;
    let (s, c) = rot.sin_cos();
    let x0 = pos.0 - l / 2.0 + (l / 2.0) * c - (h / 2.0) * s;
    let y0 = pos.1 - h / 2.0 + (l / 2.0) * s + (h / 2.0) * c;
    Rect::new(x0 * sc, y0 * sc, l * sc, h * sc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_f16(v: &mut Vec<u8>, h: u16) {
        v.extend_from_slice(&h.to_le_bytes());
    }

    #[test]
    fn path_opcodes_f16() {
        // précision f16, 4 commandes : moveTo(0,0)+attr, ligne(10,0)+attr,
        // moveTo(20,0) sans attr (nouveau sous-chemin), cubique sans attr.
        let mut d = vec![0u8];
        d.extend_from_slice(&4u16.to_le_bytes());
        d.push(3);
        push_f16(&mut d, 0x0000);
        push_f16(&mut d, 0x0000);
        push_f16(&mut d, 0x3C00); // force 1
        push_f16(&mut d, 0x3C00); // frac 1
        d.extend_from_slice(&[255, 0]);
        d.push(2);
        push_f16(&mut d, 0x4900); // 10
        push_f16(&mut d, 0x0000);
        push_f16(&mut d, 0x4000); // force 2
        push_f16(&mut d, 0x3C00);
        d.extend_from_slice(&[255, 0]);
        d.push(7);
        push_f16(&mut d, 0x4D00); // 20
        push_f16(&mut d, 0x0000);
        d.push(4);
        for h in [0x4D00u16, 0x4900, 0x4E00, 0x4900, 0x4F00, 0x0000] {
            push_f16(&mut d, h);
        }
        let (paths, exact) = decode_path(&d, InkKind::Pen).unwrap();
        assert!(exact);
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].len(), 2);
        assert_eq!((paths[0][1].x, paths[0][1].y), (10.0, 0.0));
        assert!((paths[0][1].m - 2f32.sqrt()).abs() < 1e-5);
        assert_eq!(paths[1].len(), 1 + crate::notability::SAMPLES_PER_SEGMENT);
        assert_eq!((paths[1].last().unwrap().x, paths[1].last().unwrap().y), (28.0, 0.0));
        // Commande inconnue → None ; tampon tronqué → None.
        let mut bad = d.clone();
        bad[3] = 9;
        assert!(decode_path(&bad, InkKind::Pen).is_none());
        assert!(decode_path(&d[..d.len() - 3], InkKind::Pen).is_none());
    }

    #[test]
    fn path_opcodes_f32_quad() {
        let mut d = vec![1u8];
        d.extend_from_slice(&2u16.to_le_bytes());
        d.push(7);
        for v in [0f32, 0.0] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d.push(5);
        for v in [5f32, 10.0, 10.0, 0.0] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        let (paths, exact) = decode_path(&d, InkKind::Pen).unwrap();
        assert!(exact);
        assert_eq!(paths.len(), 1);
        let mid = paths[0][crate::notability::SAMPLES_PER_SEGMENT / 2];
        assert!((mid.x - 5.0).abs() < 1e-4 && (mid.y - 5.0).abs() < 1e-4, "{mid:?}");
    }

    /// Construit un petit tampon FlatBuffers à la main : table racine dont le
    /// champ 0 est un u32 et le champ 1 une chaîne.
    #[test]
    fn flatbuffer_table_reader() {
        let mut b = vec![0u8; 4];
        // vtable à 4 : taille 8, objet 12, champ0 @4, champ1 @8
        let vt = b.len();
        for v in [8u16, 12, 4, 8] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        let table = b.len();
        b.extend_from_slice(&((table - vt) as i32).to_le_bytes());
        b.extend_from_slice(&1234u32.to_le_bytes());
        let str_ref = b.len();
        b.extend_from_slice(&0u32.to_le_bytes());
        let s = b.len();
        b.extend_from_slice(&5u32.to_le_bytes());
        b.extend_from_slice(b"Encre\0");
        b[str_ref..str_ref + 4].copy_from_slice(&((s - str_ref) as u32).to_le_bytes());
        b[0..4].copy_from_slice(&(table as u32).to_le_bytes());
        let t = Table::root(&b).unwrap();
        assert_eq!(t.u32(0), Some(1234));
        assert_eq!(t.string(1).as_deref(), Some("Encre"));
        assert_eq!(t.u32(2), None);
        assert!(t.table(1).is_none() || t.table(1).is_some()); // pas de panique
        // Tampon tronqué : aucune panique, champs absents.
        let cut = &b[..table + 6];
        if let Some(t) = Table::root(cut) {
            assert_eq!(t.u32(0), None);
        }
    }

    #[test]
    fn rotated_block_rect() {
        // Sans rotation, le coin visible est le coin du rectangle.
        let r = unrotated_rect((10.0, 20.0), (100.0, 50.0), 0.0, 1.0);
        assert_eq!((r.x, r.y, r.w, r.h), (10.0, 20.0, 100.0, 50.0));
        // Quart de tour : le centre reste celui du rectangle tourné.
        let r = unrotated_rect((0.0, 0.0), (100.0, 50.0), std::f32::consts::FRAC_PI_2, 1.0);
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        // Coin (-l/2, -h/2) tourné de 90° autour du centre = (0, 0).
        let (vx, vy) = (cx + 25.0, cy - 50.0);
        assert!(vx.abs() < 1e-4 && vy.abs() < 1e-4, "{vx} {vy}");
    }

    #[test]
    fn crdt_text_insertion() {
        let mut ts = TextStore::default();
        let d = CharStyle::default();
        ts.insert(None, None, (0, 2), "Bonjour", &d);
        ts.insert(None, Some([0, 2, 6]), (0, 3), "\n", &d);
        ts.insert(None, Some([0, 2, 2]), (0, 4), "-", &d);
        let s: String = ts.containers[&None].iter().map(|c| c.ch).collect();
        assert_eq!(s, "Bon-jour\n");
    }

    #[test]
    fn sample_ntb() {
        let Some((name, bytes)) = crate::notability::tests::sample("ntb") else {
            eprintln!("DOWZE_NOTE_NOTABILITY_SAMPLES absent : test ignoré");
            return;
        };
        let note = import_ntb_named(Some(&name), &bytes, 0).unwrap();
        // 2 pages de contenu + 1 page vide créée en dernier (événement 429).
        assert_eq!(note.pages.len(), 3);
        assert!(note.pages[2].elements.is_empty());
        let strokes: usize = note.pages.iter().map(|p| p.strokes().count()).sum();
        assert!(strokes >= 249, "traits : {strokes}");
        let first = note.pages[0].elements.iter().find_map(|e| if let Element::Image(i) = e { Some(i.rect) } else { None }).unwrap();
        assert!((first.x - 340.49 * 612.0 / 679.0).abs() < 1.0, "{first:?}");
        let text: String = note.pages.iter().flat_map(|p| p.elements.iter()).filter_map(|e| if let Element::Text(t) = e { Some(t.text.clone()) } else { None }).collect();
        assert!(text.contains("DIFFERENT FONT"), "{text}");
    }
}
