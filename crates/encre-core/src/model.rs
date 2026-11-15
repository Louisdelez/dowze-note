//! Modèle de données : bibliothèque → dossiers → notes → pages → éléments.

use crate::color::Color;
use crate::geometry::{Point, Rect};
use crate::paper::Paper;
use crate::Millis;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Id = String;

pub fn new_id() -> Id {
    uuid::Uuid::new_v4().simple().to_string()
}

// ---------------------------------------------------------------------------
// Outils et traits
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InkKind {
    /// Stylo plume : largeur sensible à la pression et à la vitesse.
    Pen,
    /// Stylo bille : largeur quasi constante.
    Ballpoint,
    /// Crayon : grain, légère transparence.
    Pencil,
    /// Calligraphie : largeur selon l'angle du trait.
    Calligraphy,
    /// Surligneur : large, translucide, sous l'encre.
    Highlighter,
    /// Ruban d'étude : bande opaque qui masque le contenu, révélée d'un toucher.
    Tape,
}

impl InkKind {
    pub fn label(self) -> &'static str {
        match self {
            InkKind::Pen => "Stylo plume",
            InkKind::Ballpoint => "Stylo bille",
            InkKind::Pencil => "Crayon",
            InkKind::Calligraphy => "Calligraphie",
            InkKind::Highlighter => "Surligneur",
            InkKind::Tape => "Ruban d'étude",
        }
    }
    pub fn default_width(self) -> f32 {
        match self {
            InkKind::Pen => 2.4,
            InkKind::Ballpoint => 1.8,
            InkKind::Pencil => 1.6,
            InkKind::Calligraphy => 4.0,
            InkKind::Highlighter => 12.0,
            InkKind::Tape => 18.0,
        }
    }
    pub fn opacity(self) -> f32 {
        match self {
            InkKind::Highlighter => 0.42,
            InkKind::Pencil => 0.82,
            _ => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    Line,
    Arrow,
    Rectangle,
    Ellipse,
    Triangle,
    Polygon,
}

/// Lien temporel entre un élément et un enregistrement audio : permet la
/// relecture synchronisée (« replay ») et le saut à l'instant d'écriture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioLink {
    pub recording: Id,
    /// Décalage en ms depuis le début de l'enregistrement.
    pub offset_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    pub id: Id,
    pub kind: InkKind,
    pub color: Color,
    pub width: f32,
    pub points: Vec<Point>,
    #[serde(default)]
    pub shape: Option<ShapeKind>,
    /// Création (ms Unix).
    #[serde(default)]
    pub created: Millis,
    #[serde(default)]
    pub audio: Option<AudioLink>,
    /// Trait en tirets.
    #[serde(default)]
    pub dashed: bool,
    /// Ruban d'étude révélé (contenu visible sous le ruban).
    #[serde(default)]
    pub revealed: bool,
}

impl Stroke {
    pub fn new(kind: InkKind, color: Color, width: f32) -> Self {
        Self { id: new_id(), kind, color, width, points: Vec::new(), shape: None, created: 0, audio: None, dashed: false, revealed: false }
    }
    pub fn bounds(&self) -> Rect {
        Rect::from_points(&self.points).unwrap_or_default().inflate(self.width)
    }
    pub fn translate(&mut self, dx: f32, dy: f32) {
        for p in &mut self.points {
            p.x += dx;
            p.y += dy;
        }
    }
    pub fn scale_about(&mut self, cx: f32, cy: f32, sx: f32, sy: f32) {
        for p in &mut self.points {
            p.x = cx + (p.x - cx) * sx;
            p.y = cy + (p.y - cy) * sy;
        }
        self.width *= ((sx.abs() + sy.abs()) / 2.0).max(0.1);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextBox {
    pub id: Id,
    pub rect: Rect,
    pub text: String,
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default)]
    pub color: Color,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underline: bool,
    #[serde(default)]
    pub align: TextAlign,
    #[serde(default = "default_font")]
    pub font: String,
    #[serde(default)]
    pub background: Option<Color>,
    #[serde(default)]
    pub created: Millis,
    #[serde(default)]
    pub audio: Option<AudioLink>,
}

fn default_font_size() -> f32 {
    16.0
}
fn default_font() -> String {
    "sans-serif".into()
}

impl TextBox {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            id: new_id(),
            rect: Rect::new(x, y, 260.0, 32.0),
            text: String::new(),
            font_size: default_font_size(),
            color: Color::BLACK,
            bold: false,
            italic: false,
            underline: false,
            align: TextAlign::Left,
            font: default_font(),
            background: None,
            created: 0,
            audio: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageEl {
    pub id: Id,
    pub rect: Rect,
    /// Référence vers `Note::assets`.
    pub asset: Id,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default)]
    pub created: Millis,
    /// Recadrage en pixels de l'image source (x, y, l, h) ; `None` = image entière.
    #[serde(default)]
    pub crop: Option<Rect>,
}

/// Élément d'une page. L'ordre dans `Page::elements` est l'ordre de dessin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Element {
    Stroke(Stroke),
    Text(TextBox),
    Image(ImageEl),
}

impl Element {
    pub fn id(&self) -> &str {
        match self {
            Element::Stroke(s) => &s.id,
            Element::Text(t) => &t.id,
            Element::Image(i) => &i.id,
        }
    }
    pub fn bounds(&self) -> Rect {
        match self {
            Element::Stroke(s) => s.bounds(),
            Element::Text(t) => t.rect,
            Element::Image(i) => i.rect,
        }
    }
    pub fn translate(&mut self, dx: f32, dy: f32) {
        match self {
            Element::Stroke(s) => s.translate(dx, dy),
            Element::Text(t) => {
                t.rect.x += dx;
                t.rect.y += dy
            }
            Element::Image(i) => {
                i.rect.x += dx;
                i.rect.y += dy
            }
        }
    }
    pub fn audio(&self) -> Option<&AudioLink> {
        match self {
            Element::Stroke(s) => s.audio.as_ref(),
            Element::Text(t) => t.audio.as_ref(),
            Element::Image(_) => None,
        }
    }
    pub fn created(&self) -> Millis {
        match self {
            Element::Stroke(s) => s.created,
            Element::Text(t) => t.created,
            Element::Image(i) => i.created,
        }
    }
}

/// Fond d'une page issu d'un document importé (page PDF rastérisée ou image).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageBackground {
    pub asset: Id,
    /// Index de la page dans le document source.
    #[serde(default)]
    pub source_page: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: Id,
    pub paper: Paper,
    /// Hauteur effective (≥ format) — sert aux pages « infinies ».
    #[serde(default)]
    pub height: f32,
    #[serde(default)]
    pub background: Option<PageBackground>,
    #[serde(default)]
    pub elements: Vec<Element>,
    /// Marque-page.
    #[serde(default)]
    pub bookmarked: bool,
}

impl Page {
    pub fn new(paper: Paper) -> Self {
        let (_, h) = paper.dimensions();
        Self { id: new_id(), paper, height: h, background: None, elements: Vec::new(), bookmarked: false }
    }
    pub fn width(&self) -> f32 {
        self.paper.dimensions().0
    }
    pub fn height(&self) -> f32 {
        self.height.max(self.paper.dimensions().1)
    }
    /// Allonge une page infinie si du contenu approche du bas.
    pub fn grow_if_needed(&mut self) {
        if self.paper.size != crate::paper::PaperSize::Infinite {
            return;
        }
        let bottom = self.elements.iter().map(|e| e.bounds().bottom()).fold(0.0f32, f32::max);
        let h = self.height();
        if bottom > h - 160.0 {
            self.height = bottom + 400.0;
        }
    }
    pub fn find(&self, id: &str) -> Option<&Element> {
        self.elements.iter().find(|e| e.id() == id)
    }
    pub fn find_mut(&mut self, id: &str) -> Option<&mut Element> {
        self.elements.iter_mut().find(|e| e.id() == id)
    }
    pub fn remove(&mut self, ids: &[Id]) -> usize {
        let before = self.elements.len();
        self.elements.retain(|e| !ids.iter().any(|i| i == e.id()));
        before - self.elements.len()
    }
    pub fn strokes(&self) -> impl Iterator<Item = &Stroke> {
        self.elements.iter().filter_map(|e| match e {
            Element::Stroke(s) => Some(s),
            _ => None,
        })
    }
}

// ---------------------------------------------------------------------------
// Audio
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub start_ms: u32,
    pub end_ms: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recording {
    pub id: Id,
    /// Référence vers l'asset audio (webm/ogg/m4a/wav).
    pub asset: Id,
    pub started: Millis,
    pub duration_ms: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub transcript: Vec<TranscriptSegment>,
}

impl Recording {
    pub fn transcript_text(&self) -> String {
        self.transcript.iter().map(|s| s.text.trim()).collect::<Vec<_>>().join(" ")
    }
}

// ---------------------------------------------------------------------------
// Assets binaires
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub id: Id,
    pub mime: String,
    #[serde(default)]
    pub name: String,
    /// Contenu encodé base64 (sérialisation JSON portable). Les stockages
    /// natifs peuvent l'externaliser.
    pub data_b64: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}

impl Asset {
    pub fn from_bytes(mime: impl Into<String>, name: impl Into<String>, bytes: &[u8]) -> Self {
        use base64::Engine;
        Self {
            id: new_id(),
            mime: mime.into(),
            name: name.into(),
            data_b64: base64::engine::general_purpose::STANDARD.encode(bytes),
            width: 0,
            height: 0,
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD.decode(&self.data_b64).unwrap_or_default()
    }
    pub fn data_url(&self) -> String {
        format!("data:{};base64,{}", self.mime, self.data_b64)
    }
}

// ---------------------------------------------------------------------------
// Notes, dossiers, bibliothèque
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: Id,
    pub title: String,
    #[serde(default)]
    pub folder: Option<Id>,
    pub created: Millis,
    pub modified: Millis,
    pub pages: Vec<Page>,
    #[serde(default)]
    pub recordings: Vec<Recording>,
    #[serde(default)]
    pub assets: BTreeMap<Id, Asset>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Couleur de la vignette dans la bibliothèque.
    #[serde(default)]
    pub accent: Option<Color>,
    /// Corbeille (suppression douce, restauration possible).
    #[serde(default)]
    pub trashed: Option<Millis>,
    /// Cartes de révision créées dans la note.
    #[serde(default)]
    pub flashcards: Vec<crate::study::Flashcard>,
    /// Verrouillage de la note (le contenu est masqué dans la bibliothèque).
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "one")]
    pub format_version: u32,
}

fn one() -> u32 {
    1
}

impl Note {
    pub fn new(title: impl Into<String>, paper: Paper, now: Millis) -> Self {
        Self {
            id: new_id(),
            title: title.into(),
            folder: None,
            created: now,
            modified: now,
            pages: vec![Page::new(paper)],
            recordings: Vec::new(),
            assets: BTreeMap::new(),
            favorite: false,
            tags: Vec::new(),
            accent: None,
            trashed: None,
            flashcards: Vec::new(),
            locked: false,
            format_version: 1,
        }
    }

    pub fn meta(&self) -> NoteMeta {
        NoteMeta {
            id: self.id.clone(),
            title: self.title.clone(),
            folder: self.folder.clone(),
            created: self.created,
            modified: self.modified,
            page_count: self.pages.len() as u32,
            has_audio: !self.recordings.is_empty(),
            favorite: self.favorite,
            tags: self.tags.clone(),
            accent: self.accent,
            trashed: self.trashed,
            locked: self.locked,
            preview_text: crate::search::note_plain_text(self).chars().take(240).collect(),
            first_page_paper: self.pages.first().map(|p| p.paper).unwrap_or_default(),
            thumbnail: if self.locked { String::new() } else { crate::export::svg::thumbnail_svg(self) },
        }
    }

    pub fn add_asset(&mut self, a: Asset) -> Id {
        let id = a.id.clone();
        self.assets.insert(id.clone(), a);
        id
    }

    /// Supprime les assets qui ne sont plus référencés.
    pub fn gc_assets(&mut self) {
        let mut used = std::collections::BTreeSet::new();
        for p in &self.pages {
            if let Some(b) = &p.background {
                used.insert(b.asset.clone());
            }
            for e in &p.elements {
                if let Element::Image(i) = e {
                    used.insert(i.asset.clone());
                }
            }
        }
        for r in &self.recordings {
            used.insert(r.asset.clone());
        }
        self.assets.retain(|k, _| used.contains(k));
    }

    pub fn total_audio_ms(&self) -> u64 {
        self.recordings.iter().map(|r| r.duration_ms as u64).sum()
    }

    pub fn to_json(&self) -> crate::Result<String> {
        Ok(serde_json::to_string(self)?)
    }
    pub fn from_json(s: &str) -> crate::Result<Self> {
        Ok(serde_json::from_str(s)?)
    }
}

/// Métadonnées légères d'une note (pour la bibliothèque sans charger les pages).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteMeta {
    pub id: Id,
    pub title: String,
    pub folder: Option<Id>,
    pub created: Millis,
    pub modified: Millis,
    pub page_count: u32,
    pub has_audio: bool,
    pub favorite: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub accent: Option<Color>,
    #[serde(default)]
    pub trashed: Option<Millis>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub preview_text: String,
    #[serde(default)]
    pub first_page_paper: Paper,
    /// Vignette SVG simplifiée de la première page.
    #[serde(default)]
    pub thumbnail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Folder {
    pub id: Id,
    pub name: String,
    /// Dossier parent (sous-dossiers / anciens « sujets » et « séparateurs »).
    #[serde(default)]
    pub parent: Option<Id>,
    #[serde(default)]
    pub color: Option<Color>,
    #[serde(default)]
    pub created: Millis,
}

impl Folder {
    pub fn new(name: impl Into<String>, parent: Option<Id>, now: Millis) -> Self {
        Self { id: new_id(), name: name.into(), parent, color: None, created: now }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortOrder {
    #[default]
    Modified,
    Created,
    Title,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub default_paper: Paper,
    /// N'accepte que le stylet pour dessiner (le doigt fait défiler).
    pub pen_only: bool,
    pub dark_mode: Option<bool>,
    pub sort: SortOrder,
    /// Lissage de l'encre 0..1.
    pub smoothing: f32,
    /// Reconnaissance de forme en maintenant le trait.
    pub shape_hold_detection: bool,
    pub language: String,
    /// Couleurs favorites.
    pub favorite_colors: Vec<Color>,
    /// Transcription automatique pendant l'enregistrement si disponible.
    pub live_transcription: bool,
    /// Défilement vertical (sinon horizontal page par page).
    pub vertical_scroll: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_paper: Paper::default(),
            pen_only: false,
            dark_mode: None,
            sort: SortOrder::Modified,
            smoothing: 0.5,
            shape_hold_detection: true,
            language: "fr-FR".into(),
            favorite_colors: crate::color::PEN_PALETTE.to_vec(),
            live_transcription: true,
            vertical_scroll: true,
        }
    }
}

/// Index de la bibliothèque (persisté séparément des notes).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Library {
    pub folders: Vec<Folder>,
    pub notes: Vec<NoteMeta>,
    #[serde(default)]
    pub settings: Settings,
}

impl Library {
    pub fn upsert_meta(&mut self, m: NoteMeta) {
        if let Some(e) = self.notes.iter_mut().find(|n| n.id == m.id) {
            *e = m;
        } else {
            self.notes.push(m);
        }
    }
    pub fn remove_note(&mut self, id: &str) {
        self.notes.retain(|n| n.id != id);
    }
    pub fn folder(&self, id: &str) -> Option<&Folder> {
        self.folders.iter().find(|f| f.id == id)
    }
    pub fn children(&self, parent: Option<&str>) -> Vec<&Folder> {
        let mut v: Vec<&Folder> = self.folders.iter().filter(|f| f.parent.as_deref() == parent).collect();
        v.sort_by_key(|f| f.name.to_lowercase());
        v
    }
    /// Dossier et tous ses descendants.
    pub fn descendants(&self, id: &str) -> Vec<Id> {
        let mut out = vec![id.to_string()];
        let mut i = 0;
        while i < out.len() {
            let cur = out[i].clone();
            for f in &self.folders {
                if f.parent.as_deref() == Some(cur.as_str()) {
                    out.push(f.id.clone());
                }
            }
            i += 1;
        }
        out
    }
    /// Supprime un dossier : ses notes et sous-dossiers remontent au parent.
    pub fn delete_folder(&mut self, id: &str) {
        let parent = self.folder(id).and_then(|f| f.parent.clone());
        for f in &mut self.folders {
            if f.parent.as_deref() == Some(id) {
                f.parent = parent.clone();
            }
        }
        for n in &mut self.notes {
            if n.folder.as_deref() == Some(id) {
                n.folder = parent.clone();
            }
        }
        self.folders.retain(|f| f.id != id);
    }
    /// Chemin « Parent / Enfant ».
    pub fn folder_path(&self, id: &str) -> String {
        let mut parts = Vec::new();
        let mut cur = self.folder(id);
        let mut guard = 0;
        while let Some(f) = cur {
            parts.push(f.name.clone());
            cur = f.parent.as_deref().and_then(|p| self.folder(p));
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        parts.reverse();
        parts.join(" / ")
    }
    pub fn sorted_notes(&self, filter: impl Fn(&NoteMeta) -> bool) -> Vec<NoteMeta> {
        let mut v: Vec<NoteMeta> = self.notes.iter().filter(|n| filter(n)).cloned().collect();
        match self.settings.sort {
            SortOrder::Modified => v.sort_by(|a, b| b.modified.cmp(&a.modified)),
            SortOrder::Created => v.sort_by(|a, b| b.created.cmp(&a.created)),
            SortOrder::Title => v.sort_by_key(|a| a.title.to_lowercase()),
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_roundtrip() {
        let mut n = Note::new("Biologie", Paper::default(), 1);
        let mut s = Stroke::new(InkKind::Pen, Color::BLACK, 2.0);
        s.points.push(Point::new(1.0, 2.0));
        n.pages[0].elements.push(Element::Stroke(s));
        n.pages[0].elements.push(Element::Text(TextBox::new(10.0, 10.0)));
        let j = n.to_json().unwrap();
        let back = Note::from_json(&j).unwrap();
        assert_eq!(n, back);
    }
    #[test]
    fn folder_tree() {
        let mut lib = Library::default();
        let a = Folder::new("Études", None, 0);
        let b = Folder::new("Biologie", Some(a.id.clone()), 0);
        let (aid, bid) = (a.id.clone(), b.id.clone());
        lib.folders.push(a);
        lib.folders.push(b);
        assert_eq!(lib.folder_path(&bid), "Études / Biologie");
        assert_eq!(lib.descendants(&aid).len(), 2);
        lib.delete_folder(&aid);
        assert_eq!(lib.folder(&bid).unwrap().parent, None);
    }
}
