//! Préférences persistées (`library-persisted`, `recentColors`, `theme`, `layout`, réglages
//! de l'éditeur, boîte à outils). Stockées en JSON dans la table `setting` de `nb-store`.

use serde::{Deserialize, Serialize};

use crate::types::{Color, PageSize, PaperKind, Theme};

/// Liste « récents » : la plus récente en tête, sans doublon, bornée ; chaîne vide ignorée.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RecentList {
    pub items: Vec<String>,
}

impl RecentList {
    pub fn push(&mut self, value: &str, max: usize) {
        let v = value.trim();
        if v.is_empty() {
            return;
        }
        self.items.retain(|x| x != v);
        self.items.insert(0, v.to_string());
        self.items.truncate(max);
    }
    pub fn remove(&mut self, value: &str) {
        self.items.retain(|x| x != value);
    }
}

/// 5 recherches récentes au maximum.
pub const MAX_RECENT_SEARCHES: usize = 5;
/// 7 couleurs récentes au maximum.
pub const MAX_RECENT_COLORS: usize = 7;

/// Vue de la liste des notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NotesView {
    #[default]
    Grid,
    List,
}

/// Critère de tri des notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SortBy {
    Name,
    Modified,
    /// Défaut observé : date de création.
    #[default]
    Created,
}

/// Toutes les préférences de l'application.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: Theme,
    pub notes_view: NotesView,
    pub sort_by: SortBy,
    pub sort_ascending: bool,
    pub recent_searches: RecentList,
    /// Couleurs récentes en `#rrggbb` minuscules.
    pub recent_colors: RecentList,
    /// Dossiers dépliés (identifiants).
    pub expanded: Vec<String>,
    /// Bibliothèque visible à côté de l'éditeur.
    pub show_library_in_editor: bool,
    pub side_tray_width: f32,
    /// Largeur de la barre latérale de la bibliothèque (px).
    pub library_sidebar_width: f32,
    /// Barre latérale de la bibliothèque repliée.
    pub library_sidebar_collapsed: bool,
    /// Papier et format des nouvelles notes.
    pub default_paper: PaperKind,
    pub default_page_size: PageSize,
    /// Titre par défaut daté.
    pub dated_titles: bool,
    /// Reconnaissance des formes (tracer puis maintenir).
    pub shape_detection: bool,
    /// Lignes droites (tracer puis maintenir).
    pub straight_lines: bool,
    /// Stabilisation par défaut.
    pub stabilization: f32,
    /// Prédiction du trait.
    pub prediction: bool,
    /// Écrire avec la souris / le doigt (sinon le stylet seul écrit, la souris défile).
    pub draw_with_mouse: bool,
    /// Boîte à outils (JSON de [`crate::toolbox::Toolbox`]).
    pub toolbox: Option<String>,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            theme: Theme::Light,
            notes_view: NotesView::Grid,
            sort_by: SortBy::Created,
            sort_ascending: false,
            recent_searches: RecentList::default(),
            recent_colors: RecentList::default(),
            expanded: Vec::new(),
            show_library_in_editor: true,
            side_tray_width: crate::ui_state::SIDE_WIDTH_DEFAULT,
            library_sidebar_width: 260.0,
            library_sidebar_collapsed: false,
            default_paper: PaperKind::Lined,
            default_page_size: PageSize::Letter,
            dated_titles: false,
            shape_detection: true,
            straight_lines: true,
            stabilization: crate::toolbox::STABILIZATION[1],
            prediction: true,
            draw_with_mouse: true,
            toolbox: None,
        }
    }
}

impl Prefs {
    pub const KEY: &'static str = "dowzeNote.prefs";

    pub fn push_recent_color(&mut self, c: Color) {
        self.recent_colors.push(&c.to_hex(), MAX_RECENT_COLORS);
    }

    pub fn recent_colors(&self) -> Vec<Color> {
        self.recent_colors.items.iter().filter_map(|h| Color::parse_hex(h)).collect()
    }

    pub fn push_recent_search(&mut self, q: &str) {
        self.recent_searches.push(q, MAX_RECENT_SEARCHES);
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn from_bytes(b: &[u8]) -> Self {
        serde_json::from_slice(b).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recents_bounded_dedup() {
        let mut p = Prefs::default();
        for q in ["a", "b", "", "c", "a", "d", "e", "f"] {
            p.push_recent_search(q);
        }
        assert_eq!(p.recent_searches.items, vec!["f", "e", "d", "a", "c"]);
        for i in 0..10u32 {
            p.push_recent_color(Color::from_u24(i));
        }
        p.push_recent_color(Color::from_u24(5));
        assert_eq!(p.recent_colors.items.len(), 7);
        assert_eq!(p.recent_colors.items[0], "#000005");
        let back = Prefs::from_bytes(&p.to_bytes());
        assert_eq!(back, p);
        assert_eq!(Prefs::from_bytes(b"{\"theme\":\"Dark\"}").sort_by, SortBy::Created);
    }
}
