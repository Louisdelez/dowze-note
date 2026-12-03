//! Boîte à outils (`11-boite-a-outils.md`, `12-popover-stylo-surligneur.md`,
//! `13-popover-gomme.md`, `etats-ui.md` §1.1).
//!
//! * Liste **ordonnée et persistée** d'instances d'outils (type + style propre + préréglages),
//!   copies multiples possibles pour stylo, crayon, surligneur, gomme et sélection ; outils
//!   masqués ; position de la barre.
//! * Toucher un outil inactif l'active ; toucher l'outil actif ouvre son plateau.
//! * Les réglages d'encre (couleur, épaisseur, style) vont **à l'outil actif s'il dessine,
//!   sinon au surligneur** (règle observée sur le web, `etats-ui.md` §9 n°1).
//! * L'emplacement « Formes » retient la dernière forme, **sauf la flèche**.
//! * ⌘1…⌘9 : n-ième outil sélectionnable (règle, loupe et enregistrement sautés).

use nb_ink::{Brush, InkConstants};
use serde::{Deserialize, Serialize};

use crate::types::Color;

/// Type d'outil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolKind {
    Pen,
    Pencil,
    Highlighter,
    Calligraphy,
    Eraser,
    /// Sélection (lasso ou rectangle) ; « Pointeur » sur le web.
    Lasso,
    Shapes,
    Text,
    /// Médias / Insérer (ouvre un menu).
    Insert,
    /// Main : défilement sans tracer.
    Hand,
    /// Loupe d'écriture (vue Zoom) : bascule.
    ZoomView,
    Tape,
    /// Règle : bascule.
    Ruler,
    Laser,
    Comment,
    /// Enregistrement audio : bascule.
    Record,
}

impl ToolKind {
    /// Clé du catalogue (`nb-i18n`) du libellé.
    pub fn label_key(self) -> &'static str {
        match self {
            ToolKind::Pen => "tool-pen",
            ToolKind::Pencil => "tool-pencil",
            ToolKind::Highlighter => "tool-highlighter",
            ToolKind::Calligraphy => "tool-calligraphy",
            ToolKind::Eraser => "tool-eraser",
            ToolKind::Lasso => "tool-selection",
            ToolKind::Shapes => "tool-shapes",
            ToolKind::Text => "tool-text",
            ToolKind::Insert => "tool-insert",
            ToolKind::Hand => "tool-hand",
            ToolKind::ZoomView => "tool-zoom",
            ToolKind::Tape => "tool-study-tape",
            ToolKind::Ruler => "tool-ruler",
            ToolKind::Laser => "tool-laser",
            ToolKind::Comment => "tool-comment",
            ToolKind::Record => "tool-record",
        }
    }

    /// Libellé dans la langue de l'interface (`label()` reste le libellé français d'origine).
    pub fn label_text(self) -> String {
        crate::i18n::t(self.label_key())
    }

    /// Outil qui trace de l'encre (reçoit couleur et épaisseur).
    pub fn is_ink(self) -> bool {
        matches!(self, ToolKind::Pen | ToolKind::Pencil | ToolKind::Highlighter | ToolKind::Calligraphy | ToolKind::Tape | ToolKind::Laser)
    }
    /// Sélectionnable comme outil courant (sinon c'est une bascule ou un menu).
    pub fn is_selectable(self) -> bool {
        !matches!(self, ToolKind::Ruler | ToolKind::ZoomView | ToolKind::Record | ToolKind::Insert)
    }
    /// Peut être dupliqué dans l'écran de personnalisation.
    pub fn can_duplicate(self) -> bool {
        matches!(self, ToolKind::Pen | ToolKind::Pencil | ToolKind::Highlighter | ToolKind::Eraser | ToolKind::Lasso)
    }
    /// A un plateau de style (2ᵉ toucher).
    pub fn has_tray(self) -> bool {
        matches!(
            self,
            ToolKind::Pen | ToolKind::Pencil | ToolKind::Highlighter | ToolKind::Calligraphy | ToolKind::Eraser | ToolKind::Lasso | ToolKind::Shapes | ToolKind::Tape | ToolKind::Laser | ToolKind::Text
        )
    }
    /// Libellé Dowze Note (français).
    pub fn label(self) -> &'static str {
        match self {
            ToolKind::Pen => "Stylo",
            ToolKind::Pencil => "Crayon",
            ToolKind::Highlighter => "Surligneur",
            ToolKind::Calligraphy => "Plume",
            ToolKind::Eraser => "Gomme",
            ToolKind::Lasso => "Sélection",
            ToolKind::Shapes => "Formes",
            ToolKind::Text => "Texte",
            ToolKind::Insert => "Insérer",
            ToolKind::Hand => "Naviguer",
            ToolKind::ZoomView => "Loupe",
            ToolKind::Tape => "Ruban d'étude",
            ToolKind::Ruler => "Règle",
            ToolKind::Laser => "Pointeur laser",
            ToolKind::Comment => "Commentaire",
            ToolKind::Record => "Enregistrer",
        }
    }
}

/// Style de trait (`VariableWidth=0, FixedWidth=1, Dash=2, Dots=3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StrokeKind {
    /// Pression (« ~ »).
    Variable,
    #[default]
    Fixed,
    Dash,
    Dots,
}

impl StrokeKind {
    pub fn to_ink(self) -> nb_ink::StrokeStyle {
        match self {
            StrokeKind::Variable => nb_ink::StrokeStyle::VariableWidth,
            StrokeKind::Fixed => nb_ink::StrokeStyle::FixedWidth,
            StrokeKind::Dash => nb_ink::StrokeStyle::Dash,
            StrokeKind::Dots => nb_ink::StrokeStyle::Dots,
        }
    }
}

/// Mode de gomme (`whole` par défaut sur le web).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EraserMode {
    #[default]
    Whole,
    Partial,
}

/// Mode de sélection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SelectMode {
    #[default]
    Freehand,
    Rectangle,
}

/// Forme de l'outil Formes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ShapeKind {
    Line,
    #[default]
    Rectangle,
    Ellipse,
    Triangle,
    Star,
    Diamond,
    Polygon,
    Arrow,
}

impl ShapeKind {
    /// Clé du catalogue (`nb-i18n`) du libellé.
    pub fn label_key(self) -> &'static str {
        match self {
            ShapeKind::Line => "shape-line",
            ShapeKind::Rectangle => "shape-rectangle",
            ShapeKind::Ellipse => "shape-ellipse",
            ShapeKind::Triangle => "shape-triangle",
            ShapeKind::Star => "shape-star",
            ShapeKind::Diamond => "shape-diamond",
            ShapeKind::Polygon => "shape-polygon",
            ShapeKind::Arrow => "tool-arrow",
        }
    }

    /// Libellé dans la langue de l'interface (`label()` reste le libellé français d'origine).
    pub fn label_text(self) -> String {
        crate::i18n::t(self.label_key())
    }

    pub const TRAY: [ShapeKind; 8] = [
        ShapeKind::Line,
        ShapeKind::Rectangle,
        ShapeKind::Ellipse,
        ShapeKind::Triangle,
        ShapeKind::Star,
        ShapeKind::Diamond,
        ShapeKind::Polygon,
        ShapeKind::Arrow,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ShapeKind::Line => "Ligne",
            ShapeKind::Rectangle => "Rectangle",
            ShapeKind::Ellipse => "Ellipse",
            ShapeKind::Triangle => "Triangle",
            ShapeKind::Star => "Étoile",
            ShapeKind::Diamond => "Losange",
            ShapeKind::Polygon => "Polygone",
            ShapeKind::Arrow => "Flèche",
        }
    }
}

/// Préréglage du plateau de styles.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub color: Color,
    pub width: f32,
    pub stroke: StrokeKind,
}

/// Nombre maximal de préréglages par outil (8 couleurs rapides du plateau iPad).
pub const MAX_PRESETS: usize = 8;

/// Niveaux de stabilisation : faible (défaut), moyenne, forte (et 0 = aucune).
pub const STABILIZATION: [f32; 4] = [0.0, 0.3, 0.6, 1.0];

/// Style propre d'une instance d'outil.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolStyle {
    pub color: Color,
    /// Largeur en points (stylo : un des 14 crans) ; taille pour la gomme.
    pub width: f32,
    pub stroke: StrokeKind,
    pub stabilization: f32,
    pub eraser: EraserMode,
    pub select: SelectMode,
    pub shape: ShapeKind,
    pub polygon_sides: u8,
    /// Remplissage des formes.
    pub fill: Option<Color>,
    /// Angle de la plume (degrés).
    pub nib_angle: f32,
    /// Motif du ruban (0–8).
    pub tape_pattern: u8,
}

impl ToolStyle {
    pub fn default_for(kind: ToolKind, c: &InkConstants) -> Self {
        let base = ToolStyle {
            color: Color::from_ink(c.pen_color).opaque(),
            width: c.pen_width,
            stroke: StrokeKind::Fixed,
            stabilization: STABILIZATION[1],
            eraser: EraserMode::Whole,
            select: SelectMode::Freehand,
            shape: ShapeKind::Rectangle,
            polygon_sides: 6,
            fill: None,
            nib_angle: 30.0,
            tape_pattern: 1,
        };
        match kind {
            ToolKind::Highlighter => ToolStyle { color: Color::from_u24(0xfff600), width: 12.0, ..base },
            ToolKind::Pencil => ToolStyle { color: Color::from_u24(0x3c3c3c), width: 2.0, stroke: StrokeKind::Variable, ..base },
            ToolKind::Calligraphy => ToolStyle { width: 4.0, ..base },
            ToolKind::Eraser => ToolStyle { width: c.eraser_width, ..base },
            ToolKind::Tape => ToolStyle { color: Color::from_u24(0x4498f7), width: 15.0, ..base },
            ToolKind::Laser => ToolStyle { color: Color::from_u24(0xe14e41), width: 5.0, ..base },
            ToolKind::Shapes => ToolStyle { width: 4.0, ..base },
            _ => base,
        }
    }
}

/// Instance d'outil dans la barre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolInstance {
    pub id: u32,
    pub kind: ToolKind,
    /// Libellé (les copies reçoivent « 2 », « 3 »…).
    pub label: String,
    pub style: ToolStyle,
    pub presets: Vec<Preset>,
}

impl ToolInstance {
    /// Pinceau `nb-ink` de l'instance (outils qui tracent).
    pub fn brush(&self, c: &InkConstants, seed: u32) -> Option<Brush> {
        let s = &self.style;
        let mut b = match self.kind {
            ToolKind::Pen => match s.stroke {
                StrokeKind::Variable => Brush::fountain(c),
                StrokeKind::Fixed => Brush::ballpoint(c),
                StrokeKind::Dash => Brush::dashed(c),
                StrokeKind::Dots => Brush::dotted(c),
            },
            ToolKind::Pencil => Brush::pencil(c, seed),
            ToolKind::Highlighter => {
                let mut b = Brush::highlighter(c);
                if matches!(s.stroke, StrokeKind::Dash | StrokeKind::Dots) {
                    b.style = s.stroke.to_ink();
                }
                b
            }
            ToolKind::Calligraphy => {
                let mut b = Brush::calligraphy(c);
                if let Some(n) = b.nib.as_mut() {
                    n.angle = s.nib_angle.to_radians();
                }
                b
            }
            ToolKind::Tape => {
                let mut b = Brush::tape(c);
                b.tape_pattern = s.tape_pattern;
                b
            }
            ToolKind::Laser => Brush::laser(c),
            ToolKind::Shapes => Brush::ballpoint(c),
            _ => return None,
        };
        let alpha = b.color.a;
        let col = s.color.to_ink();
        b.color = nb_ink::Rgba8 { a: alpha, ..col };
        b.width = s.width;
        b.stabilization = s.stabilization;
        Some(b)
    }
}

/// Position de la boîte à outils (4 emplacements + flottante).
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub enum Dock {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
    /// Position libre (px depuis le coin haut-gauche de la zone de note).
    Floating { x: f32, y: f32 },
}

/// Résultat d'un toucher sur un outil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapResult {
    /// L'outil est devenu actif (les popovers se ferment).
    Activated,
    /// L'outil était actif : basculer son plateau.
    ToggleTray,
    /// Bascule (règle, loupe, enregistrement) ou menu (insérer) : pas de changement d'outil.
    Toggled(ToolKind),
    Unknown,
}

/// Boîte à outils.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Toolbox {
    pub slots: Vec<ToolInstance>,
    pub hidden: Vec<ToolInstance>,
    pub active: u32,
    /// Outil précédent (double-tap du Pencil, retour après la gomme temporaire).
    pub last_active: Option<u32>,
    pub dock: Dock,
    pub next_id: u32,
    /// Copie de travail de l'écran de personnalisation.
    #[serde(skip)]
    pub customising: Option<(Vec<ToolInstance>, Vec<ToolInstance>, u32)>,
}

fn default_presets(kind: ToolKind) -> Vec<Preset> {
    let p = |rgb: u32, width: f32| Preset { color: Color::from_u24(rgb), width, stroke: StrokeKind::Fixed };
    match kind {
        ToolKind::Pen => vec![p(0x000000, 2.0), p(0x1724cb, 2.0), p(0xe14e41, 2.0)],
        ToolKind::Pencil => vec![p(0x3c3c3c, 2.0), p(0x969696, 3.0)],
        ToolKind::Highlighter => vec![p(0xfff600, 12.0), p(0x5ac561, 12.0), p(0xea33ce, 12.0)],
        ToolKind::Calligraphy => vec![p(0x000000, 4.0), p(0x5b2f8b, 4.0)],
        _ => Vec::new(),
    }
}

impl Toolbox {
    /// Boîte par défaut (ordre iPad : stylo, crayon, surligneur, gomme, texte, sélection,
    /// médias, micro | main, puis loupe, ruban, règle, laser, commentaire, plume, formes).
    pub fn new(c: &InkConstants) -> Self {
        let visible = [
            ToolKind::Pen,
            ToolKind::Pencil,
            ToolKind::Highlighter,
            ToolKind::Eraser,
            ToolKind::Text,
            ToolKind::Lasso,
            ToolKind::Shapes,
            ToolKind::Insert,
            ToolKind::Record,
            ToolKind::Hand,
            ToolKind::ZoomView,
            ToolKind::Tape,
            ToolKind::Ruler,
            ToolKind::Laser,
            ToolKind::Calligraphy,
        ];
        let hidden = [ToolKind::Comment];
        let mut next_id = 1;
        let mut mk = |k: ToolKind| {
            let t = ToolInstance { id: next_id, kind: k, label: k.label().into(), style: ToolStyle::default_for(k, c), presets: default_presets(k) };
            next_id += 1;
            t
        };
        let slots: Vec<_> = visible.iter().map(|k| mk(*k)).collect();
        let hidden: Vec<_> = hidden.iter().map(|k| mk(*k)).collect();
        Toolbox { active: slots[0].id, slots, hidden, last_active: None, dock: Dock::Top, next_id, customising: None }
    }

    pub fn get(&self, id: u32) -> Option<&ToolInstance> {
        self.slots.iter().chain(self.hidden.iter()).find(|t| t.id == id)
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut ToolInstance> {
        self.slots.iter_mut().chain(self.hidden.iter_mut()).find(|t| t.id == id)
    }

    pub fn active(&self) -> &ToolInstance {
        self.get(self.active).unwrap_or(&self.slots[0])
    }

    pub fn active_kind(&self) -> ToolKind {
        self.active().kind
    }

    fn set_active(&mut self, id: u32) {
        if id != self.active {
            self.last_active = Some(self.active);
            self.active = id;
        }
    }

    /// Toucher l'outil `id`.
    pub fn tap(&mut self, id: u32) -> TapResult {
        let Some(t) = self.get(id) else { return TapResult::Unknown };
        let kind = t.kind;
        if !kind.is_selectable() {
            return TapResult::Toggled(kind);
        }
        if id == self.active {
            return if kind.has_tray() { TapResult::ToggleTray } else { TapResult::Activated };
        }
        self.set_active(id);
        TapResult::Activated
    }

    /// Active la première instance visible d'un type (raccourcis lettres). Renvoie vrai si changé.
    pub fn activate_kind(&mut self, kind: ToolKind) -> bool {
        match self.slots.iter().find(|t| t.kind == kind).map(|t| t.id) {
            Some(id) => {
                self.set_active(id);
                true
            }
            None => false,
        }
    }

    /// Retour à l'outil précédent (double-tap).
    pub fn swap_last(&mut self) {
        if let Some(l) = self.last_active.filter(|l| self.get(*l).is_some()) {
            self.set_active(l);
        }
    }

    /// ⌘1…⌘9 : n-ième outil **sélectionnable** de la barre (n à partir de 1).
    pub fn shortcut(&mut self, n: usize) -> bool {
        let id = self.slots.iter().filter(|t| t.kind.is_selectable()).nth(n.saturating_sub(1)).map(|t| t.id);
        match id {
            Some(id) if n >= 1 => {
                self.set_active(id);
                true
            }
            _ => false,
        }
    }

    /// Raccourcis lettres du Desktop/Web (hors saisie de texte) : V H T P ⇧P E C R O D Y A L.
    pub fn letter_shortcut(&mut self, letter: char, shift: bool) -> bool {
        let shape = |k: ShapeKind| (ToolKind::Shapes, Some(k));
        let (kind, sk) = match (letter.to_ascii_lowercase(), shift) {
            ('v', _) => (ToolKind::Lasso, None),
            ('h', _) => (ToolKind::Hand, None),
            ('t', _) => (ToolKind::Text, None),
            ('p', false) => (ToolKind::Pen, None),
            ('p', true) => (ToolKind::Highlighter, None),
            ('e', _) => (ToolKind::Eraser, None),
            ('c', _) => (ToolKind::Comment, None),
            ('r', _) => shape(ShapeKind::Rectangle),
            ('o', _) => shape(ShapeKind::Ellipse),
            ('d', _) => shape(ShapeKind::Diamond),
            ('y', _) => shape(ShapeKind::Triangle),
            ('a', _) => shape(ShapeKind::Arrow),
            ('l', _) => shape(ShapeKind::Line),
            _ => return false,
        };
        let ok = self.activate_kind(kind);
        if let (true, Some(k)) = (ok, sk) {
            self.set_shape(k);
        }
        ok
    }

    /// Choisit la forme de l'outil Formes actif (ou du premier). La flèche n'est jamais retenue
    /// comme « dernière forme » de l'emplacement : elle est utilisée une fois puis on revient à la
    /// forme précédente (voir [`Toolbox::shape_used`]).
    pub fn set_shape(&mut self, k: ShapeKind) {
        let id = if self.active_kind() == ToolKind::Shapes { Some(self.active) } else { self.slots.iter().find(|t| t.kind == ToolKind::Shapes).map(|t| t.id) };
        if let Some(t) = id.and_then(|id| self.get_mut(id)) {
            t.style.shape = k;
        }
    }

    /// Forme dessinée : si c'était une flèche, l'emplacement revient à la dernière autre forme.
    pub fn shape_used(&mut self, last_non_arrow: ShapeKind) {
        if let Some(t) = self.slots.iter_mut().find(|t| t.kind == ToolKind::Shapes && t.style.shape == ShapeKind::Arrow) {
            t.style.shape = last_non_arrow;
        }
    }

    /// Instance qui reçoit les réglages d'encre : l'outil actif s'il trace, sinon le surligneur.
    pub fn ink_target(&self) -> Option<u32> {
        if self.active_kind().is_ink() || self.active_kind() == ToolKind::Shapes {
            Some(self.active)
        } else {
            self.slots.iter().chain(self.hidden.iter()).find(|t| t.kind == ToolKind::Highlighter).map(|t| t.id)
        }
    }

    /// Applique une couleur ; renvoie l'instance modifiée.
    pub fn set_color(&mut self, c: Color) -> Option<u32> {
        let id = self.ink_target()?;
        self.get_mut(id)?.style.color = c.opaque();
        Some(id)
    }

    /// Applique une largeur (pt).
    pub fn set_width(&mut self, w: f32) -> Option<u32> {
        let id = self.ink_target()?;
        self.get_mut(id)?.style.width = w;
        Some(id)
    }

    pub fn set_stroke(&mut self, s: StrokeKind) -> Option<u32> {
        let id = self.ink_target()?;
        self.get_mut(id)?.style.stroke = s;
        Some(id)
    }

    pub fn set_stabilization(&mut self, id: u32, v: f32) {
        if let Some(t) = self.get_mut(id) {
            t.style.stabilization = v.clamp(0.0, 1.0);
        }
    }

    /// Instance gomme visée : active si c'est une gomme, sinon la première gomme.
    fn eraser_target(&self) -> Option<u32> {
        if self.active_kind() == ToolKind::Eraser {
            Some(self.active)
        } else {
            self.slots.iter().chain(self.hidden.iter()).find(|t| t.kind == ToolKind::Eraser).map(|t| t.id)
        }
    }

    pub fn set_eraser(&mut self, mode: EraserMode, size: f32) {
        if let Some(t) = self.eraser_target().and_then(|id| self.get_mut(id)) {
            t.style.eraser = mode;
            t.style.width = size;
        }
    }

    pub fn set_select_mode(&mut self, m: SelectMode) {
        let id = if self.active_kind() == ToolKind::Lasso { Some(self.active) } else { self.slots.iter().find(|t| t.kind == ToolKind::Lasso).map(|t| t.id) };
        if let Some(t) = id.and_then(|id| self.get_mut(id)) {
            t.style.select = m;
        }
    }

    pub fn set_style(&mut self, id: u32, style: ToolStyle) {
        if let Some(t) = self.get_mut(id) {
            t.style = style;
        }
    }

    // ---- plateau de styles ----

    /// Ajoute le style courant de l'outil `id` à son plateau (8 au plus, sans doublon).
    pub fn add_preset(&mut self, id: u32) -> bool {
        let Some(t) = self.get_mut(id) else { return false };
        let p = Preset { color: t.style.color, width: t.style.width, stroke: t.style.stroke };
        if t.presets.contains(&p) || t.presets.len() >= MAX_PRESETS {
            return false;
        }
        t.presets.push(p);
        true
    }

    pub fn remove_preset(&mut self, id: u32, index: usize) {
        if let Some(t) = self.get_mut(id) {
            if index < t.presets.len() {
                t.presets.remove(index);
            }
        }
    }

    /// Applique le préréglage `index` à l'outil `id` (et l'active).
    pub fn apply_preset(&mut self, id: u32, index: usize) -> Option<Preset> {
        let t = self.get_mut(id)?;
        let p = *t.presets.get(index)?;
        t.style.color = p.color;
        t.style.width = p.width;
        t.style.stroke = p.stroke;
        if self.slots.iter().any(|t| t.id == id) {
            self.set_active(id);
        }
        Some(p)
    }

    // ---- personnalisation (copie de travail, validée par OK) ----

    pub fn begin_customise(&mut self) {
        self.customising = Some((self.slots.clone(), self.hidden.clone(), self.next_id));
    }

    fn work(&mut self) -> Option<&mut (Vec<ToolInstance>, Vec<ToolInstance>, u32)> {
        self.customising.as_mut()
    }

    /// Réordonne (indices dans la liste visible de travail).
    pub fn customise_move(&mut self, from: usize, to: usize) {
        if let Some((v, _, _)) = self.work() {
            if from < v.len() && to < v.len() {
                let t = v.remove(from);
                v.insert(to, t);
            }
        }
    }

    /// Duplique (stylo, crayon, surligneur, gomme, sélection) : la copie garde son style.
    pub fn customise_duplicate(&mut self, index: usize) -> bool {
        let Some((v, _, next)) = self.work() else { return false };
        let Some(src) = v.get(index).cloned() else { return false };
        if !src.kind.can_duplicate() {
            return false;
        }
        let n = v.iter().filter(|t| t.kind == src.kind).count() + 1;
        let copy = ToolInstance { id: *next, label: format!("{} {}", src.kind.label(), n), ..src };
        *next += 1;
        v.insert(index + 1, copy);
        true
    }

    /// Masque : l'outil passe dans « Outils masqués » (au moins un outil reste visible).
    pub fn customise_hide(&mut self, index: usize) {
        if let Some((v, h, _)) = self.work() {
            if index < v.len() && v.len() > 1 {
                h.push(v.remove(index));
            }
        }
    }

    /// Réaffiche un outil masqué en fin de barre.
    pub fn customise_unhide(&mut self, hidden_index: usize) {
        if let Some((v, h, _)) = self.work() {
            if hidden_index < h.len() {
                v.push(h.remove(hidden_index));
            }
        }
    }

    /// Liste de travail (visible, masqués) pour l'écran de personnalisation.
    pub fn customise_lists(&self) -> Option<(&[ToolInstance], &[ToolInstance])> {
        self.customising.as_ref().map(|(v, h, _)| (v.as_slice(), h.as_slice()))
    }

    /// « OK » : valide la copie de travail.
    pub fn customise_done(&mut self) {
        if let Some((v, h, next)) = self.customising.take() {
            self.slots = v;
            self.hidden = h;
            self.next_id = next;
            if !self.slots.iter().any(|t| t.id == self.active) {
                self.active = self.slots.iter().find(|t| t.kind.is_selectable()).map(|t| t.id).unwrap_or(self.slots[0].id);
            }
        }
    }

    /// Fermer sans OK : abandon.
    pub fn customise_cancel(&mut self) {
        self.customising = None;
    }

    /// Sérialisation persistée (`prefs`).
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Option<Self> {
        serde_json::from_str::<Toolbox>(s).ok().filter(|t| !t.slots.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tb() -> Toolbox {
        Toolbox::new(&InkConstants::default())
    }

    #[test]
    fn tap_activates_then_toggles_tray() {
        let mut t = tb();
        let hl = t.slots.iter().find(|s| s.kind == ToolKind::Highlighter).unwrap().id;
        assert_eq!(t.tap(hl), TapResult::Activated);
        assert_eq!(t.tap(hl), TapResult::ToggleTray);
        let ruler = t.slots.iter().find(|s| s.kind == ToolKind::Ruler).unwrap().id;
        assert_eq!(t.tap(ruler), TapResult::Toggled(ToolKind::Ruler));
        assert_eq!(t.active, hl, "la règle ne change pas l'outil");
    }

    #[test]
    fn color_goes_to_pen_only_when_pen_active() {
        let mut t = tb();
        let pen = t.slots[0].id;
        let red = Color::from_u24(0xe14e41);
        assert_eq!(t.set_color(red), Some(pen));
        t.activate_kind(ToolKind::Eraser);
        let target = t.set_color(Color::from_u24(0x5ac561)).unwrap();
        assert_eq!(t.get(target).unwrap().kind, ToolKind::Highlighter);
        assert_eq!(t.get(pen).unwrap().style.color, red, "le stylo garde sa couleur");
    }

    #[test]
    fn shortcuts_skip_non_selectable() {
        let mut t = tb();
        assert!(t.shortcut(8));
        // 1 stylo, 2 crayon, 3 surligneur, 4 gomme, 5 texte, 6 sélection, 7 formes, (insérer et
        // enregistrer sautés), 8 main.
        assert_eq!(t.active_kind(), ToolKind::Hand);
        assert!(t.letter_shortcut('p', true));
        assert_eq!(t.active_kind(), ToolKind::Highlighter);
        assert!(t.letter_shortcut('a', false));
        assert_eq!(t.active().style.shape, ShapeKind::Arrow);
        t.shape_used(ShapeKind::Rectangle);
        assert_eq!(t.active().style.shape, ShapeKind::Rectangle, "la flèche n'est pas retenue");
    }

    #[test]
    fn customise_duplicate_hide_unhide_done_cancel() {
        let mut t = tb();
        let n = t.slots.len();
        t.begin_customise();
        assert!(t.customise_duplicate(0));
        assert!(!t.customise_duplicate(5), "le texte (décalé par la copie) ne se duplique pas");
        t.customise_hide(2);
        t.customise_move(0, 3);
        t.customise_cancel();
        assert_eq!(t.slots.len(), n, "fermer sans OK abandonne");
        t.begin_customise();
        t.customise_duplicate(0);
        t.customise_hide(0);
        t.customise_unhide(t.customise_lists().unwrap().1.len() - 1);
        t.customise_done();
        assert_eq!(t.slots.len(), n + 1);
        assert_eq!(t.slots.last().unwrap().kind, ToolKind::Pen, "réaffiché en fin de barre");
        assert_eq!(t.slots[0].label, "Stylo 2");
        let json = t.to_json();
        assert_eq!(Toolbox::from_json(&json).unwrap().slots, t.slots);
    }

    #[test]
    fn presets_max_and_apply() {
        let mut t = tb();
        let pen = t.slots[0].id;
        t.set_width(5.0);
        assert!(t.add_preset(pen));
        assert!(!t.add_preset(pen), "pas de doublon");
        for i in 0..10 {
            t.set_width(1.0 + i as f32);
            t.add_preset(pen);
        }
        assert_eq!(t.get(pen).unwrap().presets.len(), MAX_PRESETS);
        let p = t.apply_preset(pen, 1).unwrap();
        assert_eq!(t.get(pen).unwrap().style.color, p.color);
        let b = t.active().brush(&InkConstants::default(), 1).unwrap();
        assert_eq!(b.width, p.width);
    }
}
