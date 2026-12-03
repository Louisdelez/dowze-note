//! Calculs de mise en page de la coquille iOS (sans UIKit).
//!
//! Les valeurs suivent les specs d'écran (`docs/specs/ecrans/04-bibliotheque.md`,
//! `10-editeur.md`, `11-boite-a-outils.md`, `23-gestionnaire-pages.md`) pour l'iPad, et une
//! adaptation « compacte » propre à Dowze Note pour l'iPhone et l'iPad en Slide Over / Split View
//! étroit (classe de taille horizontale compacte).

use nb_app::toolbox::Dock;

use crate::geometry::{Insets, Point, Rect, Size};

/// Appareil (`UIUserInterfaceIdiom`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Idiom {
    Phone,
    #[default]
    Pad,
    /// Mac (« Designed for iPad ») : traité comme un iPad.
    Mac,
}

/// Classe de taille (`UIUserInterfaceSizeClass`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SizeClass {
    Compact,
    #[default]
    Regular,
}

/// Environnement d'une scène, lu dans le `traitCollection` et la vue racine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Env {
    pub idiom: Idiom,
    /// Taille de la fenêtre (pt). Avec Stage Manager, c'est la fenêtre, pas l'écran.
    pub size: Size,
    pub h_class: SizeClass,
    pub v_class: SizeClass,
    /// Zone sûre.
    pub safe: Insets,
    /// Facteur Dynamic Type : taille du corps de texte ÷ 17 pt (1,0 = « Grand », réglage par
    /// défaut ; jusqu'à ≈ 3,1 en tailles d'accessibilité).
    pub text_scale: f64,
}

impl Default for Env {
    fn default() -> Self {
        Env { idiom: Idiom::Pad, size: Size::new(1180.0, 820.0), h_class: SizeClass::Regular, v_class: SizeClass::Regular, safe: Insets::new(24.0, 0.0, 20.0, 0.0), text_scale: 1.0 }
    }
}

impl Env {
    /// Agencement compact : iPhone, ou iPad dans une fenêtre étroite.
    pub fn is_compact(&self) -> bool {
        self.h_class == SizeClass::Compact
    }
    /// Facteur Dynamic Type borné pour les éléments graphiques (au-delà, le texte passe à la
    /// ligne mais les cartes ne grossissent plus).
    pub fn graphic_scale(&self) -> f64 {
        self.text_scale.clamp(0.8, 1.6)
    }
    pub fn landscape(&self) -> bool {
        self.size.w > self.size.h
    }
    /// Zone utile (fenêtre moins la zone sûre).
    pub fn safe_rect(&self) -> Rect {
        Rect::of_size(self.size).inset(self.safe)
    }
}

// ------------------------------------------------------------------ bibliothèque

/// Mode d'affichage du `UISplitViewController` (`UISplitViewControllerDisplayMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDisplay {
    /// Barre latérale à côté du contenu (iPad paysage, grandes fenêtres).
    OneBesideSecondary,
    /// Barre latérale par-dessus le contenu (iPad portrait).
    OneOverSecondary,
    /// Contenu seul (la barre s'ouvre par le bouton ou le balayage).
    SecondaryOnly,
}

/// Agencement de la bibliothèque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitLayout {
    pub display: SplitDisplay,
    /// Largeur préférée de la barre latérale (pt).
    pub sidebar_width: f64,
    /// Le `UISplitViewController` se replie en pile de navigation (iPhone, fenêtres étroites).
    pub collapsed: bool,
}

/// Largeur de fenêtre à partir de laquelle la barre latérale reste à côté du contenu.
pub const SIDEBAR_BESIDE_MIN_WIDTH: f64 = 1000.0;

/// Colonnes de la bibliothèque.
pub fn split_layout(env: &Env) -> SplitLayout {
    if env.is_compact() {
        return SplitLayout { display: SplitDisplay::SecondaryOnly, sidebar_width: env.size.w, collapsed: true };
    }
    // Barre de 280 à 360 pt selon Dynamic Type, jamais plus du tiers de la fenêtre.
    let w = (280.0 * env.graphic_scale().max(1.0)).clamp(280.0, 360.0).min(env.size.w / 3.0).max(240.0);
    let display = if env.size.w >= SIDEBAR_BESIDE_MIN_WIDTH { SplitDisplay::OneBesideSecondary } else { SplitDisplay::OneOverSecondary };
    SplitLayout { display, sidebar_width: w, collapsed: false }
}

/// Présentation des notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NotesPresentation {
    #[default]
    Grid,
    List,
}

/// Grille (ou liste) calculée pour une largeur de conteneur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridMetrics {
    pub columns: usize,
    pub item: Size,
    pub spacing: f64,
    pub insets: Insets,
}

/// Rapport hauteur / largeur d'une vignette (page Lettre US : 792 / 612).
pub const THUMB_ASPECT: f64 = 792.0 / 612.0;

/// Grille ou liste des notes.
pub fn notes_grid(container_width: f64, env: &Env, presentation: NotesPresentation) -> GridMetrics {
    let s = env.graphic_scale();
    let compact = env.is_compact();
    let margin = if compact { 16.0 } else { 24.0 };
    let spacing = if compact { 12.0 } else { 20.0 };
    let insets = Insets::new(12.0, margin, 24.0, margin);
    let avail = (container_width - margin * 2.0).max(1.0);
    match presentation {
        NotesPresentation::List => {
            // Une colonne ; ligne de 64 pt au corps par défaut, plus haute avec Dynamic Type.
            let h = (64.0 * env.text_scale.clamp(1.0, 2.4)).round();
            GridMetrics { columns: 1, item: Size::new(avail, h), spacing: 0.0, insets }
        }
        NotesPresentation::Grid => {
            let min_w = if compact { 140.0 } else { 168.0 } * s;
            let columns = (((avail + spacing) / (min_w + spacing)).floor() as usize).max(if compact { 2 } else { 1 });
            let w = ((avail - spacing * (columns as f64 - 1.0)) / columns as f64).floor();
            // Vignette + deux lignes (titre, date) dont la hauteur suit Dynamic Type.
            let text_h = (20.0 + 16.0) * env.text_scale.clamp(1.0, 2.4) + 8.0;
            GridMetrics { columns, item: Size::new(w, (w * THUMB_ASPECT + text_h).round()), spacing, insets }
        }
    }
}

/// Grille du gestionnaire de pages (vignettes plus petites, trois colonnes au moins sur iPad).
pub fn page_sorter_grid(container_width: f64, env: &Env) -> GridMetrics {
    let compact = env.is_compact();
    let margin = 16.0;
    let spacing = 14.0;
    let avail = (container_width - margin * 2.0).max(1.0);
    let min_w = if compact { 96.0 } else { 120.0 };
    let columns = (((avail + spacing) / (min_w + spacing)).floor() as usize).clamp(3, 8);
    let w = ((avail - spacing * (columns as f64 - 1.0)) / columns as f64).floor();
    let label_h = 22.0 * env.text_scale.clamp(1.0, 2.0);
    GridMetrics { columns, item: Size::new(w, (w * THUMB_ASPECT + label_h).round()), spacing, insets: Insets::new(16.0, margin, 24.0, margin) }
}

// ------------------------------------------------------------------ boîte à outils

/// Taille d'un bouton d'outil (cible tactile ≥ 44 pt, HIG).
pub const TOOL_BUTTON: f64 = 44.0;
/// Écart entre boutons.
pub const TOOL_GAP: f64 = 4.0;
/// Marge de la boîte à outils au bord de la zone de note.
pub const TOOLBOX_MARGIN: f64 = 12.0;
/// Distance au bord sous laquelle une boîte lâchée s'aimante à ce bord.
pub const DOCK_SNAP_DISTANCE: f64 = 96.0;

/// Orientation de la boîte.
pub fn toolbox_vertical(dock: Dock) -> bool {
    matches!(dock, Dock::Left | Dock::Right)
}

/// Taille de la boîte pour `n` boutons (+ une poignée de déplacement).
pub fn toolbox_size(n: usize, vertical: bool, env: &Env) -> Size {
    let b = TOOL_BUTTON * env.graphic_scale().clamp(1.0, 1.25);
    let len = (n as f64 + 1.0) * b + n as f64 * TOOL_GAP + 2.0 * 6.0;
    let thick = b + 12.0;
    if vertical {
        Size::new(thick, len)
    } else {
        Size::new(len, thick)
    }
}

/// Emplacement effectif : l'agencement compact (iPhone) force le bas, comme une barre d'outils.
pub fn effective_dock(dock: Dock, env: &Env) -> Dock {
    if env.is_compact() {
        Dock::Bottom
    } else {
        dock
    }
}

/// Cadre de la boîte dans la zone de note `area` (déjà réduite à la zone sûre). Si la boîte
/// est trop longue, elle est tronquée à la zone et défile.
pub fn toolbox_frame(area: Rect, dock: Dock, n: usize, env: &Env) -> Rect {
    let dock = effective_dock(dock, env);
    let vertical = toolbox_vertical(dock);
    let mut s = toolbox_size(n, vertical, env);
    let m = TOOLBOX_MARGIN;
    if vertical {
        s.h = s.h.min(area.h - 2.0 * m);
    } else {
        s.w = s.w.min(area.w - 2.0 * m);
    }
    let r = match dock {
        Dock::Top => Rect::new(area.x + (area.w - s.w) / 2.0, area.y + m, s.w, s.h),
        Dock::Bottom => Rect::new(area.x + (area.w - s.w) / 2.0, area.max_y() - m - s.h, s.w, s.h),
        Dock::Left => Rect::new(area.x + m, area.y + (area.h - s.h) / 2.0, s.w, s.h),
        Dock::Right => Rect::new(area.max_x() - m - s.w, area.y + (area.h - s.h) / 2.0, s.w, s.h),
        Dock::Floating { x, y } => Rect::new(area.x + x as f64, area.y + y as f64, s.w, s.h),
    };
    r.clamped_into(&area.inset(Insets::all(m.min(4.0))))
}

/// Emplacement choisi quand l'utilisateur lâche la boîte : bord le plus proche s'il est à moins
/// de [`DOCK_SNAP_DISTANCE`] (ou si la vitesse de lancer pointe vers lui), sinon flottante.
/// `center` est le centre de la boîte lâchée, `velocity` en pt/s.
pub fn snap_dock(area: Rect, center: Point, velocity: Point, size: Size, env: &Env) -> Dock {
    if env.is_compact() {
        return Dock::Bottom;
    }
    // Projection du lancer (décélération de 0,2 s, comme un défilement UIKit « normal »).
    let p = Point::new(center.x + velocity.x * 0.2, center.y + velocity.y * 0.2);
    let d = [
        (Dock::Top, p.y - area.y),
        (Dock::Bottom, area.max_y() - p.y),
        (Dock::Left, p.x - area.x),
        (Dock::Right, area.max_x() - p.x),
    ];
    let (best, dist) = d.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((Dock::Top, 0.0));
    if dist <= DOCK_SNAP_DISTANCE + size.h.min(size.w) / 2.0 {
        return best;
    }
    let r = Rect::new(center.x - size.w / 2.0, center.y - size.h / 2.0, size.w, size.h).clamped_into(&area);
    Dock::Floating { x: (r.x - area.x) as f32, y: (r.y - area.y) as f32 }
}

/// Zone de note visible une fois la boîte posée (le canevas n'est pas réduit : la boîte flotte
/// au-dessus ; ces marges servent au défilement « dans la zone visible » et au navigateur).
pub fn content_insets_for_toolbox(frame: Rect, area: Rect, dock: Dock) -> Insets {
    match dock {
        Dock::Top => Insets::new(frame.max_y() - area.y + 4.0, 0.0, 0.0, 0.0),
        Dock::Bottom => Insets::new(0.0, 0.0, area.max_y() - frame.y + 4.0, 0.0),
        Dock::Left => Insets::new(0.0, frame.max_x() - area.x + 4.0, 0.0, 0.0),
        Dock::Right => Insets::new(0.0, 0.0, 0.0, area.max_x() - frame.x + 4.0),
        Dock::Floating { .. } => Insets::default(),
    }
}

// ------------------------------------------------------------------ popovers

/// Popovers de l'éditeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopoverKind {
    /// Stylo, crayon, surligneur, plume (12).
    InkStyle,
    /// Gomme (13).
    Eraser,
    /// Sélection (14).
    Lasso,
    /// Formes (15).
    Shapes,
    /// Texte (16).
    Text,
    /// Insérer (17).
    Insert,
    /// Papier (09 / 19).
    Paper,
    /// Palette du Pencil (double-tap / pression).
    PencilPalette,
}

/// Taille préférée (`preferredContentSize`), agrandie avec Dynamic Type. Sur iPhone, les
/// popovers deviennent des feuilles (`UISheetPresentationController`, détente moyenne).
pub fn popover_size(kind: PopoverKind, env: &Env) -> Size {
    let s = env.text_scale.clamp(1.0, 1.5);
    let (w, h) = match kind {
        PopoverKind::InkStyle => (320.0, 360.0),
        PopoverKind::Eraser => (300.0, 220.0),
        PopoverKind::Lasso => (300.0, 200.0),
        PopoverKind::Shapes => (320.0, 260.0),
        PopoverKind::Text => (340.0, 300.0),
        PopoverKind::Insert => (300.0, 340.0),
        PopoverKind::Paper => (380.0, 460.0),
        PopoverKind::PencilPalette => (300.0, 132.0),
    };
    Size::new((w * s).min(env.size.w - 32.0), (h * s).min(env.size.h - 64.0))
}

/// Le popover doit-il s'adapter en feuille ? (iPhone et fenêtres compactes.)
pub fn popover_as_sheet(env: &Env) -> bool {
    env.is_compact() && env.idiom == Idiom::Phone
}

/// Éléments de la barre de navigation de l'éditeur, de droite à gauche, selon la largeur :
/// l'agencement compact replie les commandes secondaires dans le menu « ⋯ ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavItem {
    Undo,
    Redo,
    Record,
    PageSorter,
    Share,
    More,
}

pub fn editor_nav_items(env: &Env) -> (Vec<NavItem>, Vec<NavItem>) {
    if env.is_compact() {
        // (gauche après « retour », droite)
        (vec![NavItem::Undo], vec![NavItem::More, NavItem::Share])
    } else {
        (vec![NavItem::Undo, NavItem::Redo], vec![NavItem::More, NavItem::Share, NavItem::PageSorter, NavItem::Record])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phone() -> Env {
        Env { idiom: Idiom::Phone, size: Size::new(393.0, 852.0), h_class: SizeClass::Compact, v_class: SizeClass::Regular, safe: Insets::new(59.0, 0.0, 34.0, 0.0), text_scale: 1.0 }
    }

    #[test]
    fn split_by_width() {
        let pad = Env::default();
        assert_eq!(split_layout(&pad).display, SplitDisplay::OneBesideSecondary);
        let portrait = Env { size: Size::new(820.0, 1180.0), ..pad };
        assert_eq!(split_layout(&portrait).display, SplitDisplay::OneOverSecondary);
        assert!(split_layout(&phone()).collapsed);
        let big_type = Env { text_scale: 2.0, ..pad };
        assert_eq!(split_layout(&big_type).sidebar_width, 360.0);
    }

    #[test]
    fn grid_columns_follow_width_and_dynamic_type() {
        let pad = Env::default();
        let g = notes_grid(880.0, &pad, NotesPresentation::Grid);
        assert_eq!(g.columns, 4);
        assert!(g.item.w >= 168.0);
        let total = g.item.w * g.columns as f64 + g.spacing * (g.columns as f64 - 1.0) + g.insets.left + g.insets.right;
        assert!(total <= 880.0 + 0.5);
        let big = Env { text_scale: 1.6, ..pad };
        assert!(notes_grid(880.0, &big, NotesPresentation::Grid).columns < 4);
        assert_eq!(notes_grid(393.0, &phone(), NotesPresentation::Grid).columns, 2);
        let l = notes_grid(600.0, &pad, NotesPresentation::List);
        assert_eq!((l.columns, l.item.h), (1, 64.0));
    }

    #[test]
    fn toolbox_docks_and_snaps() {
        let env = Env::default();
        let area = Rect::new(0.0, 74.0, 1180.0, 726.0);
        let top = toolbox_frame(area, Dock::Top, 10, &env);
        assert!((top.center().x - 590.0).abs() < 1.0);
        assert_eq!(top.y, 74.0 + TOOLBOX_MARGIN);
        let left = toolbox_frame(area, Dock::Left, 10, &env);
        assert!(left.h > left.w);
        // Lâchée près du bord droit → aimantée à droite.
        let s = toolbox_size(10, false, &env);
        assert_eq!(snap_dock(area, Point::new(1150.0, 400.0), Point::default(), s, &env), Dock::Right);
        // Lâchée au milieu → flottante, à l'intérieur de la zone.
        match snap_dock(area, Point::new(590.0, 420.0), Point::default(), s, &env) {
            Dock::Floating { x, y } => {
                let r = toolbox_frame(area, Dock::Floating { x, y }, 10, &env);
                assert!(r.x >= area.x && r.max_x() <= area.max_x());
            }
            d => panic!("{d:?}"),
        }
        // Lancée vers le haut → en haut.
        assert_eq!(snap_dock(area, Point::new(590.0, 300.0), Point::new(0.0, -1500.0), s, &env), Dock::Top);
        // iPhone : toujours en bas.
        assert_eq!(effective_dock(Dock::Left, &phone()), Dock::Bottom);
        let f = toolbox_frame(Rect::of_size(phone().size).inset(phone().safe), Dock::Top, 12, &phone());
        assert!(f.w <= 393.0 - 2.0 * TOOLBOX_MARGIN + 0.5);
    }

    #[test]
    fn popovers_and_nav_items() {
        let env = Env::default();
        assert_eq!(popover_size(PopoverKind::InkStyle, &env), Size::new(320.0, 360.0));
        assert!(popover_as_sheet(&phone()));
        assert!(!popover_as_sheet(&env));
        assert!(editor_nav_items(&env).1.contains(&NavItem::PageSorter));
        assert!(!editor_nav_items(&phone()).1.contains(&NavItem::PageSorter));
        let ps = page_sorter_grid(700.0, &env);
        assert!(ps.columns >= 3);
    }
}
