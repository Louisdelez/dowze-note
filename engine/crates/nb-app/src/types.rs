//! Types simples partagés par toutes les coquilles (« plain data » compatibles UniFFI :
//! entiers, flottants, chaînes, vecteurs, énumérations sans données complexes).

use serde::{Deserialize, Serialize};

/// Couleur RGBA 8 bits empaquetée `0xRRGGBBAA`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Color(pub u32);

impl Color {
    pub const BLACK: Color = Color(0x0000_00ff);
    pub const WHITE: Color = Color(0xffff_ffff);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color(((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xff)
    }
    pub const fn from_u24(rgb: u32) -> Self {
        Color((rgb << 8) | 0xff)
    }
    pub fn r(self) -> u8 {
        (self.0 >> 24) as u8
    }
    pub fn g(self) -> u8 {
        (self.0 >> 16) as u8
    }
    pub fn b(self) -> u8 {
        (self.0 >> 8) as u8
    }
    pub fn a(self) -> u8 {
        self.0 as u8
    }
    pub fn with_alpha(self, a: u8) -> Self {
        Color((self.0 & 0xffff_ff00) | a as u32)
    }
    /// Couleur opaque (l'opacité du surligneur est appliquée par le pinceau).
    pub fn opaque(self) -> Self {
        self.with_alpha(0xff)
    }
    /// `#rrggbb` en minuscules (couleurs récentes, `etats-ui.md` §1.5).
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r(), self.g(), self.b())
    }
    /// Lit `#rrggbb` ou `rrggbb` (champ HEX du popover de couleurs).
    pub fn parse_hex(s: &str) -> Option<Self> {
        let h = s.trim().trim_start_matches('#');
        if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(h, 16).ok().map(Color::from_u24)
    }
    pub fn to_ink(self) -> nb_ink::Rgba8 {
        nb_ink::Rgba8 { r: self.r(), g: self.g(), b: self.b(), a: self.a() }
    }
    pub fn from_ink(c: nb_ink::Rgba8) -> Self {
        Color(((c.r as u32) << 24) | ((c.g as u32) << 16) | ((c.b as u32) << 8) | c.a as u32)
    }
}

/// Identifiant textuel d'une note ou d'un dossier (UUID en hexadécimal, 32 caractères).
pub type Id = String;

/// Convertit un UUID du modèle en identifiant textuel.
pub fn id_of(u: nb_model::ids::Uuid) -> Id {
    format!("{:032x}", u.0)
}

/// Relit un identifiant textuel.
pub fn uuid_of(s: &str) -> Option<nb_model::ids::Uuid> {
    let h: String = s.chars().filter(|c| *c != '-').collect();
    u128::from_str_radix(&h, 16).ok().map(nb_model::ids::Uuid)
}

/// Nouvel UUID aléatoire (v4).
pub fn new_uuid() -> nb_model::ids::Uuid {
    let mut b = [0u8; 16];
    if getrandom::fill(&mut b).is_err() {
        // Repli déterministe mais distinct (horloge + compteur) si l'aléa système manque.
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let t = crate::now_ms() as u64;
        b[..8].copy_from_slice(&t.to_le_bytes());
        b[8..].copy_from_slice(&n.to_le_bytes());
    }
    nb_model::ids::Uuid::from_random_bytes(b)
}

/// Point en pixels logiques de la vue.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// Rectangle en pixels logiques de la vue.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.y >= self.y && p.x <= self.x + self.w && p.y <= self.y + self.h
    }
}

/// Type de pointeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PointerKind {
    #[default]
    Mouse,
    Pen,
    Touch,
}

/// Phase d'un événement de pointeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PointerPhase {
    Down,
    Move,
    Up,
    Cancel,
}

/// Échantillon de pointeur venu de la plateforme (pixels logiques de la vue du canevas).
/// Construire avec `..Default::default()` : des champs peuvent s'ajouter.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct PointerSample {
    pub x: f32,
    pub y: f32,
    /// Horodatage (ms, horloge monotone de la coquille).
    pub t: f64,
    /// Pression 0..1 (1 si inconnue).
    pub pressure: f32,
    /// Altitude (rad, π/2 = vertical) et azimut (rad) si le stylet les donne.
    pub altitude: Option<f32>,
    pub azimuth: Option<f32>,
    pub kind: PointerKind,
    /// Roulis du stylet (rad, Apple Pencil Pro) : oriente la plume calligraphique.
    #[serde(default)]
    pub roll: Option<f32>,
    /// Propriétés estimées à corriger plus tard : identifiant de mise à jour de la plateforme
    /// (iOS `estimationUpdateIndex`), voir [`crate::EditorController::update_estimated`].
    #[serde(default)]
    pub estimation: Option<u32>,
}

impl PointerSample {
    pub fn mouse(x: f32, y: f32, t: f64) -> Self {
        Self { x, y, t, pressure: 1.0, ..Default::default() }
    }
}

/// Marges de contenu de la vue du canevas (px logiques) : boîte à outils ancrée, zone sûre,
/// barres. L'ajustement en largeur, l'ouverture et le défilement en tiennent compte.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// Événement de pointeur complet : échantillons réels (fusionnés) et prédits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PointerEvent {
    pub phase: PointerPhase,
    pub samples: Vec<PointerSample>,
    pub predicted: Vec<PointerSample>,
    /// Modificateurs : ⇧ (rotation par 15°, ajout à la sélection), ⌘/Ctrl.
    pub shift: bool,
    pub command: bool,
}

impl PointerEvent {
    pub fn single(phase: PointerPhase, s: PointerSample) -> Self {
        Self { phase, samples: vec![s], predicted: Vec::new(), shift: false, command: false }
    }
}

/// Thème.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    Light,
    Dark,
    System,
}

/// Disposition de la note (`LayoutMode` du modèle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Layout {
    #[default]
    Paged,
    Pageless,
    Whiteboard,
}

impl Layout {
    pub fn to_model(self) -> nb_model::values::LayoutMode {
        match self {
            Layout::Paged => nb_model::values::LayoutMode::Paged,
            Layout::Pageless => nb_model::values::LayoutMode::Pageless,
            Layout::Whiteboard => nb_model::values::LayoutMode::Whiteboard,
        }
    }
    pub fn from_model(m: nb_model::values::LayoutMode) -> Self {
        match m {
            nb_model::values::LayoutMode::Paged => Layout::Paged,
            nb_model::values::LayoutMode::Pageless => Layout::Pageless,
            nb_model::values::LayoutMode::Whiteboard => Layout::Whiteboard,
        }
    }
}

/// Motif de papier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PaperKind {
    Blank,
    #[default]
    Lined,
    Grid,
    Dotted,
}

impl PaperKind {
    pub const ALL: [PaperKind; 4] = [PaperKind::Blank, PaperKind::Lined, PaperKind::Grid, PaperKind::Dotted];
    pub fn to_model(self) -> Option<nb_model::values::Flair> {
        match self {
            PaperKind::Blank => None,
            PaperKind::Lined => Some(nb_model::values::Flair::Lines),
            PaperKind::Grid => Some(nb_model::values::Flair::Grid),
            PaperKind::Dotted => Some(nb_model::values::Flair::Dots),
        }
    }
    pub fn from_model(f: Option<nb_model::values::Flair>) -> Self {
        match f {
            None => PaperKind::Blank,
            Some(nb_model::values::Flair::Lines) => PaperKind::Lined,
            Some(nb_model::values::Flair::Grid) => PaperKind::Grid,
            Some(nb_model::values::Flair::Dots) => PaperKind::Dotted,
        }
    }
}

/// Format de page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PageSize {
    #[default]
    Letter,
    A4,
    Legal,
    A5,
}

impl PageSize {
    pub const ALL: [PageSize; 4] = [PageSize::Letter, PageSize::A4, PageSize::Legal, PageSize::A5];
    /// Dimensions en points.
    pub fn points(self) -> (f32, f32) {
        match self {
            PageSize::Letter => (612.0, 792.0),
            PageSize::A4 => (595.0, 842.0),
            PageSize::Legal => (612.0, 1008.0),
            PageSize::A5 => (420.0, 595.0),
        }
    }
    pub fn from_points(w: f32, h: f32) -> Self {
        PageSize::ALL.into_iter().min_by(|a, b| {
            let d = |p: PageSize| {
                let (pw, ph) = p.points();
                (pw - w).abs() + (ph - h).abs()
            };
            d(*a).total_cmp(&d(*b))
        }).unwrap_or_default()
    }
}
