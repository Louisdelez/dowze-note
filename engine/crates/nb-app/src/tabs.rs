//! Notes ouvertes : onglets d'une fenêtre et sélecteur de notes (`39-multi-notes.md`).
//!
//! * [`NoteTabs`] : liste ordonnée des notes ouvertes dans une fenêtre, note active ; ouvrir une
//!   note déjà présente l'active, une nouvelle s'insère après l'onglet actif ; fermer active le
//!   voisin de droite (sinon de gauche) ; au plus [`MAX_TABS`] onglets (le plus ancien inactif
//!   sort).
//! * [`switcher_entries`] : notes proposées par le sélecteur (⌘K) — dernières ouvertes d'abord,
//!   puis dernières modifiées, filtrées par le texte saisi (titre ou extrait, sans casse).

use crate::store::LibraryStore;
use crate::types::{id_of, Id};

/// Nombre maximal d'onglets dans une fenêtre.
pub const MAX_TABS: usize = 12;
/// Nombre maximal d'entrées du sélecteur.
pub const SWITCHER_LIMIT: usize = 30;

/// Onglets des notes ouvertes d'une fenêtre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoteTabs {
    pub ids: Vec<Id>,
    pub active: Option<usize>,
    /// Ordre d'activation (le dernier est le plus récent) : choisit l'onglet à évincer.
    used: Vec<Id>,
}

impl NoteTabs {
    /// Ouvre (ou active) la note `id`. Renvoie l'onglet évincé s'il y en a un.
    pub fn open(&mut self, id: &str) -> Option<Id> {
        if let Some(i) = self.ids.iter().position(|x| x == id) {
            self.activate(i);
            return None;
        }
        let at = self.active.map(|a| a + 1).unwrap_or(self.ids.len()).min(self.ids.len());
        self.ids.insert(at, id.to_string());
        self.active = Some(at);
        self.touch(id);
        if self.ids.len() > MAX_TABS {
            // Le moins récemment utilisé, jamais l'actif.
            let victim = self.used.iter().find(|v| v.as_str() != id).cloned()?;
            self.close(&victim);
            return Some(victim);
        }
        None
    }

    fn touch(&mut self, id: &str) {
        self.used.retain(|x| x != id);
        self.used.push(id.to_string());
    }

    pub fn activate(&mut self, i: usize) {
        if i < self.ids.len() {
            self.active = Some(i);
            let id = self.ids[i].clone();
            self.touch(&id);
        }
    }

    /// Note active.
    pub fn active_id(&self) -> Option<&str> {
        self.active.and_then(|i| self.ids.get(i)).map(|s| s.as_str())
    }

    /// Ferme l'onglet `id` ; renvoie la note à afficher ensuite (voisine), ou `None` s'il n'en
    /// reste aucune.
    pub fn close(&mut self, id: &str) -> Option<Id> {
        let Some(i) = self.ids.iter().position(|x| x == id) else { return self.active_id().map(str::to_string) };
        self.ids.remove(i);
        self.used.retain(|x| x != id);
        if self.ids.is_empty() {
            self.active = None;
            return None;
        }
        let a = match self.active {
            Some(a) if a == i => i.min(self.ids.len() - 1),
            Some(a) if a > i => a - 1,
            Some(a) => a,
            None => 0,
        };
        self.active = Some(a);
        self.active_id().map(str::to_string)
    }

    /// Déplace un onglet (glisser dans la barre).
    pub fn move_tab(&mut self, from: usize, to: usize) {
        if from >= self.ids.len() || to >= self.ids.len() || from == to {
            return;
        }
        let active = self.active_id().map(str::to_string);
        let id = self.ids.remove(from);
        self.ids.insert(to, id);
        self.active = active.and_then(|a| self.ids.iter().position(|x| *x == a));
    }

    /// Retire les notes qui n'existent plus (supprimées dans une autre fenêtre).
    pub fn retain(&mut self, keep: impl Fn(&str) -> bool) {
        let active = self.active_id().map(str::to_string);
        self.ids.retain(|x| keep(x));
        self.used.retain(|x| keep(x));
        self.active = active.and_then(|a| self.ids.iter().position(|x| *x == a)).or(if self.ids.is_empty() { None } else { Some(0) });
    }
}

/// Entrée du sélecteur de notes.
#[derive(Clone, Debug, PartialEq)]
pub struct SwitcherEntry {
    pub id: Id,
    pub title: String,
    pub subtitle: String,
}

/// Notes proposées par le sélecteur : dernières ouvertes, puis dernières modifiées, hors
/// corbeille, filtrées par `query` (titre ou extrait, sans casse).
pub fn switcher_entries<S: LibraryStore>(lib: &crate::LibraryController<S>, query: &str) -> Vec<SwitcherEntry> {
    let filter = nb_store::NoteFilter { workspace: Some(lib.workspace), ..Default::default() };
    let mut notes = lib.store.notes(&filter, nb_store::NoteSort::default()).unwrap_or_default();
    notes.sort_by_key(|n| std::cmp::Reverse((n.last_opened.unwrap_or(0), n.updated_at)));
    let q = query.trim().to_lowercase();
    notes
        .into_iter()
        .filter(|n| q.is_empty() || n.title.to_lowercase().contains(&q) || n.preview.to_lowercase().contains(&q))
        .take(SWITCHER_LIMIT)
        .map(|n| {
            let folder = n.organizer.and_then(|o| lib.organizer(&id_of(o)).map(|x| x.title.clone())).unwrap_or_else(|| "Non classée".into());
            let title = if n.title.is_empty() { "Sans titre".to_string() } else { n.title.clone() };
            SwitcherEntry { id: id_of(n.id), title, subtitle: format!("{folder} · {}", crate::library::format_date(n.updated_at, crate::now_ms(), true)) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_open_close_and_evict() {
        let mut t = NoteTabs::default();
        t.open("a");
        t.open("b");
        t.open("c");
        assert_eq!(t.ids, ["a", "b", "c"]);
        t.activate(0);
        t.open("d");
        assert_eq!(t.ids, ["a", "d", "b", "c"], "nouvel onglet après l'actif");
        assert_eq!(t.active_id(), Some("d"));
        assert_eq!(t.open("b"), None);
        assert_eq!(t.active_id(), Some("b"), "note déjà ouverte : activée");
        assert_eq!(t.close("b").as_deref(), Some("c"), "voisin de droite");
        assert_eq!(t.close("c").as_deref(), Some("d"), "sinon de gauche");
        t.move_tab(0, 1);
        assert_eq!(t.ids, ["d", "a"]);
        assert_eq!(t.active_id(), Some("d"));
        for i in 0..MAX_TABS {
            t.open(&format!("n{i}"));
        }
        assert_eq!(t.ids.len(), MAX_TABS);
        assert!(!t.ids.iter().any(|x| x == "a"), "le moins récemment utilisé sort");
        t.retain(|x| x != "n3");
        assert!(!t.ids.iter().any(|x| x == "n3"));
        assert!(t.active.is_some());
        let mut u = NoteTabs::default();
        u.open("x");
        assert_eq!(u.close("x"), None);
        assert_eq!(u.active, None);
    }

    #[test]
    fn switcher_orders_by_last_opened_and_filters() {
        let srv = crate::store::memory_server();
        let mut lib = crate::LibraryController::new(srv.client()).unwrap();
        let a = lib.create_note(None).unwrap();
        let b = lib.create_note(None).unwrap();
        lib.rename_note(&a, "Algèbre linéaire").unwrap();
        lib.rename_note(&b, "Biologie cellulaire").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        lib.touch_opened(&a);
        let all = switcher_entries(&lib, "");
        assert_eq!(all.first().map(|e| e.id.as_str()), Some(a.as_str()), "dernière ouverte d'abord");
        let f = switcher_entries(&lib, "BIO");
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].title, "Biologie cellulaire");
        assert!(f[0].subtitle.starts_with("Non classée"));
    }
}
