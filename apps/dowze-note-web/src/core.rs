//! État global de l'onglet : contrôleurs de nb-app (bibliothèque, éditeur), exclusivités de
//! l'interface (`UiState`), PDF, messages. Les composants Dioxus lisent cet état et appellent
//! les actions ci-dessous ; [`refresh`] redessine l'interface (une fois par tâche).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use futures_channel::mpsc::UnboundedSender;
use nb_app::editor::EditorController;
use nb_app::library::{Collection, LibraryController};
use nb_app::store::{LibraryStore, NoteStore};
use nb_app::toolbox::Toolbox;
use nb_app::types::{uuid_of, Id, Layout, Theme};
use nb_app::ui_state::{Modal, UiState};
use nb_app::store::Client as StoreClient;

/// Écran affiché.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Premier lancement (`01-connexion-onboarding.md`, mode local sans compte).
    Welcome,
    Library,
    Editor,
}

/// Message transitoire (toast).
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub text: String,
    pub until: f64,
    pub action: Option<(String, ToastAction)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToastAction {
    UndoTrash,
}

/// Note ouverte (un panneau de l'éditeur).
pub struct Session {
    pub id: Id,
    pub ed: EditorController,
    pub read_only: bool,
    /// Abscisse (px CSS) du panneau dans le canevas (vue partagée : 0 à gauche).
    pub pane_x: f32,
}

/// Popover de lien (⌘K).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LinkEdit {
    pub url: String,
    pub text: String,
}

/// Barre de recherche dans la note (⌘F).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct FindUi {
    pub query: String,
    pub replacement: String,
    pub case: bool,
    pub word: bool,
    pub replace_open: bool,
    pub count: u32,
    pub current: Option<u32>,
}

pub struct Core {
    pub lib: LibraryController<StoreClient>,
    pub ui: UiState,
    pub screen: Screen,
    pub session: Option<Session>,
    pub toast: Option<Toast>,
    /// Vignettes : note → URL d'objet.
    pub thumbs: HashMap<Id, String>,
    /// Note glissée (glisser-déposer interne).
    pub drag_note: Option<Id>,
    /// Dossier glissé.
    pub drag_folder: Option<Id>,
    /// Superposition « déposer pour importer ».
    pub drop_overlay: bool,
    /// Opération longue en cours (import, export).
    pub busy: Option<String>,
    /// Barre de sélection (lasso) ouverte.
    pub selection_bar: bool,
    /// Dernières notes mises à la corbeille (annulation par le toast).
    pub last_trashed: Vec<Id>,
    /// Bibliothèque visible dans l'éditeur.
    pub sidebar_in_editor: bool,
    /// Barre latérale ouverte (petits écrans).
    pub sidebar_open: bool,
    /// Nouvelle version de l'application en attente (service worker).
    pub update_ready: bool,
    pub gpu_error: Option<String>,
    /// Position (px) du menu contextuel ouvert.
    pub menu_pos: (f64, f64),
    /// Champ de recherche ouvert (liste des recherches récentes).
    pub search_focus: bool,
    /// Vignettes des pages de la note ouverte : page → (révision, URL d'objet).
    pub page_thumbs: HashMap<usize, (u64, String)>,
    /// Vue partagée : l'autre panneau (`session` est toujours le panneau actif).
    pub other: Option<Session>,
    /// Le panneau actif est celui de droite.
    pub right_focused: bool,
    /// Onglets des notes ouvertes (panneau de gauche).
    pub tabs: nb_app::tabs::NoteTabs,
    /// Sélecteur de notes (⌘K) : requête, ouverture à droite.
    pub switcher_query: String,
    pub switcher_right: bool,
    pub link_edit: Option<LinkEdit>,
    pub find: Option<FindUi>,
    /// Autocollants (chargés à l'ouverture du popover).
    pub stickers: nb_app::stickers::StickerBook,
    /// Modèles : orientation paysage, aperçus (id, paysage) → URL d'objet.
    pub template_landscape: bool,
    pub template_thumbs: HashMap<(String, bool), String>,
    /// Panneau d'étude ouvert, paquet choisi.
    pub study_open: bool,
    pub study_deck: String,
}

thread_local! {
    static CORE: RefCell<Option<Rc<RefCell<Core>>>> = const { RefCell::new(None) };
    static TX: RefCell<Option<UnboundedSender<()>>> = const { RefCell::new(None) };
    static REFRESHES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub fn install(core: Core) {
    CORE.with(|c| *c.borrow_mut() = Some(Rc::new(RefCell::new(core))));
}

pub fn ready() -> bool {
    CORE.with(|c| c.borrow().is_some())
}

pub fn core() -> Rc<RefCell<Core>> {
    CORE.with(|c| c.borrow().clone()).expect("état non initialisé")
}

/// Lecture / écriture de l'état.
pub fn with<R>(f: impl FnOnce(&mut Core) -> R) -> R {
    let c = core();
    let mut g = c.borrow_mut();
    f(&mut g)
}

/// Comme [`with`], sans paniquer si l'état est déjà emprunté (rappels imbriqués).
pub fn try_with<R>(f: impl FnOnce(&mut Core) -> R) -> Option<R> {
    let c = CORE.with(|c| c.borrow().clone())?;
    let mut g = c.try_borrow_mut().ok()?;
    Some(f(&mut g))
}

pub fn set_refresh_sender(tx: UnboundedSender<()>) {
    TX.with(|t| *t.borrow_mut() = Some(tx));
}

/// Demande un nouveau rendu de l'interface.
pub fn refresh() {
    crate::engines::library_touched();
    REFRESHES.with(|r| r.set(r.get() + 1));
    TX.with(|t| {
        if let Some(t) = t.borrow().as_ref() {
            let _ = t.unbounded_send(());
        }
    });
}

pub fn toast(text: impl Into<String>) {
    with(|c| c.toast = Some(Toast { text: text.into(), until: crate::util::perf_now() + 2500.0, action: None }));
    refresh();
    crate::util::set_timeout(2600, refresh);
}

pub fn toast_action(text: impl Into<String>, label: &str, action: ToastAction) {
    with(|c| c.toast = Some(Toast { text: text.into(), until: crate::util::perf_now() + 6000.0, action: Some((label.into(), action)) }));
    refresh();
    crate::util::set_timeout(6100, refresh);
}

pub fn error(title: &str, message: impl Into<String>) {
    with(|c| c.ui.open_modal(Modal::Error { title: title.into(), message: message.into() }));
    refresh();
}

impl Core {
    pub fn new(lib: LibraryController<StoreClient>) -> Self {
        let first = lib.store.setting("dowzeNote.web.welcomed").ok().flatten().is_none();
        let sidebar_in_editor = lib.prefs.show_library_in_editor;
        Core {
            lib,
            ui: UiState::default(),
            screen: if first { Screen::Welcome } else { Screen::Library },
            session: None,
            toast: None,
            thumbs: HashMap::new(),
            drag_note: None,
            drag_folder: None,
            drop_overlay: false,
            busy: None,
            selection_bar: false,
            last_trashed: Vec::new(),
            sidebar_in_editor,
            sidebar_open: false,
            update_ready: false,
            gpu_error: None,
            menu_pos: (0.0, 0.0),
            search_focus: false,
            page_thumbs: HashMap::new(),
            other: None,
            right_focused: false,
            tabs: Default::default(),
            switcher_query: String::new(),
            switcher_right: false,
            link_edit: None,
            find: None,
            stickers: Default::default(),
            template_landscape: false,
            template_thumbs: HashMap::new(),
            study_open: false,
            study_deck: String::new(),
        }
    }

    pub fn toolbox(&self) -> Toolbox {
        self.lib.prefs.toolbox.as_deref().and_then(Toolbox::from_json).unwrap_or_else(|| Toolbox::new(&nb_ink::InkConstants::default()))
    }

    /// Enregistre la boîte à outils (commune à toutes les notes).
    pub fn save_toolbox(&mut self) {
        let Some(s) = &self.session else { return };
        let json = s.ed.toolbox.to_json();
        if self.lib.prefs.toolbox.as_deref() != Some(json.as_str()) {
            self.lib.prefs.toolbox = Some(json);
            self.lib.save_prefs();
        }
    }

    pub fn read_only(&self) -> bool {
        !crate::persist::get().map(|p| p.writer.get()).unwrap_or(true)
    }

    /// Thème effectif.
    pub fn dark(&self) -> bool {
        match self.lib.prefs.theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => crate::util::window().match_media("(prefers-color-scheme: dark)").ok().flatten().map(|m| m.matches()).unwrap_or(false),
        }
    }

    /// Vignette (URL d'objet) d'une note.
    pub fn thumb(&mut self, id: &Id) -> Option<String> {
        if let Some(u) = self.thumbs.get(id) {
            return if u.is_empty() { None } else { Some(u.clone()) };
        }
        let url = uuid_of(id).and_then(|u| self.lib.store.thumbnail(u).ok().flatten()).and_then(|b| crate::util::object_url(&b, "image/png"));
        self.thumbs.insert(id.clone(), url.clone().unwrap_or_default());
        url
    }

    pub fn forget_thumb(&mut self, id: &Id) {
        if let Some(u) = self.thumbs.remove(id) {
            if !u.is_empty() {
                let _ = web_sys::Url::revoke_object_url(&u);
            }
        }
    }
}

// ---------------------------------------------------------------------- notes

/// Éditeur d'une note (préférences, services de texte et de PDF).
fn make_session(c: &mut Core, id: &str) -> Result<Session, String> {
    let u = uuid_of(id).ok_or(crate::util::t("web-core-identifiant-invalide"))?;
    let site = crate::engines::site_for(&c.lib.store, u);
    let note = NoteStore::open_note(&c.lib.store, u, site).map_err(|e| e.to_string())?;
    let p = c.lib.prefs.clone();
    let mut ed = EditorController::new(note, c.toolbox(), p.default_paper, p.default_page_size);
    ed.shape_detection = p.shape_detection;
    ed.prediction = p.prediction;
    ed.draw_with_mouse = p.draw_with_mouse;
    ed.text_service = Some(crate::text::service());
    // Titre repris de la bibliothèque, sauf pour une note distante pas encore reçue (aucune op) :
    // une op locale écrite avant l'attribution du réplica entrerait en conflit de site.
    if ed.title().is_empty() && ed.note.log().len() > 0 {
        if let Some(t) = c.lib.view().notes.iter().find(|n| n.id == id).map(|n| n.title.clone()) {
            ed.set_title(&t);
        }
    }
    ed.flush(&c.lib.store);
    let read_only = c.read_only();
    let mut s = Session { id: id.to_string(), ed, read_only, pane_x: 0.0 };
    crate::engines::note_opened(c, &mut s);
    Ok(s)
}

/// Ouvre une note dans le panneau actif (onglet ajouté).
pub fn open_note(id: &str) {
    if with(|c| c.session.as_ref().map(|s| s.id == id).unwrap_or(false)) {
        with(|c| c.screen = Screen::Editor);
        refresh();
        return;
    }
    // Déjà ouverte dans l'autre panneau : il devient actif.
    if with(|c| c.other.as_ref().is_some_and(|s| s.id == id)) {
        swap_focus();
        return;
    }
    if let Some(msg) = crate::audio::change_blocked() {
        toast(msg);
        return;
    }
    close_note();
    let res = with(|c| -> Result<(), String> {
        let s = make_session(c, id)?;
        c.session = Some(s);
        if !c.right_focused {
            c.tabs.open(id);
        }
        c.screen = Screen::Editor;
        c.ui.close_popovers();
        c.selection_bar = false;
        c.sidebar_open = false;
        c.find = None;
        c.lib.touch_opened(id);
        Ok(())
    });
    if let Err(e) = res {
        error(&{crate::util::t("web-core-ouverture-impossible")}, e);
        return;
    }
    crate::canvas::mount();
    crate::canvas::attach_note();
    crate::audio::prewarm();
    crate::util::set_timeout(1500, crate::recognize::ocr_if_ready);
    refresh();
}

/// Ouvre une note dans le panneau de droite (vue partagée), qui devient actif.
pub fn open_in_split(id: &str) {
    if with(|c| c.session.is_none()) {
        open_note(id);
        return;
    }
    if !with(|c| c.right_focused) {
        // Le panneau de gauche passe en arrière-plan.
        crate::text::end_editing();
        with(|c| {
            if let Some(s) = c.session.take() {
                let old = c.other.replace(s);
                if let Some(o) = old {
                    close_session(c, o);
                }
            }
            c.right_focused = true;
        });
    }
    if with(|c| c.session.as_ref().is_some_and(|s| s.id == id) || c.other.as_ref().is_some_and(|s| s.id == id)) {
        with(|c| {
            if c.session.is_none() {
                c.session = c.other.take();
                c.right_focused = false;
            }
        });
        refresh();
        return;
    }
    close_note();
    let r = with(|c| make_session(c, id).map(|s| c.session = Some(s)));
    if let Err(e) = r {
        error(&{crate::util::t("web-core-ouverture-impossible")}, e);
    }
    crate::canvas::resized();
    refresh();
}

/// Ferme le panneau de droite.
pub fn close_split() {
    crate::text::end_editing();
    with(|c| {
        if c.other.is_none() {
            return;
        }
        if c.right_focused {
            let right = c.session.take();
            c.session = c.other.take();
            if let Some(r) = right {
                close_session(c, r);
            }
        } else if let Some(r) = c.other.take() {
            close_session(c, r);
        }
        c.right_focused = false;
        if let Some(s) = c.session.as_mut() {
            s.pane_x = 0.0;
        }
    });
    crate::canvas::resized();
    refresh();
}

/// Change de panneau actif (vue partagée).
pub fn swap_focus() {
    crate::text::end_editing();
    with(|c| {
        if c.other.is_none() {
            return;
        }
        std::mem::swap(&mut c.session, &mut c.other);
        c.right_focused = !c.right_focused;
        c.selection_bar = false;
        c.find = None;
        for (_, (_, u)) in c.page_thumbs.drain() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
    });
    crate::canvas::request_redraw();
    refresh();
}

/// Échange les deux panneaux (bouton de la vue partagée) ; le panneau actif reste la même note.
pub fn swap_panes() {
    with(|c| {
        if c.other.is_none() {
            return;
        }
        c.right_focused = !c.right_focused;
        if !c.right_focused {
            if let Some(id) = c.session.as_ref().map(|s| s.id.clone()) {
                c.tabs.open(&id);
            }
        } else if let Some(id) = c.other.as_ref().map(|s| s.id.clone()) {
            c.tabs.open(&id);
        }
    });
    crate::canvas::swap_views();
    refresh();
}

fn close_session(c: &mut Core, mut s: Session) {
    s.ed.text_end();
    s.ed.flush(&c.lib.store);
    crate::engines::note_closing(c, &mut s);
    let _ = NoteStore::compact(&c.lib.store, s.ed.note_id, &s.ed.note, nb_app::now_ms());
    c.lib.note_edited(&s.id, &s.ed.title(), s.ed.pages.len() as u32);
}

/// Ferme la note du panneau actif : texte en cours, journal, vignette, résumé, compaction.
pub fn close_note() {
    crate::text::end_editing();
    // Vignette rendue hors écran, relue sans bloquer (`Readback::try_take`), rangée ensuite.
    crate::canvas::begin_close_thumbnail();
    with(|c| {
        for (_, (_, u)) in c.page_thumbs.drain() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
        let Some(s) = c.session.take() else { return };
        close_session(c, s);
        c.selection_bar = false;
        c.find = None;
        c.link_edit = None;
        c.study_open = false;
    });
    crate::canvas::detach_note();
}

/// Ferme un onglet (la note suivante s'ouvre s'il était actif).
pub fn close_tab(id: &str) {
    let (cur, next) = with(|c| {
        let left = if c.right_focused { c.other.as_ref() } else { c.session.as_ref() };
        (left.map(|s| s.id.clone()), c.tabs.close(id))
    });
    if cur.as_deref() == Some(id) {
        if with(|c| c.right_focused) {
            swap_focus();
        }
        match next {
            Some(n) => open_note(&n),
            None => back_to_library(),
        }
    }
    refresh();
}

pub fn back_to_library() {
    if let Some(msg) = crate::audio::change_blocked() {
        toast(msg);
        return;
    }
    close_split();
    close_note();
    with(|c| {
        c.screen = Screen::Library;
        c.ui.close_popovers();
    });
    refresh();
    crate::util::focus_later("lib-main");
}

/// Nouvelle note (ou tableau blanc) dans la collection courante.
pub fn new_note(whiteboard: bool) {
    if with(|c| c.read_only()) {
        toast(crate::util::t("web-core-encre-ouverte-ecriture-autre"));
        return;
    }
    if !crate::billing::allow_new_notes(1) {
        return;
    }
    let r = with(|c| {
        c.ui.close_popovers();
        c.lib.create_note(None)
    });
    match r {
        Ok(id) => {
            open_note(&id);
            if whiteboard {
                with(|c| {
                    if let Some(s) = c.session.as_mut() {
                        s.ed.set_layout(Layout::Whiteboard);
                        s.ed.flush(&c.lib.store);
                    }
                });
                crate::canvas::request_redraw();
            }
        }
        Err(e) => error(&{crate::util::t("web-core-creation-impossible")}, e.to_string()),
    }
}

/// Après une modification de contenu par la coquille : journal, redessin.
pub fn after_edit() {
    with(|c| {
        if let Some(s) = c.session.as_mut() {
            s.ed.flush(&c.lib.store);
        }
        crate::engines::after_edit(c);
    });
    crate::canvas::request_redraw();
    refresh();
}

/// Corbeille avec annulation possible depuis le toast.
pub fn trash_notes(ids: Vec<Id>) {
    let n = ids.len();
    let r = with(|c| {
        c.last_trashed = ids.clone();
        c.ui.close_modal();
        c.ui.close_popovers();
        c.lib.trash(&ids)
    });
    match r {
        Ok(()) => toast_action(if n == 1 { {crate::util::t("web-core-note-placee-supprimees-recemment")}.to_string() } else { crate::util::tn("web-core-notes-placees-supprimees-recemment", &[("n", crate::util::Arg::from(n))]) }, &{crate::util::t("web-calendar-annuler")}, ToastAction::UndoTrash),
        Err(e) => error(&{crate::util::t("web-core-suppression-impossible")}, e.to_string()),
    }
}

pub fn toast_action_run(a: ToastAction) {
    match a {
        ToastAction::UndoTrash => {
            with(|c| {
                let ids = std::mem::take(&mut c.last_trashed);
                let _ = c.lib.restore(&ids);
                c.toast = None;
            });
        }
    }
    refresh();
}

/// Appelé avant masquage / fermeture de l'onglet : le journal de la note est écrit.
pub fn before_hide() {
    let _ = try_with(|c| {
        for s in [c.session.as_mut(), c.other.as_mut()].into_iter().flatten() {
            s.ed.flush(&c.lib.store);
            c.lib.note_edited(&s.id, &s.ed.title(), s.ed.pages.len() as u32);
        }
    });
}

/// Fin du premier lancement.
pub fn finish_welcome() {
    with(|c| {
        let _ = c.lib.store.set_setting("dowzeNote.web.welcomed", b"1");
        c.screen = Screen::Library;
    });
    refresh();
    crate::util::focus_later("lib-main");
}

/// Sélection d'une collection de la barre latérale.
pub fn select_collection(col: Collection) {
    with(|c| {
        c.lib.select_collection(col);
        c.sidebar_open = false;
    });
    if with(|c| c.screen == Screen::Editor) {
        back_to_library();
    }
    refresh();
}

/// Applique les préférences de l'éditeur à la note ouverte.
pub fn apply_editor_prefs() {
    with(|c| {
        let p = c.lib.prefs.clone();
        if let Some(s) = c.session.as_mut() {
            s.ed.shape_detection = p.shape_detection;
            s.ed.prediction = p.prediction;
            s.ed.draw_with_mouse = p.draw_with_mouse;
        }
    });
}
