//! Contrôleur de la bibliothèque (`04-bibliotheque.md`, `05-menu-note.md`, `06-menu-dossier.md`,
//! `etats-ui.md` §3) au-dessus d'un [`LibraryStore`].
//!
//! Le contrôleur ne dessine rien : il tient l'état (collection, recherche, sélection multiple,
//! renommage en place) et produit un [`LibraryView`] que chaque coquille affiche tel quel.

use std::collections::{BTreeMap, BTreeSet};

use nb_model::ids::Uuid;
use nb_store::{NoteFilter, NoteSort, NoteSummary, Organizer, OrganizerKind, SortKey, TrashFilter};

use crate::prefs::{NotesView, Prefs, SortBy};
use crate::store::{LibraryStore, NoteStore, StoreResult};
use crate::types::{id_of, new_uuid, uuid_of, Color, Id};

/// Notes « Récentes » : les 10 dernières ouvertes.
pub const RECENTS_LIMIT: usize = 10;
/// Purge de la corbeille après 30 jours.
pub const TRASH_DAYS: i64 = 30;
pub const DAY_MS: i64 = 86_400_000;
/// Titre limité à 200 caractères.
pub const TITLE_MAX: usize = 200;
/// Profondeur maximale : racine + 5 sous-niveaux.
pub const MAX_DEPTH: usize = 6;
/// Préfixe d'identifiant des collections d'étiquettes (`tag:…`).
const TAG_PREFIX: &str = "tag:";
/// Clés de réglage des étiquettes par note (`note-tags/<id>`).
const TAGS_SETTING_PREFIX: &str = "note-tags/";
const TAG_MAX_CHARS: usize = 32;
const TAGS_MAX: usize = 24;

/// Découpe une saisie d'étiquettes séparées par des virgules (ou points-virgules), retire le
/// `#` initial et les doublons (sans tenir compte de la casse).
pub fn parse_tags(input: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in input.split([',', '，', ';', '；', '\n']) {
        let t = raw.trim().trim_start_matches('#').trim();
        if t.is_empty() {
            continue;
        }
        let t: String = t.chars().take(TAG_MAX_CHARS).collect();
        if !out.iter().any(|x| x.to_lowercase() == t.to_lowercase()) {
            out.push(t);
            if out.len() >= TAGS_MAX {
                break;
            }
        }
    }
    out
}

/// Collection affichée.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Collection {
    #[default]
    All,
    Recents,
    Favorites,
    Unfiled,
    /// Supprimées récemment.
    Trash,
    /// Notes partagées par d'autres comptes (espaces `SharedWithMe`, remplis par la synchronisation).
    Shared,
    /// Notes portant une étiquette (identifiant `tag:<nom>`).
    Tag(String),
    Folder(Id),
}

impl Collection {
    /// Collection d'après l'identifiant d'une ligne de la barre latérale (`all`, `recents`,
    /// `favorites`, `unfiled`, `trash`, `shared`, sinon identifiant de dossier).
    pub fn from_id(id: &str) -> Collection {
        match id {
            "all" => Collection::All,
            "recents" => Collection::Recents,
            "favorites" => Collection::Favorites,
            "unfiled" => Collection::Unfiled,
            "trash" => Collection::Trash,
            "shared" => Collection::Shared,
            other if other.starts_with(TAG_PREFIX) => Collection::Tag(other[TAG_PREFIX.len()..].to_string()),
            other => Collection::Folder(other.to_string()),
        }
    }

    /// Clé du catalogue (`nb-i18n`) du titre ; vide pour un dossier.
    pub fn title_key(&self) -> &'static str {
        match self {
            Collection::All => "library-all-notes",
            Collection::Recents => "library-recents",
            Collection::Favorites => "library-favorites",
            Collection::Unfiled => "library-unfiled",
            Collection::Trash => "library-trash",
            Collection::Shared => "library-shared-with-me",
            Collection::Tag(_) | Collection::Folder(_) => "",
        }
    }

    /// Titre dans la langue de l'interface.
    pub fn title(&self) -> String {
        match self {
            Collection::Tag(t) => t.clone(),
            _ => match self.title_key() {
                "" => String::new(),
                k => crate::i18n::t(k),
            },
        }
    }
}

/// Type de ligne de la barre latérale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Collection,
    Header,
    Folder,
    Subject,
    Divider,
}

/// Ligne de la barre latérale.
#[derive(Clone, Debug, PartialEq)]
pub struct SidebarRow {
    /// Identifiant (dossier) ou nom de collection (`all`, `recents`, `favorites`, `unfiled`, `trash`).
    pub id: Id,
    pub kind: RowKind,
    pub title: String,
    pub emoji: String,
    pub color: Option<Color>,
    pub depth: u32,
    /// Notes directement dans ce dossier (sans les sous-dossiers).
    pub count: u32,
    pub expanded: bool,
    pub has_children: bool,
    pub selected: bool,
    /// Renommage en place en cours.
    pub renaming: bool,
}

/// Carte de note.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteCard {
    pub id: Id,
    pub title: String,
    /// Nom du dossier (ou « Non classée »).
    pub folder: String,
    pub folder_color: Option<Color>,
    pub date_label: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub favorite: bool,
    pub selected: bool,
    pub page_count: u32,
    /// Corbeille : jours restants avant purge.
    pub days_left: Option<u32>,
    /// Étiquettes de la note.
    pub tags: Vec<String>,
    /// Recherche : extraits surlignés (`nb-search`), vide hors recherche.
    pub snippets: Vec<crate::search::SnippetView>,
}

/// État vide affiché à la place de la liste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmptyState {
    /// « Vos notes et imports apparaîtront ici. »
    NoNotes,
    /// « {dossier} ne contient aucune note. »
    EmptyFolder(String),
    NoSearchResults,
    EmptyTrash,
    NoFavorites,
    NoRecents,
}

impl EmptyState {
    pub fn message(&self) -> String {
        match self {
            EmptyState::NoNotes => crate::i18n::t("library-empty-all"),
            EmptyState::EmptyFolder(n) => crate::i18n::t_args("library-empty-folder", &[("name", n.into())]),
            EmptyState::NoSearchResults => crate::i18n::t("library-empty-search"),
            EmptyState::EmptyTrash => crate::i18n::t("library-empty-trash"),
            EmptyState::NoFavorites => crate::i18n::t("library-empty-favorites"),
            EmptyState::NoRecents => crate::i18n::t("library-empty-recents"),
        }
    }
}

/// Vue complète de la bibliothèque.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryView {
    pub rows: Vec<SidebarRow>,
    pub collection: Collection,
    pub title: String,
    pub notes: Vec<NoteCard>,
    pub view: NotesView,
    pub sort_by: SortBy,
    pub ascending: bool,
    /// `None` = recherche fermée ; `Some("")` = ouverte vide.
    pub query: Option<String>,
    /// Dossiers trouvés par la recherche (affichés avant les notes).
    pub folder_results: Vec<SidebarRow>,
    pub recent_searches: Vec<String>,
    pub select_mode: bool,
    pub selected_count: usize,
    pub empty: Option<EmptyState>,
    pub total_notes: usize,
    pub trash_count: usize,
}

/// Position d'un dépôt de dossier sur un autre (tiers supérieur / central / inférieur).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropPosition {
    Before,
    Inside,
    After,
}

/// Contrôleur.
pub struct LibraryController<S: LibraryStore> {
    pub store: S,
    pub prefs: Prefs,
    pub workspace: Uuid,
    pub collection: Collection,
    pub query: Option<String>,
    pub select_mode: bool,
    pub selected: BTreeSet<Id>,
    pub renaming: Option<Id>,
    organizers: Vec<Organizer>,
    /// Étiquettes locales par note (réglages `note-tags/<id>`).
    tags: BTreeMap<Uuid, Vec<String>>,
    cache: Option<LibraryView>,
    /// Langue dans laquelle `cache` a été construit : une vue contient des libellés déjà
    /// traduits (collections, dossiers, dates, notes sans titre), à refaire si la langue change.
    cache_locale: Option<&'static str>,
    pub revision: u64,
    /// Recherche plein texte de la bibliothèque.
    pub search: crate::search::SearchService,
}

fn sort_of(by: SortBy, asc: bool) -> NoteSort {
    let key = match by {
        SortBy::Name => SortKey::Title,
        SortBy::Modified => SortKey::Updated,
        SortBy::Created => SortKey::Created,
    };
    NoteSort { key, ascending: asc }
}

fn org_color(o: &Organizer) -> Option<Color> {
    o.color.as_deref().and_then(Color::parse_hex)
}

fn load_tags<S: LibraryStore>(store: &S) -> BTreeMap<Uuid, Vec<String>> {
    let mut out = BTreeMap::new();
    for (key, value) in store.settings_with_prefix(TAGS_SETTING_PREFIX).unwrap_or_default() {
        let Some(id) = key.strip_prefix(TAGS_SETTING_PREFIX).and_then(uuid_of) else { continue };
        let tags = serde_json::from_slice::<Vec<String>>(&value).unwrap_or_default();
        if !tags.is_empty() {
            out.insert(id, tags);
        }
    }
    out
}

impl<S: LibraryStore> LibraryController<S> {
    /// Ouvre la bibliothèque : espace privé, préférences, purge de la corbeille (> 30 jours).
    pub fn new(store: S) -> StoreResult<Self> {
        let workspace = store.private_workspace()?;
        let prefs = store.setting(Prefs::KEY)?.map(|b| Prefs::from_bytes(&b)).unwrap_or_default();
        let mut c = LibraryController {
            store,
            prefs,
            workspace,
            collection: Collection::All,
            query: None,
            select_mode: false,
            selected: BTreeSet::new(),
            renaming: None,
            organizers: Vec::new(),
            tags: BTreeMap::new(),
            cache: None,
            cache_locale: None,
            revision: 0,
            search: crate::search::SearchService::default(),
        };
        c.search = crate::search::SearchService::load(&c.store);
        c.purge_old_trash(crate::now_ms())?;
        c.reload()?;
        Ok(c)
    }

    fn changed(&mut self) {
        self.cache = None;
        self.cache_locale = None;
        self.revision += 1;
    }

    /// Étiquettes d'une note.
    pub fn tags_of(&self, id: &str) -> Vec<String> {
        uuid_of(id).and_then(|u| self.tags.get(&u).cloned()).unwrap_or_default()
    }

    /// Remplace les étiquettes d'une note (« travail, urgent »). Vide la clé si aucune.
    pub fn set_tags(&mut self, id: &str, input: &str) -> StoreResult<()> {
        let Some(uuid) = uuid_of(id) else { return Ok(()) };
        let tags = parse_tags(input);
        let key = format!("{TAGS_SETTING_PREFIX}{}", id_of(uuid));
        if tags.is_empty() {
            self.tags.remove(&uuid);
            let _ = self.store.delete_setting(&key);
        } else {
            self.tags.insert(uuid, tags.clone());
            self.store.set_setting(&key, &serde_json::to_vec(&tags).unwrap_or_default())?;
        }
        self.after_write();
        Ok(())
    }

    /// Vrai si la note est en favori.
    pub fn is_favorite(&self, id: &str) -> bool {
        self.summary(id).is_some_and(|n| n.favorite)
    }

    /// Relit les organiseurs (après un changement local ou une diffusion).
    pub fn reload(&mut self) -> StoreResult<()> {
        self.organizers = self.store.organizers()?;
        self.tags = load_tags(&self.store);
        self.changed();
        Ok(())
    }

    pub fn save_prefs(&mut self) {
        let _ = self.store.set_setting(Prefs::KEY, &self.prefs.to_bytes());
        self.changed();
    }

    /// Traite les diffusions des autres fenêtres. Renvoie vrai si la vue a changé.
    pub fn poll(&mut self) -> bool {
        let ev = self.store.poll_events();
        let lib = ev.iter().any(|e| matches!(e, crate::store::StoreEvent::LibraryChanged | crate::store::StoreEvent::ThumbnailUpdated(_)));
        if lib {
            self.search.library_changed();
            let _ = self.reload();
            self.prefs = self.store.setting(Prefs::KEY).ok().flatten().map(|b| Prefs::from_bytes(&b)).unwrap_or_else(|| self.prefs.clone());
        }
        lib
    }

    /// Travail au repos de la recherche (indexation des notes sans document, persistance).
    /// Renvoie vrai s'il reste du travail.
    pub fn search_idle(&mut self, now: i64) -> bool
    where
        S: NoteStore,
    {
        let more = self.search.idle(&self.store, self.workspace, now);
        if self.query.is_some() {
            self.changed();
        }
        more
    }

    fn after_write(&mut self) {
        self.store.announce_library_changed();
        let _ = self.reload();
    }

    // ------------------------------------------------------------------ organiseurs

    pub fn organizer(&self, id: &str) -> Option<&Organizer> {
        let u = uuid_of(id)?;
        self.organizers.iter().find(|o| o.id == u)
    }

    fn children(&self, parent: Option<Uuid>) -> Vec<&Organizer> {
        let mut v: Vec<&Organizer> = self.organizers.iter().filter(|o| o.parent == parent && o.workspace == self.workspace).collect();
        v.sort_by(|a, b| a.sibling_order.total_cmp(&b.sibling_order).then(a.title.to_lowercase().cmp(&b.title.to_lowercase())));
        v
    }

    fn depth_of(&self, id: Uuid) -> usize {
        let mut d = 0;
        let mut cur = self.organizers.iter().find(|o| o.id == id);
        while let Some(o) = cur {
            d += 1;
            cur = o.parent.and_then(|p| self.organizers.iter().find(|x| x.id == p));
            if d > 64 {
                break;
            }
        }
        d
    }

    fn descendants(&self, id: Uuid) -> Vec<Uuid> {
        let mut out = Vec::new();
        let mut stack = vec![id];
        while let Some(x) = stack.pop() {
            for c in self.organizers.iter().filter(|o| o.parent == Some(x)) {
                out.push(c.id);
                stack.push(c.id);
            }
        }
        out
    }

    /// Crée un dossier (ou sujet / séparateur) « Dossier sans titre » en renommage immédiat,
    /// en tête des enfants du parent. Refusé au-delà de 6 niveaux.
    pub fn create_folder(&mut self, parent: Option<&str>, kind: OrganizerKind) -> StoreResult<Option<Id>> {
        let title = crate::i18n::t(match kind {
            OrganizerKind::Divider => "library-untitled-divider",
            OrganizerKind::Subject => "library-untitled-subject",
            OrganizerKind::Folder => "library-untitled-folder",
        });
        let id = self.create_named_folder(parent, kind, &title)?;
        if let Some(id) = &id {
            self.begin_rename_folder(id);
        }
        Ok(id)
    }

    /// Création après confirmation : aucun dossier provisoire dans le stockage ni dans la synchro.
    pub fn create_named_folder(&mut self, parent: Option<&str>, kind: OrganizerKind, title: &str) -> StoreResult<Option<Id>> {
        let title = title.trim();
        if title.is_empty() {
            return Ok(None);
        }
        let parent = match parent {
            Some(id) => {
                let Some(o) = self.organizer(id) else { return Ok(None) };
                if o.workspace != self.workspace || self.depth_of(o.id) >= MAX_DEPTH {
                    return Ok(None);
                }
                Some(o.id)
            }
            None => None,
        };
        let first = self.children(parent).first().map(|o| o.sibling_order).unwrap_or(1000.0);
        let o = Organizer {
            id: new_uuid(),
            kind,
            title: title.chars().take(TITLE_MAX).collect(),
            parent,
            workspace: self.workspace,
            color: (kind == OrganizerKind::Subject).then(|| "#1d8582".into()),
            emoji: None,
            locked: false,
            sibling_order: first - 500.0,
            updated_at: crate::now_ms(),
        };
        self.store.put_organizer(&o)?;
        if let Some(p) = parent {
            let ps = id_of(p);
            if !self.prefs.expanded.contains(&ps) {
                self.prefs.expanded.push(ps);
                self.save_prefs();
            }
        }
        self.after_write();
        Ok(Some(id_of(o.id)))
    }

    /// Renomme (doublons autorisés ; vide refusé).
    pub fn rename_folder(&mut self, id: &str, title: &str) -> StoreResult<bool> {
        self.cancel_rename_folder();
        let t = title.trim();
        let Some(mut o) = self.organizer(id).cloned() else { return Ok(false) };
        if t.is_empty() {
            return Ok(false);
        }
        if t == o.title {
            return Ok(true);
        }
        o.title = t.chars().take(TITLE_MAX).collect();
        o.updated_at = crate::now_ms();
        self.store.put_organizer(&o)?;
        self.after_write();
        Ok(true)
    }

    /// « Modifier le dossier » : une couleur remplace l'émoji et inversement.
    pub fn edit_folder(&mut self, id: &str, title: &str, color: Option<Color>, emoji: Option<String>) -> StoreResult<()> {
        let Some(mut o) = self.organizer(id).cloned() else { return Ok(()) };
        if !title.trim().is_empty() {
            o.title = title.trim().chars().take(TITLE_MAX).collect();
        }
        match (color, emoji.filter(|e| !e.trim().is_empty())) {
            (_, Some(e)) => {
                o.emoji = Some(e);
                o.color = None;
            }
            (Some(c), None) => {
                o.color = Some(c.to_hex());
                o.emoji = None;
            }
            (None, None) => {}
        }
        o.updated_at = crate::now_ms();
        self.store.put_organizer(&o)?;
        self.after_write();
        Ok(())
    }

    /// Nombre de notes touchées par la suppression d'un dossier (décompte récursif).
    pub fn folder_delete_count(&self, id: &str) -> usize {
        let Some(u) = uuid_of(id) else { return 0 };
        let mut ids = self.descendants(u);
        ids.push(u);
        self.store
            .notes(&NoteFilter { workspace: Some(self.workspace), ..Default::default() }, NoteSort::default())
            .map(|v| v.iter().filter(|n| n.organizer.is_some_and(|o| ids.contains(&o))).count())
            .unwrap_or(0)
    }

    /// Notes possédées, pour les portes de l'offre (`max_notes`, `BillingController::view`) :
    /// notes de l'espace privé, **corbeille comprise** (même règle que le serveur, qui compte
    /// les notes non purgées). Les notes des espaces partagés ne comptent pas ici.
    pub fn owned_note_count(&self) -> i64 {
        self.store
            .notes(&NoteFilter { workspace: Some(self.workspace), trash: TrashFilter::All, ..Default::default() }, NoteSort::default())
            .map(|v| v.len() as i64)
            .unwrap_or(0)
    }

    /// Supprime un dossier et ses sous-dossiers ; leurs notes vont dans « Supprimées récemment ».
    pub fn delete_folder(&mut self, id: &str) -> StoreResult<()> {
        let Some(u) = uuid_of(id) else { return Ok(()) };
        let now = crate::now_ms();
        let mut ids = self.descendants(u);
        ids.push(u);
        for n in self.store.notes(&NoteFilter { workspace: Some(self.workspace), ..Default::default() }, NoteSort::default())? {
            if n.organizer.is_some_and(|o| ids.contains(&o)) {
                let mut n = n;
                n.deleted_at = Some(now);
                n.updated_at = now;
                self.store.put_note(&n)?;
            }
        }
        for o in ids.iter().rev() {
            self.store.delete_organizer(*o, now)?;
        }
        if matches!(&self.collection, Collection::Folder(f) if uuid_of(f).is_some_and(|f| ids.contains(&f))) {
            self.collection = Collection::All;
        }
        self.after_write();
        Ok(())
    }

    /// Déplace un dossier (glisser dans l'arbre). Refuse les cycles et la profondeur > 6.
    pub fn move_folder(&mut self, id: &str, target: &str, pos: DropPosition) -> StoreResult<bool> {
        let (Some(u), Some(t)) = (uuid_of(id), uuid_of(target)) else { return Ok(false) };
        if u == t || self.descendants(u).contains(&t) {
            return Ok(false);
        }
        let Some(target_o) = self.organizers.iter().find(|o| o.id == t).cloned() else { return Ok(false) };
        let Some(mut o) = self.organizers.iter().find(|o| o.id == u).cloned() else { return Ok(false) };
        let (parent, order) = match pos {
            DropPosition::Inside => (Some(t), self.children(Some(t)).last().map(|c| c.sibling_order + 1000.0).unwrap_or(1000.0)),
            DropPosition::Before | DropPosition::After => {
                let sib = self.children(target_o.parent);
                let i = sib.iter().position(|s| s.id == t).unwrap_or(0);
                let neighbour = if pos == DropPosition::Before { i.checked_sub(1).and_then(|j| sib.get(j)) } else { sib.get(i + 1) };
                let a = target_o.sibling_order;
                let b = neighbour.map(|n| n.sibling_order).unwrap_or(if pos == DropPosition::Before { a - 1000.0 } else { a + 1000.0 });
                (target_o.parent, (a + b) / 2.0)
            }
        };
        let sub_depth = self.descendants(u).iter().map(|d| self.depth_of(*d)).max().unwrap_or(0).saturating_sub(self.depth_of(u));
        let new_depth = parent.map(|p| self.depth_of(p)).unwrap_or(0) + 1 + sub_depth;
        if new_depth > MAX_DEPTH {
            return Ok(false);
        }
        o.parent = parent;
        o.sibling_order = order;
        o.updated_at = crate::now_ms();
        self.store.put_organizer(&o)?;
        self.after_write();
        Ok(true)
    }

    pub fn toggle_expanded(&mut self, id: &str) {
        if let Some(i) = self.prefs.expanded.iter().position(|e| e == id) {
            self.prefs.expanded.remove(i);
        } else {
            self.prefs.expanded.push(id.to_string());
        }
        self.save_prefs();
    }

    pub fn begin_rename_folder(&mut self, id: &str) {
        self.renaming = Some(id.to_string());
        self.changed();
    }

    /// Annule le renommage en place sans modifier le dossier.
    pub fn cancel_rename_folder(&mut self) {
        if self.renaming.take().is_some() {
            self.changed();
        }
    }

    // ------------------------------------------------------------------ navigation

    pub fn select_collection(&mut self, c: Collection) {
        self.collection = c;
        self.selected.clear();
        self.select_mode = false;
        self.changed();
    }

    /// Ouvre la recherche (sans vider une requête existante) ou la ferme (`None`).
    pub fn set_query(&mut self, q: Option<String>) {
        self.query = match (q, &self.query) {
            (Some(new), _) => Some(new),
            (None, _) => None,
        };
        self.changed();
    }

    /// Valide la recherche : mémorisée dans les 5 recherches récentes.
    pub fn commit_search(&mut self) {
        if let Some(q) = self.query.clone() {
            self.prefs.push_recent_search(&q);
            self.save_prefs();
        }
    }

    pub fn remove_recent_search(&mut self, q: &str) {
        self.prefs.recent_searches.remove(q);
        self.save_prefs();
    }

    /// Ouvre le dossier et révèle son chemin. Seul le chevron replie un dossier déjà ouvert.
    pub fn open_folder(&mut self, id: &str) {
        let Some(folder) = self.organizer(id).filter(|o| o.workspace == self.workspace) else { return };
        let mut current = if self.organizers.iter().any(|o| o.parent == Some(folder.id)) { Some(folder.id) } else { folder.parent };
        let before = self.prefs.expanded.len();
        for _ in 0..MAX_DEPTH {
            let Some(u) = current else { break };
            let key = id_of(u);
            if !self.prefs.expanded.contains(&key) {
                self.prefs.expanded.push(key);
            }
            current = self.organizers.iter().find(|o| o.id == u).and_then(|o| o.parent);
        }
        if self.prefs.expanded.len() != before {
            self.save_prefs();
        }
        self.query = None;
        self.select_collection(Collection::Folder(id.to_string()));
    }

    /// Choisir un dossier dans les résultats ferme la recherche.
    pub fn pick_folder_result(&mut self, id: &str) {
        self.open_folder(id);
    }

    pub fn set_sort(&mut self, by: SortBy, ascending: bool) {
        self.prefs.sort_by = by;
        self.prefs.sort_ascending = ascending;
        self.save_prefs();
    }

    pub fn set_view(&mut self, v: NotesView) {
        self.prefs.notes_view = v;
        self.save_prefs();
    }

    // ------------------------------------------------------------------ sélection multiple

    pub fn set_select_mode(&mut self, on: bool) {
        self.select_mode = on;
        if !on {
            self.selected.clear();
        }
        self.changed();
    }

    pub fn toggle_selected(&mut self, id: &str) {
        if !self.selected.remove(id) {
            self.selected.insert(id.to_string());
        }
        self.select_mode = true;
        self.changed();
    }

    pub fn select_all(&mut self) {
        let ids: Vec<Id> = self.view().notes.iter().map(|n| n.id.clone()).collect();
        self.selected = ids.into_iter().collect();
        self.select_mode = true;
        self.changed();
    }

    pub fn deselect_all(&mut self) {
        self.selected.clear();
        self.changed();
    }

    /// Cibles d'une action de la barre de sélection (ou la note seule hors sélection).
    pub fn targets(&self, id: Option<&str>) -> Vec<Id> {
        match id {
            Some(i) if !self.selected.contains(i) => vec![i.to_string()],
            _ => self.selected.iter().cloned().collect(),
        }
    }

    // ------------------------------------------------------------------ notes

    fn summary(&self, id: &str) -> Option<NoteSummary> {
        uuid_of(id).and_then(|u| self.store.note(u).ok().flatten())
    }

    /// Titre par défaut (« Note sans titre » ou titre daté selon les réglages).
    pub fn default_title(&self, now: i64) -> String {
        if self.prefs.dated_titles {
            crate::i18n::t_args("library-dated-note", &[("date", format_date(now, now, false).into())])
        } else {
            crate::i18n::t("library-untitled-note")
        }
    }

    /// Enregistre une note importée (résumé déjà rempli).
    pub fn add_imported(&mut self, mut n: NoteSummary) -> StoreResult<Id> {
        n.workspace = self.workspace;
        if let Collection::Folder(f) = &self.collection {
            n.organizer = uuid_of(f);
        }
        self.store.put_note(&n)?;
        self.after_write();
        Ok(id_of(n.id))
    }

    /// Note ouverte (récentes).
    pub fn touch_opened(&mut self, id: &str) {
        if let Some(mut n) = self.summary(id) {
            n.last_opened = Some(crate::now_ms());
            let _ = self.store.put_note(&n);
            self.after_write();
        }
    }

    /// Met à jour titre, nombre de pages et date de modification depuis l'éditeur.
    pub fn note_edited(&mut self, id: &str, title: &str, pages: u32) {
        if let Some(mut n) = self.summary(id) {
            n.title = title.chars().take(TITLE_MAX).collect();
            n.page_count = pages;
            n.updated_at = crate::now_ms();
            let _ = self.store.put_note(&n);
            self.after_write();
        }
    }

    /// Renomme (200 caractères au plus, vide → « Note sans titre »).
    pub fn rename_note(&mut self, id: &str, title: &str) -> StoreResult<()> {
        if let Some(mut n) = self.summary(id) {
            let t = title.trim();
            n.title = if t.is_empty() { crate::i18n::t("library-untitled-note") } else { t.chars().take(TITLE_MAX).collect() };
            n.updated_at = crate::now_ms();
            self.store.put_note(&n)?;
            self.after_write();
        }
        Ok(())
    }

    /// Duplique (« Titre (copie) », contenu recopié) ; renvoie les nouveaux identifiants.
    pub fn duplicate(&mut self, ids: &[Id]) -> StoreResult<Vec<Id>> {
        let mut out = Vec::new();
        let now = crate::now_ms();
        for id in ids {
            if let Some(src) = self.summary(id) {
                let mut n = src.clone();
                n.id = new_uuid();
                n.title = crate::i18n::t_args("library-copy-title", &[("title", src.title.as_str().into())]).chars().take(TITLE_MAX).collect();
                n.created_at = now;
                n.updated_at = now;
                n.favorite = false;
                n.last_opened = None;
                self.store.put_note(&n)?;
                self.store.copy_content(src.id, n.id)?;
                if let Ok(Some(png)) = self.store.thumbnail(src.id) {
                    let _ = self.store.put_thumbnail(n.id, png, nb_model::ids::SiteId(0), 0);
                }
                out.push(id_of(n.id));
            }
        }
        self.after_write();
        Ok(out)
    }

    /// Favori : bascule (si plusieurs, tous deviennent favoris sauf s'ils le sont déjà tous).
    pub fn toggle_favorite(&mut self, ids: &[Id]) -> StoreResult<()> {
        let notes: Vec<NoteSummary> = ids.iter().filter_map(|i| self.summary(i)).collect();
        let all_fav = notes.iter().all(|n| n.favorite);
        for mut n in notes {
            n.favorite = !all_fav;
            self.store.put_note(&n)?;
        }
        self.after_write();
        Ok(())
    }

    /// Met à la corbeille (Supprimées récemment, 30 jours).
    pub fn trash(&mut self, ids: &[Id]) -> StoreResult<()> {
        let now = crate::now_ms();
        for id in ids {
            if let Some(mut n) = self.summary(id) {
                n.deleted_at = Some(now);
                n.updated_at = now;
                self.store.put_note(&n)?;
            }
            self.selected.remove(id);
        }
        self.after_write();
        Ok(())
    }

    /// Récupère : la note revient dans « Non classées » si son dossier n'existe plus.
    pub fn restore(&mut self, ids: &[Id]) -> StoreResult<()> {
        let now = crate::now_ms();
        for id in ids {
            if let Some(mut n) = self.summary(id) {
                n.deleted_at = None;
                n.updated_at = now;
                if n.organizer.is_some_and(|o| !self.organizers.iter().any(|x| x.id == o)) {
                    n.organizer = None;
                }
                self.store.put_note(&n)?;
            }
            self.selected.remove(id);
        }
        self.after_write();
        Ok(())
    }

    /// Suppression définitive.
    pub fn purge(&mut self, ids: &[Id]) -> StoreResult<()> {
        for id in ids {
            if let Some(u) = uuid_of(id) {
                self.store.purge_note(u)?;
                self.search.remove_note(u, crate::now_ms());
            }
            self.selected.remove(id);
        }
        self.after_write();
        Ok(())
    }

    pub fn empty_trash(&mut self) -> StoreResult<()> {
        let ids: Vec<Id> = self.store.notes(&NoteFilter { trash: TrashFilter::Trashed, ..Default::default() }, NoteSort::default())?.iter().map(|n| id_of(n.id)).collect();
        self.purge(&ids)
    }

    fn purge_old_trash(&mut self, now: i64) -> StoreResult<()> {
        for n in self.store.notes(&NoteFilter { trash: TrashFilter::Trashed, ..Default::default() }, NoteSort::default())? {
            if n.deleted_at.is_some_and(|d| now - d >= TRASH_DAYS * DAY_MS) {
                self.store.purge_note(n.id)?;
            }
        }
        Ok(())
    }

    /// Déplace des notes vers un dossier (`None` = non classées).
    pub fn move_notes(&mut self, ids: &[Id], folder: Option<&str>) -> StoreResult<()> {
        let f = folder.and_then(uuid_of);
        for id in ids {
            if let Some(mut n) = self.summary(id) {
                n.organizer = f;
                self.store.put_note(&n)?;
            }
        }
        self.selected.clear();
        self.select_mode = false;
        self.after_write();
        Ok(())
    }

    /// Glisser-déposer : une note sur un dossier ; si elle fait partie de la sélection, toute la
    /// sélection se déplace.
    pub fn drop_note(&mut self, note: &str, folder: Option<&str>) -> StoreResult<()> {
        let ids = self.targets(Some(note));
        self.move_notes(&ids, folder)
    }

    // ------------------------------------------------------------------ vue

    /// Vue courante (mise en cache jusqu'au prochain changement).
    pub fn view(&mut self) -> LibraryView {
        let locale = crate::i18n::locale();
        if self.cache_locale != Some(locale) {
            self.cache = None;
            self.cache_locale = None;
        }
        if let Some(v) = &self.cache {
            return v.clone();
        }
        // Recherche plein texte (titres, texte, PDF, écriture…), notes hors corbeille.
        let hits = match self.query.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            Some(q) => {
                let live: BTreeSet<Uuid> = self.store.notes(&NoteFilter { workspace: Some(self.workspace), ..Default::default() }, NoteSort::default()).unwrap_or_default().iter().map(|n| n.id).collect();
                Some(self.search.search(q, 200, |id| live.contains(&id)))
            }
            None => None,
        };
        let v = self.build_view(hits);
        self.cache_locale = Some(locale);
        self.cache = Some(v.clone());
        v
    }

    fn build_view(&self, hits: Option<Vec<crate::search::SearchHitView>>) -> LibraryView {
        let now = crate::now_ms();
        let all = self.store.notes(&NoteFilter { workspace: Some(self.workspace), ..Default::default() }, NoteSort::default()).unwrap_or_default();
        let trash = self.store.notes(&NoteFilter { workspace: Some(self.workspace), trash: TrashFilter::Trashed, ..Default::default() }, NoteSort::default()).unwrap_or_default();
        let mut counts: BTreeMap<Uuid, u32> = BTreeMap::new();
        for n in &all {
            if let Some(o) = n.organizer {
                *counts.entry(o).or_default() += 1;
            }
        }
        let sel_folder = match &self.collection {
            Collection::Folder(f) => uuid_of(f),
            _ => None,
        };
        // --- barre latérale
        let mut rows = Vec::new();
        let coll = |id: &str, title: &str, c: Collection, count: usize| SidebarRow {
            id: id.into(),
            kind: RowKind::Collection,
            title: title.into(),
            emoji: String::new(),
            color: None,
            depth: 0,
            count: count as u32,
            expanded: false,
            has_children: false,
            selected: self.collection == c,
            renaming: false,
        };
        rows.push(coll("all", &Collection::All.title(), Collection::All, all.len()));
        rows.push(coll("recents", &Collection::Recents.title(), Collection::Recents, 0));
        rows.push(coll("favorites", &Collection::Favorites.title(), Collection::Favorites, all.iter().filter(|n| n.favorite).count()));
        rows.push(coll("unfiled", &Collection::Unfiled.title(), Collection::Unfiled, all.iter().filter(|n| n.organizer.is_none()).count()));
        rows.push(SidebarRow { kind: RowKind::Header, ..coll("folders", &crate::i18n::t("library-folders"), Collection::Trash, 0) });
        let mut rows_tree = Vec::new();
        self.push_tree(None, 0, &counts, &mut rows_tree);
        for r in &mut rows_tree {
            r.selected = sel_folder.is_some_and(|s| uuid_of(&r.id) == Some(s));
        }
        rows.extend(rows_tree);
        // Étiquettes : un groupe dans la barre latérale, trié par nom, avec le nombre de notes.
        let mut tag_counts: BTreeMap<String, (String, usize)> = BTreeMap::new();
        for n in &all {
            if let Some(tags) = self.tags.get(&n.id) {
                for t in tags {
                    let entry = tag_counts.entry(t.to_lowercase()).or_insert_with(|| (t.clone(), 0));
                    entry.1 += 1;
                }
            }
        }
        let mut tags_header = SidebarRow { kind: RowKind::Header, ..coll("tags", &crate::i18n::t("desktop-library-tags"), Collection::Trash, 0) };
        tags_header.selected = false;
        rows.push(tags_header);
        for (key, (name, count)) in tag_counts {
            let id = format!("{TAG_PREFIX}{key}");
            rows.push(coll(&id, &name, Collection::Tag(key), count));
        }
        // Partagées avec moi : notes des espaces `SharedWithMe` (affichée s'il y en a).
        let shared_ws = self.store.shared_workspaces().unwrap_or_default();
        let shared: Vec<NoteSummary> = if shared_ws.is_empty() {
            Vec::new()
        } else {
            self.store.notes(&NoteFilter::default(), NoteSort::default()).unwrap_or_default().into_iter().filter(|n| shared_ws.contains(&n.workspace)).collect()
        };
        if !shared.is_empty() || self.collection == Collection::Shared {
            rows.push(coll("shared", &Collection::Shared.title(), Collection::Shared, shared.len()));
        }
        rows.push(coll("trash", &Collection::Trash.title(), Collection::Trash, trash.len()));
        if let Some(h) = rows.iter_mut().find(|r| r.kind == RowKind::Header) {
            h.selected = false;
        }

        // --- notes de la collection
        let sort = sort_of(self.prefs.sort_by, self.prefs.sort_ascending);
        let q = self.query.as_deref().map(str::trim).filter(|q| !q.is_empty());
        let mut filter = NoteFilter { workspace: Some(self.workspace), ..Default::default() };
        let searching = q.is_some();
        if let Some(q) = q {
            filter.text = Some(q.to_string());
        } else {
            match &self.collection {
                Collection::All | Collection::Recents => {}
                Collection::Favorites => filter.favorites_only = true,
                Collection::Unfiled => filter.organizer = Some(None),
                Collection::Trash => filter.trash = TrashFilter::Trashed,
                Collection::Shared => filter.workspace = None,
                Collection::Tag(_) => {}
                Collection::Folder(f) => filter.organizer = Some(uuid_of(f)),
            }
        }
        let mut list = self.store.notes(&filter, sort).unwrap_or_default();
        if !searching && self.collection == Collection::Shared {
            list.retain(|n| shared_ws.contains(&n.workspace));
        }
        // Recherche : notes trouvées par `nb-search` d'abord (par pertinence), puis les titres
        // trouvés par le stockage qui ne seraient pas encore indexés.
        if let Some(h) = &hits {
            let by_id: BTreeMap<Uuid, NoteSummary> = all.iter().map(|n| (n.id, n.clone())).collect();
            let mut ranked: Vec<NoteSummary> = h.iter().filter_map(|x| uuid_of(&x.id).and_then(|u| by_id.get(&u).cloned())).collect();
            for n in list {
                if !ranked.iter().any(|r| r.id == n.id) {
                    ranked.push(n);
                }
            }
            list = ranked;
        }
        if let Collection::Tag(tag) = &self.collection {
            let tag = tag.to_lowercase();
            list.retain(|n| self.tags.get(&n.id).is_some_and(|tags| tags.iter().any(|t| t.to_lowercase() == tag)));
        }
        if !searching && self.collection == Collection::Recents {
            list.retain(|n| n.last_opened.is_some());
            list.sort_by_key(|n| std::cmp::Reverse(n.last_opened));
            list.truncate(RECENTS_LIMIT);
        }
        let folder_of = |n: &NoteSummary| n.organizer.and_then(|o| self.organizers.iter().find(|x| x.id == o));
        let notes: Vec<NoteCard> = list
            .iter()
            .map(|n| {
                let f = folder_of(n);
                NoteCard {
                    id: id_of(n.id),
                    title: if n.title.is_empty() { crate::i18n::t("library-untitled-note") } else { n.title.clone() },
                    folder: f.map(|f| f.title.clone()).unwrap_or_else(|| crate::i18n::t("library-unfiled-one")),
                    folder_color: f.and_then(org_color),
                    date_label: format_date(match self.prefs.sort_by {
                        SortBy::Created => n.created_at,
                        _ => n.updated_at,
                    }, now, true),
                    created_at: n.created_at,
                    updated_at: n.updated_at,
                    favorite: n.favorite,
                    selected: self.selected.contains(&id_of(n.id)),
                    page_count: n.page_count,
                    days_left: n.deleted_at.map(|d| ((d + TRASH_DAYS * DAY_MS - now).max(0) / DAY_MS) as u32),
                    tags: self.tags.get(&n.id).cloned().unwrap_or_default(),
                    snippets: hits.as_ref().and_then(|h| h.iter().find(|x| x.id == id_of(n.id))).map(|x| x.snippets.clone()).unwrap_or_default(),
                }
            })
            .collect();
        let folder_results: Vec<SidebarRow> = match q {
            Some(q) => {
                let ql = q.to_lowercase();
                self.organizers
                    .iter()
                    .filter(|o| o.title.to_lowercase().contains(&ql))
                    .map(|o| self.row_of(o, 0, &counts))
                    .collect()
            }
            None => Vec::new(),
        };
        let title = match (&self.collection, searching) {
            (_, true) => crate::i18n::t_args("library-search-results", &[("query", q.unwrap_or_default().into())]),
            (Collection::Tag(t), _) => format!("#{t}"),
            (Collection::Folder(f), _) => self.organizer(f).map(|o| o.title.clone()).unwrap_or_default(),
            (c, _) => c.title(),
        };
        let empty = if !notes.is_empty() {
            None
        } else if searching {
            Some(EmptyState::NoSearchResults)
        } else {
            Some(match &self.collection {
                Collection::Trash => EmptyState::EmptyTrash,
                Collection::Favorites => EmptyState::NoFavorites,
                Collection::Recents => EmptyState::NoRecents,
                Collection::Folder(_) => EmptyState::EmptyFolder(title.clone()),
                _ => EmptyState::NoNotes,
            })
        };
        LibraryView {
            rows,
            collection: self.collection.clone(),
            title,
            selected_count: self.selected.len(),
            notes,
            view: self.prefs.notes_view,
            sort_by: self.prefs.sort_by,
            ascending: self.prefs.sort_ascending,
            query: self.query.clone(),
            folder_results,
            recent_searches: self.prefs.recent_searches.items.clone(),
            select_mode: self.select_mode,
            empty,
            total_notes: all.len(),
            trash_count: trash.len(),
        }
    }

    fn row_of(&self, o: &Organizer, depth: u32, counts: &BTreeMap<Uuid, u32>) -> SidebarRow {
        let id = id_of(o.id);
        SidebarRow {
            kind: match o.kind {
                OrganizerKind::Folder => RowKind::Folder,
                OrganizerKind::Subject => RowKind::Subject,
                OrganizerKind::Divider => RowKind::Divider,
            },
            title: o.title.clone(),
            emoji: o.emoji.clone().unwrap_or_default(),
            color: org_color(o),
            depth,
            count: counts.get(&o.id).copied().unwrap_or(0),
            expanded: self.prefs.expanded.contains(&id),
            has_children: self.organizers.iter().any(|c| c.parent == Some(o.id)),
            selected: false,
            renaming: self.renaming.as_deref() == Some(id.as_str()),
            id,
        }
    }

    fn push_tree(&self, parent: Option<Uuid>, depth: u32, counts: &BTreeMap<Uuid, u32>, out: &mut Vec<SidebarRow>) {
        for o in self.children(parent) {
            let row = self.row_of(o, depth, counts);
            let expanded = row.expanded;
            out.push(row);
            if expanded {
                self.push_tree(Some(o.id), depth + 1, counts, out);
            }
        }
    }
}

/// Décalage du fuseau local par rapport à UTC (minutes), fixé par la coquille au démarrage.
static UTC_OFFSET_MINUTES: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// Fixe le décalage du fuseau horaire local (minutes à ajouter à UTC ; Paris en hiver : 60).
/// Les dates de la bibliothèque sont affichées dans ce fuseau.
pub fn set_utc_offset_minutes(m: i32) {
    UTC_OFFSET_MINUTES.store(m.clamp(-18 * 60, 18 * 60), std::sync::atomic::Ordering::Relaxed);
}

/// Décalage du fuseau local actuellement utilisé (minutes).
pub fn utc_offset_minutes() -> i32 {
    UTC_OFFSET_MINUTES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Date dans la langue de l'interface, heure locale : « aujourd'hui, 14:05 », « hier », sinon
/// « 12 janv. 2026 ».
pub fn format_date(ms: i64, now: i64, relative: bool) -> String {
    let off = utc_offset_minutes() as i64 * 60_000;
    let (ms, now) = (ms + off, now + off);
    let days = ms.div_euclid(DAY_MS);
    let today = now.div_euclid(DAY_MS);
    if relative && days == today {
        let m = ms.rem_euclid(DAY_MS) / 60_000;
        let time = crate::i18n::format_time((m / 60) as u32, (m % 60) as u32);
        return crate::i18n::t_args("relative-today-at", &[("time", time.into())]);
    }
    if relative && days == today - 1 {
        return crate::i18n::t("day-yesterday").to_lowercase();
    }
    // Jours depuis 1970-01-01 → date civile (algorithme de H. Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let weekday = (days + 3).rem_euclid(7) as u32 + 1;
    crate::i18n::format_date(y as i32, m as u32, d as u32, weekday, crate::i18n::DateStyle::Long)
}

impl<S: LibraryStore + crate::store::NoteStore> LibraryController<S> {
    /// Crée une note dans le dossier courant (ou non classée) ; renvoie son identifiant.
    pub fn create_note(&mut self, title: Option<&str>) -> StoreResult<Id> {
        let now = crate::now_ms();
        let mut n = NoteSummary::new(new_uuid(), self.workspace, title.map(str::to_string).unwrap_or_else(|| self.default_title(now)), now);
        if let Collection::Folder(f) = &self.collection {
            n.organizer = uuid_of(f);
        }
        if self.collection == Collection::Favorites {
            n.favorite = true;
        }
        n.last_opened = Some(now);
        // Première page écrite ici, à la création locale (jamais à l'ouverture : deux appareils
        // ouvrant la même note vide ajouteraient chacun la leur).
        let site = crate::store::NoteStore::allocate_site(&self.store);
        let ops = crate::editor::first_page_ops(n.id, site, self.prefs.default_paper, self.prefs.default_page_size);
        crate::store::NoteStore::append_ops(&self.store, n.id, ops)?;
        n.page_count = 1;
        self.store.put_note(&n)?;
        self.search.library_changed();
        self.after_write();
        Ok(id_of(n.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::memory_server;

    #[test]
    fn owned_note_count_includes_trash() {
        let srv = memory_server();
        let mut lib = LibraryController::new(srv.client()).unwrap();
        assert_eq!(lib.owned_note_count(), 0);
        let a = lib.create_note(None).unwrap();
        lib.create_note(None).unwrap();
        lib.trash(&[a]).unwrap();
        assert_eq!(lib.owned_note_count(), 2, "la corbeille compte, comme sur le serveur");
    }

    fn lib() -> (crate::store::Server, LibraryController<crate::store::Client>) {
        let srv = memory_server();
        let c = LibraryController::new(srv.client()).unwrap();
        (srv, c)
    }

    #[test]
    fn shared_with_me_collection() {
        use crate::store::StoreAccess;
        let (srv, mut l) = lib();
        l.create_note(None).unwrap();
        // Sans note partagée : pas de ligne « Partagées avec moi ».
        assert!(!l.view().rows.iter().any(|r| r.id == "shared"));
        // Espace d'un autre compte, rempli par la synchronisation.
        let ws = crate::types::new_uuid();
        let note = crate::types::new_uuid();
        let c = srv.client();
        c.call_store(move |s| {
            s.put_workspace(&nb_store::Workspace { id: ws, kind: nb_store::WorkspaceKind::SharedWithMe, name: "Partagées avec moi".into(), updated_at: 1 })?;
            s.put_note(&NoteSummary::new(note, ws, "Cours de Léa", 1))
        })
        .unwrap();
        l.reload().unwrap();
        let v = l.view();
        let row = v.rows.iter().find(|r| r.id == "shared").expect("ligne partagée");
        assert_eq!(row.count, 1);
        assert!(!row.title.is_empty());
        assert!(!v.notes.iter().any(|n| n.title == "Cours de Léa"), "pas dans « Toutes les notes »");
        l.select_collection(Collection::from_id("shared"));
        let v = l.view();
        assert_eq!(v.notes.len(), 1);
        assert_eq!(v.notes[0].title, "Cours de Léa");
        assert_eq!(Collection::from_id("trash"), Collection::Trash);
        assert_eq!(Collection::from_id("abc"), Collection::Folder("abc".into()));
    }

    #[test]
    fn date_format_local_offset() {
        // 2026-01-12 23:30 UTC ; « maintenant » = le même instant.
        let t = 1_768_260_600_000;
        assert_eq!(format_date_at(t, t, true, 0), "aujourd'hui, 23:30");
        // UTC+1 : déjà le 13 janvier, 00:30.
        assert_eq!(format_date_at(t, t, true, 60), "aujourd'hui, 00:30");
        assert_eq!(format_date_at(t, t + 30 * DAY_MS, true, 60), "13 janv. 2026");
        assert_eq!(format_date_at(t, t + 30 * DAY_MS, true, 0), "12 janv. 2026");
        // UTC−5 : 18:30 le 12 ; « maintenant » le 13 à 10:00 locales → hier.
        assert_eq!(format_date_at(t, t + 15 * 3_600_000 + 30 * 60_000, true, -300), "hier");
    }

    /// `format_date` sous un décalage donné (le décalage est global : on le rétablit à 0).
    fn format_date_at(ms: i64, now: i64, rel: bool, off: i32) -> String {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_utc_offset_minutes(off);
        let s = format_date(ms, now, rel);
        set_utc_offset_minutes(0);
        s
    }

    #[test]
    fn date_format() {
        // 2026-01-12 10:00 UTC
        let t = 1_768_212_000_000;
        assert_eq!(format_date(t, t + 30 * DAY_MS, true), "12 janv. 2026");
        assert_eq!(format_date(t, t + DAY_MS, true), "hier");
        assert!(format_date(t, t, true).starts_with("aujourd'hui"));
    }

    #[test]
    fn opening_a_folder_reveals_its_path_without_toggling_it() {
        let (srv, mut l) = lib();
        let a = l.create_named_folder(None, OrganizerKind::Folder, "Cours").unwrap().unwrap();
        let b = l.create_named_folder(Some(&a), OrganizerKind::Folder, "Sciences").unwrap().unwrap();
        let c = l.create_named_folder(Some(&b), OrganizerKind::Subject, "Chimie").unwrap().unwrap();
        l.toggle_expanded(&b);
        l.toggle_expanded(&a);
        l.set_query(Some("Chimie".into()));
        l.pick_folder_result(&c);
        let v = l.view();
        assert_eq!(v.query, None);
        assert_eq!(v.title, "Chimie");
        assert!(v.rows.iter().any(|r| r.id == c && r.selected && r.depth == 2 && !r.expanded));
        l.open_folder(&b);
        l.open_folder(&b);
        assert!(l.view().rows.iter().any(|r| r.id == b && r.selected && r.expanded));
        assert_eq!(l.prefs.expanded.len(), 2);
        l.toggle_expanded(&a);
        assert_eq!(l.collection, Collection::Folder(b.clone()));
        assert!(!l.view().rows.iter().any(|r| r.id == c));
        let mut reopened = LibraryController::new(srv.client()).unwrap();
        reopened.toggle_expanded(&a);
        assert!(reopened.view().rows.iter().any(|r| r.id == c));
    }

    #[test]
    fn folder_names_are_committed_only_when_valid() {
        let (_srv, mut l) = lib();
        assert_eq!(l.create_named_folder(None, OrganizerKind::Folder, "  ").unwrap(), None);
        assert_eq!(l.create_named_folder(Some("missing"), OrganizerKind::Folder, "Sous-dossier").unwrap(), None);
        assert!(l.organizers.is_empty());
        let id = l.create_named_folder(None, OrganizerKind::Folder, "  Cours  ").unwrap().unwrap();
        assert_eq!(l.renaming, None);
        l.begin_rename_folder(&id);
        assert!(l.view().rows.iter().any(|r| r.id == id && r.renaming));
        l.cancel_rename_folder();
        assert!(!l.view().rows.iter().any(|r| r.renaming));
        l.begin_rename_folder(&id);
        assert!(!l.rename_folder(&id, " ").unwrap());
        assert_eq!(l.renaming, None);
        assert_eq!(l.organizer(&id).unwrap().title, "Cours");
    }

    #[test]
    fn folders_notes_move_trash_restore() {
        let (_srv, mut l) = lib();
        let f = l.create_folder(None, OrganizerKind::Subject).unwrap().unwrap();
        assert_eq!(l.renaming.as_deref(), Some(f.as_str()), "renommage immédiat");
        l.rename_folder(&f, "Chimie").unwrap();
        l.edit_folder(&f, "Chimie", Some(Color::from_u24(0x4498f7)), None).unwrap();
        let sub = l.create_folder(Some(&f), OrganizerKind::Folder).unwrap().unwrap();
        let v = l.view();
        let row = v.rows.iter().find(|r| r.id == f).unwrap();
        assert_eq!(row.title, "Chimie");
        assert_eq!(row.color, Some(Color::from_u24(0x4498f7)));
        assert!(row.expanded && row.has_children);
        assert!(v.rows.iter().any(|r| r.id == sub && r.depth == 1));

        l.select_collection(Collection::Folder(f.clone()));
        let a = l.create_note(Some("TD 1")).unwrap();
        l.select_collection(Collection::All);
        let b = l.create_note(None).unwrap();
        assert_eq!(l.view().notes.len(), 2);
        l.drop_note(&b, Some(&f)).unwrap();
        l.select_collection(Collection::Folder(f.clone()));
        assert_eq!(l.view().notes.len(), 2);
        assert_eq!(l.view().rows.iter().find(|r| r.id == f).unwrap().count, 2);

        l.trash(std::slice::from_ref(&a)).unwrap();
        assert_eq!(l.view().notes.len(), 1);
        l.select_collection(Collection::Trash);
        let t = l.view();
        assert_eq!(t.notes.len(), 1);
        assert_eq!(t.notes[0].days_left, Some(29).max(t.notes[0].days_left));
        l.restore(std::slice::from_ref(&a)).unwrap();
        assert_eq!(l.view().empty, Some(EmptyState::EmptyTrash));

        // Supprimer le dossier : ses notes vont à la corbeille.
        assert_eq!(l.folder_delete_count(&f), 2);
        l.delete_folder(&f).unwrap();
        assert_eq!(l.view().notes.len(), 2);
        l.restore(&[a.clone(), b.clone()]).unwrap();
        l.select_collection(Collection::Unfiled);
        assert_eq!(l.view().notes.len(), 2, "restaurées dans Non classées");
    }

    #[test]
    fn sort_search_favorites_recents_multiselect() {
        let (srv, mut l) = lib();
        let x = l.create_note(Some("Biologie")).unwrap();
        let y = l.create_note(Some("Algèbre")).unwrap();
        let z = l.create_note(Some("Chimie organique")).unwrap();
        l.set_sort(SortBy::Name, true);
        let titles: Vec<String> = l.view().notes.iter().map(|n| n.title.clone()).collect();
        assert_eq!(titles, vec!["Algèbre", "Biologie", "Chimie organique"]);
        l.set_query(Some("chim".into()));
        assert_eq!(l.view().notes.len(), 1);
        l.commit_search();
        l.set_query(None);
        assert_eq!(l.view().recent_searches, vec!["chim"]);
        l.toggle_favorite(std::slice::from_ref(&x)).unwrap();
        l.select_collection(Collection::Favorites);
        assert_eq!(l.view().notes.len(), 1);
        l.select_collection(Collection::All);
        l.toggle_selected(&y);
        l.toggle_selected(&z);
        assert_eq!(l.view().selected_count, 2);
        let dups = l.duplicate(&l.targets(None)).unwrap();
        assert_eq!(dups.len(), 2);
        assert_eq!(l.view().notes.len(), 5);
        l.select_all();
        assert_eq!(l.view().selected_count, 5);
        l.set_select_mode(false);
        assert_eq!(l.view().selected_count, 0);
        l.touch_opened(&z);
        l.select_collection(Collection::Recents);
        assert_eq!(l.view().notes[0].id, z);
        // Les préférences (tri, recherches) sont persistées.
        let l2 = LibraryController::new(srv.client()).unwrap();
        assert_eq!(l2.prefs.sort_by, SortBy::Name);
    }

    #[test]
    fn tags_persist_filter_and_show_in_sidebar() {
        let (srv, mut l) = lib();
        let a = l.create_note(Some("Cours")).unwrap();
        let b = l.create_note(Some("Projet")).unwrap();
        l.set_tags(&a, " travail, #Urgent; travail ").unwrap();
        l.set_tags(&b, "Travail").unwrap();
        assert_eq!(l.tags_of(&a), vec!["travail", "Urgent"]);
        l.select_collection(Collection::Tag("TRAVAIL".into()));
        let v = l.view();
        assert_eq!(v.notes.len(), 2, "filtre d'étiquette insensible à la casse");
        assert_eq!(v.title, "#TRAVAIL");
        assert!(v.rows.iter().any(|r| r.id == "tag:travail" && r.count == 2));
        assert!(v.notes.iter().any(|n| n.id == a && n.tags.contains(&"Urgent".to_string())));
        l.set_tags(&a, "").unwrap();
        assert!(l.tags_of(&a).is_empty());
        assert_eq!(l.view().notes.len(), 1);
        let l2 = LibraryController::new(srv.client()).unwrap();
        assert_eq!(l2.tags_of(&b), vec!["Travail"]);
    }

    #[test]
    fn folder_moves_respect_depth_and_cycles() {
        let (_srv, mut l) = lib();
        let a = l.create_folder(None, OrganizerKind::Folder).unwrap().unwrap();
        let mut parent = a.clone();
        let mut chain = vec![a.clone()];
        for _ in 0..5 {
            parent = l.create_folder(Some(&parent), OrganizerKind::Folder).unwrap().unwrap();
            chain.push(parent.clone());
        }
        assert!(l.create_folder(Some(&parent), OrganizerKind::Folder).unwrap().is_none(), "6 niveaux au plus");
        assert!(!l.move_folder(&a, &chain[3], DropPosition::Inside).unwrap(), "pas de cycle");
        let b = l.create_folder(None, OrganizerKind::Folder).unwrap().unwrap();
        assert!(!l.move_folder(&b, &parent, DropPosition::Inside).unwrap(), "trop profond");
        assert!(l.move_folder(&b, &a, DropPosition::Before).unwrap());
        let roots: Vec<String> = l.view().rows.iter().filter(|r| r.depth == 0 && matches!(r.kind, RowKind::Folder)).map(|r| r.id.clone()).collect();
        assert_eq!(roots, vec![b, a]);
    }
}
