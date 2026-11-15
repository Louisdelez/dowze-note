//! Éditeur (`10-editeur.md`, `19-options-note.md`, `16-texte.md`, `14-selection-lasso.md`) :
//! barre supérieure (retour, titre, affichage, pages, import, options), canevas nb-render,
//! navigateur de pages, barre de zoom, barre de mise en forme du texte, barre de sélection.

use dioxus::prelude::*;
use nb_app::commands::{EditCommand, EditReply};
use nb_app::types::Layout;
use nb_app::ui_state::{Modal, Popover, PresentMode};

use super::{use_rev, Icon};
use crate::core::{self, with};

#[derive(Clone, PartialEq)]
pub struct Chrome {
    title: String,
    can_undo: bool,
    can_redo: bool,
    page: usize,
    pages: usize,
    zoom: f32,
    layout: Layout,
    selection: usize,
    banner: Option<String>,
    editing_text: bool,
    read_only: bool,
    page_manager: bool,
    popover: Option<Popover>,
    selection_bar: bool,
    gpu_error: Option<String>,
    sidebar: bool,
    drawing: bool,
    /// Onglets : (id, titre, actif).
    tabs: Vec<(String, String, bool)>,
    split: bool,
    right_focused: bool,
    other_title: String,
    focus_mode: bool,
    presenting: Option<PresentMode>,
    cropping: bool,
    single_image: bool,
    find: bool,
    link: bool,
    study: bool,
    learn: bool,
    ink_selected: bool,
    graph_selected: bool,
    /// Assets en cours de téléchargement : (libellé, zone à l'écran si visible).
    missing: Vec<(String, Option<(f32, f32, f32, f32)>)>,
}

/// Espaces réservés des assets absents (image, page PDF, enregistrement) : zone à l'écran.
fn missing_placeholders(c: &core::Core, s: &core::Session) -> Vec<(String, Option<(f32, f32, f32, f32)>)> {
    let missing = crate::engines::missing_assets(c, s.ed.note_id);
    if missing.is_empty() {
        return Vec::new();
    }
    let st = s.ed.note.state();
    let rect = |pts: &[nb_ink::Vec2]| {
        let sp: Vec<(f32, f32)> = pts.iter().map(|p| s.ed.viewport.doc_to_screen(*p)).collect();
        let (x0, y0) = sp.iter().fold((f32::MAX, f32::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)));
        let (x1, y1) = sp.iter().fold((f32::MIN, f32::MIN), |a, p| (a.0.max(p.0), a.1.max(p.1)));
        (x0 + s.pane_x, y0, x1 - x0, y1 - y0)
    };
    let mut out = Vec::new();
    for m in missing {
        let label = if m.file_name.is_empty() { m.mime_type.clone() } else { m.file_name.clone() };
        let mut placed = false;
        for e in st.live_entities() {
            if let Some(q) = nb_app::images::image_quad(&s.ed, e.id).filter(|q| q.hash == m.hash) {
                out.push((label.clone(), Some(rect(&q.corners))));
                placed = true;
            }
        }
        for p in &s.ed.pages {
            let uses = st.pages().find(|v| v.id == p.id).and_then(|v| v.props.background.value.pdf.as_ref().map(|x| x.meta.hash == m.hash)).unwrap_or(false);
            if uses {
                out.push((label.clone(), Some(rect(&[p.rect.min, p.rect.max]))));
                placed = true;
            }
        }
        if !placed {
            out.push((label, None));
        }
    }
    out
}

fn chrome() -> Option<Chrome> {
    with(|c| {
        let s = c.session.as_ref()?;
        let now = crate::util::perf_now();
        let left_id = if c.right_focused { c.other.as_ref().map(|o| o.id.clone()) } else { Some(s.id.clone()) };
        let tabs = c
            .tabs
            .ids
            .iter()
            .map(|id| {
                let open = [Some(s), c.other.as_ref()].into_iter().flatten().find(|x| &x.id == id);
                let title = open.map(|x| x.ed.title()).or_else(|| c.lib.view().notes.iter().find(|n| &n.id == id).map(|n| n.title.clone())).or_else(|| nb_app::types::uuid_of(id).and_then(|u| nb_app::store::LibraryStore::note(&c.lib.store, u).ok().flatten()).map(|n| n.title)).unwrap_or_default();
                (id.clone(), if title.is_empty() { {crate::util::t("web-editor-sans-titre")}.into() } else { title }, left_id.as_deref() == Some(id.as_str()))
            })
            .collect();
        Some(Chrome {
            title: s.ed.title(),
            can_undo: s.ed.can_undo(),
            can_redo: s.ed.can_redo(),
            page: s.ed.current_page(),
            pages: s.ed.pages.len(),
            zoom: s.ed.zoom_percent(),
            layout: s.ed.layout,
            selection: s.ed.selection.len(),
            banner: s.ed.banner.as_ref().filter(|b| b.until_ms > now).map(|b| b.text.clone()),
            editing_text: s.ed.text_session.is_some(),
            read_only: s.read_only,
            page_manager: c.ui.page_manager_open,
            popover: c.ui.popover.clone(),
            selection_bar: c.selection_bar,
            gpu_error: c.gpu_error.clone(),
            sidebar: c.sidebar_in_editor,
            drawing: s.ed.is_drawing(),
            tabs,
            split: c.other.is_some(),
            right_focused: c.right_focused,
            other_title: c.other.as_ref().map(|o| o.ed.title()).unwrap_or_default(),
            focus_mode: c.ui.focus_mode,
            presenting: c.ui.presenting,
            cropping: s.ed.crop.is_some(),
            single_image: s.ed.selected_image().is_some(),
            find: c.find.is_some(),
            link: c.link_edit.is_some(),
            study: c.study_open,
            learn: crate::learn::is_open(),
            ink_selected: s.ed.selection.iter().any(|id| matches!(s.ed.note.state().live_entity(*id).map(|e| &e.body), Some(nb_model::entities::EntityBody::Ink(_)))),
            graph_selected: s.ed.selection.len() == 1 && nb_app::graph::graph_spec(&s.ed, s.ed.selection[0]).is_some(),
            missing: missing_placeholders(c, s),
        })
    })
}

pub fn edit(f: impl FnOnce(&mut nb_app::EditorController)) {
    with(|c| {
        if let Some(s) = c.session.as_mut() {
            f(&mut s.ed);
        }
    });
    core::after_edit();
}

/// Commande d'édition de nb-app sur la note active (même chemin que les autres coquilles).
pub fn cmd(c: EditCommand) -> EditReply {
    let r = with(|core| match core.session.as_mut() {
        Some(s) => {
            let r = s.ed.apply_with(c, crate::util::perf_now(), &core.lib.store);
            if let EditReply::Effect(fx) = &r {
                if fx.selection_menu {
                    core.selection_bar = true;
                }
            }
            if s.ed.selection.is_empty() {
                core.selection_bar = false;
            }
            r
        }
        None => EditReply::Error { message: {crate::util::t("web-io-aucune-note-ouverte")}.into() },
    });
    if let EditReply::Error { message } = &r {
        core::toast(message.clone());
    }
    core::after_edit();
    crate::text::view_changed();
    r
}

/// Déverrouille les éléments verrouillés de la page courante (clic droit sur la page).
pub fn unlock_page() {
    if with(|c| c.session.as_ref().is_none_or(|s| s.read_only)) {
        return;
    }
    if let EditReply::Index { value } = cmd(EditCommand::UnlockPage) {
        if value > 0 {
            core::toast(crate::util::tn("web-editor-element-deverrouille", &[("value", crate::util::Arg::from(value))]));
        }
    }
}

pub fn undo() {
    crate::text::end_editing();
    cmd(EditCommand::Undo);
}

pub fn redo() {
    crate::text::end_editing();
    cmd(EditCommand::Redo);
}

fn toggle_popover(p: Popover) {
    with(|c| c.ui.toggle_popover(p));
    core::refresh();
    crate::util::focus_first_in("ed-popover".into());
}

/// Mode concentration : barres masquées, la note seule (Échap ou le bouton pour sortir).
pub fn toggle_focus_mode() {
    with(|c| c.ui.toggle_focus_mode());
    core::refresh();
    crate::canvas::request_redraw();
}

#[component]
pub fn Editor(hidden: bool) -> Element {
    let _ = use_rev();
    let ch = chrome();
    let wide = crate::util::window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0) > 1100.0;
    let focus = ch.as_ref().map(|c| c.focus_mode).unwrap_or(false);
    rsx! {
        div { class: "editor", hidden: hidden, "data-drawing": if ch.as_ref().map(|c| c.drawing).unwrap_or(false) { "true" } else { "false" }, "data-focus": "{focus}",
            if ch.as_ref().map(|c| c.sidebar && wide && !c.focus_mode).unwrap_or(false) {
                super::library::Sidebar {}
            }
            main { class: "ed-main", "aria-label": crate::util::t("web-a11y-editeur-note"),
                if let Some(ch) = ch.clone() {
                    if !ch.focus_mode {
                        TopBar { ch: ch.clone() }
                        if ch.tabs.len() > 1 || ch.split {
                            TabBar { ch: ch.clone() }
                        }
                    }
                }
                div { class: "ed-body",
                    div { id: "canvas-host", class: "canvas-host", "data-split": "{ch.as_ref().map(|c| c.split).unwrap_or(false)}",
                        canvas { id: "ink", tabindex: "0", role: "application", "aria-roledescription": crate::util::t("web-editor-canevas-ecriture"),
                            "aria-label": crate::util::t("web-editor-pages-note-ecrivez-stylet"), "aria-describedby": "note-summary",
                            onmounted: move |_| {},
                        }
                        textarea { id: "ime-bridge", class: "ime-bridge", tabindex: "-1", "aria-label": crate::util::t("web-editor-saisie-texte-zone-selectionnee"), autocomplete: "off", spellcheck: "true", rows: "1" }
                        if let Some(ch) = ch.clone() {
                            CanvasChrome { ch: ch }
                        }
                        crate::a11y::NoteOutline {}
                    }
                    if ch.as_ref().map(|c| c.page_manager && !c.focus_mode).unwrap_or(false) {
                        super::pages::PageManager {}
                    }
                    if ch.as_ref().map(|c| c.study && !c.focus_mode).unwrap_or(false) {
                        super::study::StudyPanel {}
                    }
                    if ch.as_ref().map(|c| c.learn && !c.focus_mode).unwrap_or(false) {
                        crate::learn::LearnPanel {}
                    }
                }
            }
        }
    }
}

/// Onglets des notes ouvertes et vue partagée (`39-multi-notes.md`).
#[component]
fn TabBar(ch: Chrome) -> Element {
    rsx! {
        nav { class: "tab-bar", "aria-label": crate::util::t("web-editor-notes-ouvertes"),
            ul { class: "tab-list", role: "list",
                for (id, title, active) in ch.tabs.clone() {
                    li { key: "{id}", class: "tab", "data-active": "{active}",
                        button { class: "tab-btn", "aria-current": if active { "page" } else { "false" }, title: "{title}",
                            onclick: { let id = id.clone(); move |_| { if with(|c| c.right_focused) { core::swap_focus(); } core::open_note(&id); } },
                            span { class: "tab-title", "{title}" }
                        }
                        button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-editor-fermer-onglet", &[("title", title.to_string())]), onclick: { let id = id.clone(); move |_| core::close_tab(&id) }, Icon { name: "x" } }
                    }
                }
            }
            button { class: "icon-btn small", title: crate::util::t("web-editor-ouvrir-note-k"), "aria-label": crate::util::t("web-editor-ouvrir-note"), onclick: move |_| super::extras::open_switcher(false), Icon { name: "plus" } }
            div { class: "grow" }
            if ch.split {
                span { class: "small dim", if ch.right_focused { {crate::util::t("web-editor-panneau-droite-actif")} } else { {crate::util::t("web-editor-panneau-gauche-actif")} } }
                button { class: "btn small", title: crate::util::t("web-editor-echanger-panneaux"), "aria-label": crate::util::t("web-editor-echanger-deux-notes-vue"), onclick: move |_| core::swap_panes(), Icon { name: "arrow-left-right" } span { {crate::util::t("web-editor-echanger")} } }
                button { class: "btn small", title: crate::util::t("web-editor-fermer-vue-partagee"), onclick: move |_| core::close_split(), Icon { name: "x" } span { {crate::util::t("web-editor-vue-simple")} } }
            }
        }
    }
}

#[component]
fn TopBar(ch: Chrome) -> Element {
    let pop = ch.popover.clone();
    rsx! {
        div { class: "ed-top", role: "toolbar", "aria-label": crate::util::t("web-editor-barre-note"),
            button { class: "icon-btn", title: crate::util::t("web-editor-bibliotheque"), "aria-label": crate::util::t("web-editor-retour-bibliotheque"), onclick: move |_| core::back_to_library(), Icon { name: "chevron-left" } }
            button { class: "icon-btn only-wide", title: if ch.sidebar { crate::util::t("web-editor-masquer-bibliotheque") } else { crate::util::t("web-editor-afficher-bibliotheque") }, "aria-label": if ch.sidebar { crate::util::t("web-editor-masquer-bibliotheque") } else { crate::util::t("web-editor-afficher-bibliotheque") }, "aria-pressed": "{ch.sidebar}",
                onclick: move |_| { with(|c| { c.sidebar_in_editor = !c.sidebar_in_editor; c.lib.prefs.show_library_in_editor = c.sidebar_in_editor; c.lib.save_prefs(); }); core::refresh(); crate::canvas::request_redraw(); },
                Icon { name: "panel-left" }
            }
            input { class: "title-input", "aria-label": crate::util::t("web-editor-titre-note"), value: "{ch.title}", maxlength: "200", disabled: ch.read_only,
                onchange: move |e: FormEvent| { let v = e.value(); edit(|ed| ed.set_title(&v)); with(|c| { if let Some(s) = &c.session { let (id, t, n) = (s.id.clone(), s.ed.title(), s.ed.pages.len() as u32); c.lib.note_edited(&id, &t, n); } }); },
                onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Enter || e.key() == Key::Escape { crate::util::focus_later("ink"); } },
            }
            if ch.read_only { span { class: "badge", {crate::util::t("web-editor-lecture-seule")} } }
            div { class: "grow" }
            div { class: "anchor",
                button { class: "btn ghost", "aria-haspopup": "menu", "aria-expanded": "{matches!(pop, Some(Popover::Zoom))}",
                    onclick: move |_| toggle_popover(Popover::Zoom),
                    Icon { name: "layers" } span { class: "only-wide", match ch.layout { Layout::Paged => {crate::util::t("web-editor-paginee")}, Layout::Pageless => {crate::util::t("web-editor-sans-pages")}, Layout::Whiteboard => {crate::util::t("web-editor-tableau-blanc")} } }
                }
                if matches!(pop, Some(Popover::Zoom)) {
                    ViewMenu { layout: ch.layout, zoom: ch.zoom }
                }
            }
            button { class: "icon-btn", title: crate::util::t("web-editor-pages-p"), "aria-label": crate::util::t("web-editor-gestionnaire-pages"), "aria-pressed": "{ch.page_manager}",
                onclick: move |_| { with(|c| c.ui.toggle_page_manager()); core::refresh(); crate::canvas::request_redraw(); },
                Icon { name: "files" }
            }
            div { class: "anchor",
                button { class: "icon-btn", title: crate::util::t("web-editor-inserer"), "aria-label": crate::util::t("web-learn-inserer-note"), "aria-haspopup": "menu", "aria-expanded": "{matches!(pop, Some(Popover::Stickers))}", disabled: ch.read_only,
                    onclick: move |_| super::extras::open_insert_menu(),
                    Icon { name: "image" }
                }
                if matches!(pop, Some(Popover::Stickers)) {
                    super::extras::InsertMenu {}
                }
            }
            button { class: "icon-btn", title: crate::util::t("web-editor-learn-chat"), "aria-label": crate::util::t("web-editor-learn-chat"), "aria-pressed": "{ch.learn}", onclick: move |_| { if ch.learn { crate::learn::open(); with(|c| c.study_open = false); } else { with(|c| c.study_open = false); crate::learn::open(); } }, Icon { name: "sparkles" } }
            button { class: "icon-btn", title: crate::util::t("web-editor-rechercher-note-f"), "aria-label": crate::util::t("web-editor-rechercher-note"), "aria-pressed": "{ch.find}", onclick: move |_| if ch.find { super::find::close() } else { super::find::open() }, Icon { name: "search" } }
            button { class: "icon-btn", title: if ch.split { crate::util::t("web-editor-fermer-vue-partagee") } else { crate::util::t("web-editor-vue-partagee-ouvrir-autre") }, "aria-label": crate::util::t("web-editor-vue-partagee"), "aria-pressed": "{ch.split}",
                onclick: move |_| if ch.split { core::close_split() } else { super::extras::open_switcher(true) }, Icon { name: "columns-2" } }
            button { class: "icon-btn", title: crate::util::t("web-editor-mode-concentration"), "aria-label": crate::util::t("web-editor-mode-concentration"), onclick: move |_| toggle_focus_mode(), Icon { name: "maximize-2" } }
            button { class: "icon-btn", title: if ch.presenting.is_some() { crate::util::t("web-editor-arreter-presentation") } else { crate::util::t("web-editor-presenter-autre-ecran") }, "aria-label": crate::util::t("web-editor-presentation"), "aria-pressed": "{ch.presenting.is_some()}",
                onclick: move |_| crate::present::toggle(), Icon { name: "presentation" } }
            if let Some(r) = crate::engines::sync_record().filter(|r| r.enabled) {
                span { class: "sync-dot", "data-status": "{r.status.label()}", title: "{r.label}", role: "status", "aria-label": "{r.label}" , Icon { name: if r.status == nb_app::sync::SyncStatus::Online { "cloud" } else { "cloud-off" } } }
            }
            div { class: "anchor",
                button { class: "icon-btn", title: crate::util::t("web-editor-options-note"), "aria-label": crate::util::t("web-editor-plus-options"), "aria-haspopup": "menu", "aria-expanded": "{matches!(pop, Some(Popover::NoteOptions))}",
                    onclick: move |_| toggle_popover(Popover::NoteOptions),
                    Icon { name: "ellipsis" }
                }
                if matches!(pop, Some(Popover::NoteOptions)) {
                    OptionsMenu { read_only: ch.read_only, layout: ch.layout }
                }
            }
        }
    }
}

fn close_pop() {
    with(|c| c.ui.close_popovers());
    core::refresh();
}

#[component]
fn MenuShell(children: Element, label: String, right: bool) -> Element {
    rsx! {
        div { class: "backdrop", onclick: move |_| close_pop() }
        div { id: "ed-popover", class: if right { "menu anchored right" } else { "menu anchored" }, role: "menu", "aria-label": label,
            onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { close_pop(); crate::util::focus_later("ink"); } else { super::roving_keys(&e, "ed-popover", true); } },
            {children}
        }
    }
}

fn ask_layout(to: Layout) {
    with(|c| {
        c.ui.close_popovers();
        c.ui.open_modal(Modal::LayoutSwitch { to });
    });
    core::refresh();
}

#[component]
fn ViewMenu(layout: Layout, zoom: f32) -> Element {
    rsx! {
        MenuShell { label: crate::util::t("web-editor-affichage"), right: false,
            div { class: "menu-title", {crate::util::t("web-editor-disposition")} }
            if layout != Layout::Whiteboard {
                button { class: "menu-item", role: "menuitemradio", "data-rove": "1", "aria-checked": "{layout == Layout::Paged}", onclick: move |_| if layout != Layout::Paged { ask_layout(Layout::Paged) } else { close_pop() },
                    Icon { name: "file-text" } span { class: "grow", {crate::util::t("web-editor-paginee")} } if layout == Layout::Paged { Icon { name: "check" } } }
                button { class: "menu-item", role: "menuitemradio", "data-rove": "1", "aria-checked": "{layout == Layout::Pageless}", onclick: move |_| if layout != Layout::Pageless { ask_layout(Layout::Pageless) } else { close_pop() },
                    Icon { name: "maximize-2" } span { class: "grow", {crate::util::t("web-editor-sans-pages")} } if layout == Layout::Pageless { Icon { name: "check" } } }
            } else {
                div { class: "menu-item", role: "menuitem", "aria-disabled": "true", Icon { name: "layers" } span { {crate::util::t("web-editor-tableau-blanc-infini")} } }
            }
            div { class: "menu-sep", role: "separator" }
            div { class: "menu-title", "Zoom : {zoom:.0} %" }
            div { class: "zoom-presets", role: "group", "aria-label": crate::util::t("web-editor-niveaux-zoom"),
                for p in [50.0f32, 75.0, 100.0, 150.0, 200.0, 300.0] {
                    button { key: "{p}", class: "chip", "data-rove": "1", "aria-pressed": "{(zoom - p).abs() < 0.5}", onclick: move |_| { edit(|e| e.set_zoom_percent(p, None)); crate::text::view_changed(); }, "{p:.0} %" }
                }
            }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: (zoom - 100.0).abs() < 0.5, onclick: move |_| { edit(|e| e.zoom_reset()); crate::text::view_changed(); close_pop(); }, Icon { name: "rotate-ccw" } span { class: "grow", {crate::util::t("web-editor-reinitialiser-zoom")} } span { class: "kbd", "⌘0" } }
        }
    }
}

#[component]
fn OptionsMenu(read_only: bool, layout: Layout) -> Element {
    rsx! {
        MenuShell { label: crate::util::t("web-editor-options-note"), right: true,
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_current(crate::io::ExportKind::Pdf); }, Icon { name: "file-down" } span { class: "grow", {crate::util::t("web-editor-exporter-pdf")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_current(crate::io::ExportKind::Ntb); }, Icon { name: "download" } span { class: "grow", {crate::util::t("web-editor-exporter-ntb")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_current(crate::io::ExportKind::Markdown); }, Icon { name: "file-text" } span { class: "grow", {crate::util::t("web-editor-exporter-texte-markdown")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_current(crate::io::ExportKind::Rtf); }, Icon { name: "file-text" } span { class: "grow", {crate::util::t("web-editor-exporter-texte-rtf")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_current(crate::io::ExportKind::Txt); }, Icon { name: "file-text" } span { class: "grow", {crate::util::t("web-editor-exporter-texte-txt")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_current(crate::io::ExportKind::Png); }, Icon { name: "image" } span { class: "grow", {crate::util::t("web-editor-exporter-pages-png")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_current(crate::io::ExportKind::Jpeg); }, Icon { name: "image" } span { class: "grow", {crate::util::t("web-editor-exporter-pages-jpeg")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: layout == Layout::Whiteboard, title: if layout == Layout::Whiteboard { crate::util::t("web-editor-impression-impossible-tableau-blanc") } else { "" },
                onclick: move |_| { close_pop(); crate::io::print_current(); }, Icon { name: "printer" } span { class: "grow", {crate::util::t("web-editor-imprimer")} } span { class: "kbd", "⌘P" } }
            div { class: "menu-sep", role: "separator" }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: read_only, onclick: move |_| { close_pop(); with(|c| c.ui.open_modal(Modal::PaperPicker)); core::refresh(); }, Icon { name: "file-text" } span { class: "grow", {crate::util::t("web-editor-papier-page")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: read_only || layout == Layout::Whiteboard, onclick: move |_| { close_pop(); super::extras::open_templates(false); }, Icon { name: "layout-template" } span { class: "grow", {crate::util::t("web-editor-inserer-page-modele")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); super::study::open(); }, Icon { name: "graduation-cap" } span { class: "grow", {crate::util::t("web-editor-cartes-etude")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); with(|c| c.study_open = false); crate::learn::open(); }, Icon { name: "sparkles" } span { class: "grow", {crate::util::t("web-editor-learn-chat")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: read_only, onclick: move |_| { close_pop(); with(|c| { c.ui.open_modal(Modal::CustomiseToolbox); if let Some(s) = c.session.as_mut() { s.ed.toolbox.begin_customise(); } }); core::refresh(); }, Icon { name: "sliders-horizontal" } span { class: "grow", {crate::util::t("web-editor-personnaliser-boite-outils")} } }
            div { class: "menu-sep", role: "separator" }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: read_only, onclick: move |_| {
                close_pop();
                let id = with(|c| c.session.as_ref().map(|s| s.id.clone()));
                if let Some(id) = id {
                    core::close_note();
                    let r = with(|c| crate::engines::duplicate(c, &[id]));
                    if let Ok(v) = r { if let Some(n) = v.first() { core::open_note(n); core::toast(crate::util::t("web-editor-copie-ouverte")); } }
                }
            }, Icon { name: "copy" } span { class: "grow", {crate::util::t("web-editor-dupliquer")} } }
            button { class: "menu-item danger", role: "menuitem", "data-rove": "1", disabled: read_only, onclick: move |_| {
                close_pop();
                let id = with(|c| c.session.as_ref().map(|s| s.id.clone()));
                if let Some(id) = id { core::back_to_library(); core::trash_notes(vec![id]); }
            }, Icon { name: "trash-2" } span { class: "grow", {crate::util::t("web-dialogs-supprimer-2")} } }
            div { class: "menu-sep", role: "separator" }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); with(|c| c.ui.open_settings()); core::refresh(); }, Icon { name: "settings" } span { class: "grow", {crate::util::t("web-editor-reglages-encre")} } span { class: "kbd", "⌘," } }
        }
    }
}

/// Éléments flottants au-dessus du canevas.
#[component]
fn CanvasChrome(ch: Chrome) -> Element {
    let pages = ch.pages.max(1);
    let page = ch.page + 1;
    let mut page_input = use_signal(String::new);
    rsx! {
        if let Some(err) = ch.gpu_error.clone() {
            div { class: "gpu-error", role: "alert",
                h2 { {crate::util::t("web-editor-canevas-ne-peut-afficher")} }
                p { {crate::util::t("web-editor-navigateur-ni-webgpu-ni")} }
                p { class: "dim small", "{err}" }
                button { class: "btn", onclick: move |_| { let _ = crate::util::window().location().reload(); }, {crate::util::t("web-editor-recharger-note")} }
            }
        }
        if !ch.focus_mode {
            super::toolbox::Toolbox { read_only: ch.read_only }
        } else {
            button { class: "btn small focus-exit", title: crate::util::t("web-editor-quitter-mode-concentration-echap"), onclick: move |_| toggle_focus_mode(), Icon { name: "minimize-2" } span { {crate::util::t("web-editor-quitter-concentration")} } }
        }
        if ch.editing_text {
            super::find::TextBar {}
        }
        if ch.link {
            super::find::LinkPopover {}
        }
        if ch.find {
            super::find::FindBar {}
        }
        if ch.cropping {
            CropBar {}
        } else if ch.selection_bar && ch.selection > 0 && !ch.read_only {
            SelectionMenu { count: ch.selection, image: ch.single_image, ink: ch.ink_selected, graph: ch.graph_selected }
        }
        crate::audio::AudioBar {}
        crate::recognize::RecognizeStatus {}
        for (i, (label, r)) in ch.missing.iter().cloned().enumerate() {
            if let Some((x, y, w, h)) = r {
                div { key: "ph{i}", class: "asset-ph", style: "left:{x}px;top:{y}px;width:{w}px;height:{h}px", role: "status", "aria-label": crate::util::tf("web-editor-telechargement-cours", &[("label", label.to_string())]),
                    div { class: "spinner small", "aria-hidden": "true" } span { class: "small", "{label}" }
                }
            }
        }
        if !ch.missing.is_empty() {
            div { class: "asset-chip", role: "status",
                div { class: "spinner small", "aria-hidden": "true" }
                span { class: "small", {nb_app::i18n::t_args("editor-assets-loading", &[("count", ch.missing.len().into())])} }
            }
        }
        if let Some(b) = ch.banner.clone() {
            div { class: "ed-banner", role: "status",
                span { "{b}" }
                if ch.layout == Layout::Paged {
                    button { class: "btn small", onclick: move |_| { edit(|e| e.set_layout(Layout::Pageless)); core::toast(crate::util::t("web-dialogs-disposition-sans-pages-appliquee")); }, {crate::util::t("web-editor-passer-sans-pages")} }
                }
            }
        }
        if ch.layout != Layout::Whiteboard {
            nav { class: "page-nav", "aria-label": crate::util::t("web-editor-navigation-pages"),
                button { class: "icon-btn small", "aria-label": "Page précédente", disabled: page <= 1, onclick: move |_| { edit(|e| e.page_step(-1, crate::util::perf_now())); crate::text::view_changed(); }, Icon { name: "arrow-up" } }
                input { class: "page-field", r#type: "text", inputmode: "numeric", "aria-label": crate::util::tf("web-editor-page-courante", &[("pages", pages.to_string())]), value: if page_input().is_empty() { "{page}" } else { "{page_input}" },
                    oninput: move |e: FormEvent| page_input.set(e.value().chars().filter(|c| c.is_ascii_digit()).collect()),
                    onkeydown: move |e: KeyboardEvent| {
                        if e.key() == Key::Enter {
                            if let Ok(n) = page_input().parse::<usize>() { let n = n.clamp(1, pages); edit(|ed| ed.go_to_page(n - 1, crate::util::perf_now())); crate::text::view_changed(); }
                            page_input.set(String::new());
                        }
                        if e.key() == Key::Escape { page_input.set(String::new()); }
                    },
                    onblur: move |_| page_input.set(String::new()),
                }
                span { class: "dim small", "/ {pages}" }
                button { class: "icon-btn small", "aria-label": "Page suivante", disabled: page >= pages, onclick: move |_| { edit(|e| e.page_step(1, crate::util::perf_now())); crate::text::view_changed(); }, Icon { name: "arrow-down" } }
            }
        }
        div { class: "zoom-bar", role: "group", "aria-label": crate::util::t("web-editor-zoom"),
            button { class: "icon-btn small", "aria-label": crate::util::t("web-editor-zoom-arriere"), disabled: !nb_app::zoom::can_step(ch.zoom, -1), onclick: move |_| { edit(|e| e.zoom_step(-1)); crate::text::view_changed(); }, Icon { name: "zoom-out" } }
            button { class: "zoom-pct", "aria-label": crate::util::tf("web-editor-zoom-reinitialiser-100", &[("zoom", format!("{:.0}", ch.zoom))]), onclick: move |_| { edit(|e| e.zoom_reset()); crate::text::view_changed(); }, "{ch.zoom:.0} %" }
            button { class: "icon-btn small", "aria-label": crate::util::t("web-editor-zoom-avant"), disabled: !nb_app::zoom::can_step(ch.zoom, 1), onclick: move |_| { edit(|e| e.zoom_step(1)); crate::text::view_changed(); }, Icon { name: "zoom-in" } }
        }
    }
}

/// Barre de la sélection lasso (`14-selection-lasso.md`) : `EditCommand` de nb-app.
#[component]
fn SelectionMenu(count: usize, image: bool, ink: bool, graph: bool) -> Element {
    let colors: Vec<u32> = nb_ink::constants::COMPACT_PALETTE.iter().copied().take(8).chain([0x000000]).collect();
    let can_paste = with(|c| c.session.as_ref().map(|s| s.ed.can_paste()).unwrap_or(false));
    let act = |c: EditCommand| {
        move |_| {
            cmd(c.clone());
        }
    };
    rsx! {
        div { id: "sel-bar", class: "sel-bar", role: "toolbar", "aria-label": crate::util::tn("web-editor-selection-objets", &[("count", crate::util::Arg::from(count))]), onkeydown: move |e: KeyboardEvent| super::roving_keys(&e, "sel-bar", false),
            span { class: "dim small", if count == 1 { "1 objet" } else { "{count} objets" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-couper"), "aria-label": crate::util::t("web-editor-couper"), onclick: act(EditCommand::Cut), Icon { name: "scissors" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-copier"), "aria-label": crate::util::t("web-editor-copier"), onclick: move |_| { cmd(EditCommand::Copy); core::toast(crate::util::t("web-editor-copie")); }, Icon { name: "copy" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-coller"), "aria-label": crate::util::t("web-editor-coller"), disabled: !can_paste, onclick: act(EditCommand::Paste { at: None }), Icon { name: "clipboard-paste" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-dupliquer"), "aria-label": crate::util::t("web-editor-dupliquer"), onclick: act(EditCommand::Duplicate), Icon { name: "files" } }
            button { class: "icon-btn danger", "data-rove": "1", title: crate::util::t("web-dialogs-supprimer-2"), "aria-label": crate::util::t("web-dialogs-supprimer-2"), onclick: move |_| { cmd(EditCommand::Delete); with(|c| c.selection_bar = false); }, Icon { name: "trash-2" } }
            span { class: "sep" }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-grouper"), "aria-label": crate::util::t("web-editor-grouper"), onclick: act(EditCommand::Group), Icon { name: "group" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-degrouper"), "aria-label": crate::util::t("web-editor-degrouper"), onclick: act(EditCommand::Ungroup), Icon { name: "ungroup" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-premier-plan"), "aria-label": crate::util::t("web-editor-premier-plan"), onclick: act(EditCommand::ZOrder { op: 0 }), Icon { name: "bring-to-front" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-avancer"), "aria-label": crate::util::t("web-editor-avancer-plan"), onclick: act(EditCommand::ZOrder { op: 1 }), Icon { name: "arrow-up" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-reculer"), "aria-label": crate::util::t("web-editor-reculer-plan"), onclick: act(EditCommand::ZOrder { op: 2 }), Icon { name: "arrow-down" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-arriere-plan"), "aria-label": crate::util::t("web-editor-arriere-plan"), onclick: act(EditCommand::ZOrder { op: 3 }), Icon { name: "send-to-back" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-verrouiller"), "aria-label": crate::util::t("web-editor-verrouiller-clic-droit-page"),
                onclick: move |_| { if matches!(cmd(EditCommand::Lock), EditReply::Ok) { core::toast(crate::util::t("web-editor-verrouille-clic-droit-page")); } with(|c| c.selection_bar = false); }, Icon { name: "lock" } }
            span { class: "sep" }
            for w in [1.0f32, 2.5, 5.0] {
                button { key: "{w}", class: "chip", "data-rove": "1", title: crate::util::tf("web-editor-epaisseur-pt", &[("w", w.to_string())]), onclick: move |_| { cmd(EditCommand::Restyle { width: Some(w), stroke: None }); }, "{w}" }
            }
            if image {
                span { class: "sep" }
                button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-rogner"), "aria-label": crate::util::t("web-editor-rogner-image"), onclick: act(EditCommand::BeginCrop), Icon { name: "crop" } }
                button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-pivoter"), "aria-label": crate::util::t("web-editor-pivoter-quart-tour"), onclick: act(EditCommand::RotateImage { clockwise: true }), Icon { name: "rotate-cw" } }
                button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-miroir-horizontal"), "aria-label": crate::util::t("web-editor-miroir-horizontal"), onclick: act(EditCommand::FlipImage { horizontal: true }), Icon { name: "flip-horizontal" } }
                button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-miroir-vertical"), "aria-label": crate::util::t("web-editor-miroir-vertical"), onclick: act(EditCommand::FlipImage { horizontal: false }), Icon { name: "flip-vertical" } }
                button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-convertir-encre"), "aria-label": crate::util::t("web-editor-convertir-image-encre"), onclick: move |_| super::extras::image_block_to_ink(), Icon { name: "pen-tool" } }
            } else {
                button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-enregistrer-comme-autocollant"), "aria-label": crate::util::t("web-editor-enregistrer-comme-autocollant"), onclick: move |_| super::extras::save_sticker(), Icon { name: "sticker" } }
            }
            if ink {
                span { class: "sep" }
                span { class: "convert-menu", role: "group", "aria-label": crate::util::t("web-editor-convertir-ecriture"),
                    button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-convertir-texte"), "aria-label": crate::util::t("web-editor-convertir-ecriture-texte"), disabled: crate::recognize::busy(), onclick: move |_| crate::recognize::convert(nb_app::commands::ConvertTarget::Text), Icon { name: "type" } }
                    button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-convertir-formule-latex"), "aria-label": crate::util::t("web-editor-convertir-ecriture-formule"), disabled: crate::recognize::busy(), onclick: move |_| crate::recognize::convert(nb_app::commands::ConvertTarget::Latex), Icon { name: "sigma" } }
                    button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-editor-convertir-graphique"), "aria-label": crate::util::t("web-editor-convertir-fonction-ecrite-graphique"), disabled: crate::recognize::busy(), onclick: move |_| crate::recognize::convert(nb_app::commands::ConvertTarget::Graph), Icon { name: "chart-line" } }
                }
            }
            if graph {
                span { class: "sep" }
                button { class: "btn small", "data-rove": "1", onclick: move |_| crate::recognize::open_graph_editor(), Icon { name: "chart-line" } span { {crate::util::t("web-recognize-modifier-graphique")} } }
            }
            span { class: "swatches", role: "group", "aria-label": crate::util::t("web-editor-couleur-selection"),
                for c in colors {
                    button { key: "{c}", class: "swatch small", "data-rove": "1", style: "background:#{c:06x}", "aria-label": "Couleur #{c:06x}",
                        onclick: move |_| { cmd(EditCommand::Recolor { rgba: (c << 8) | 0xff }); } }
                }
            }
        }
    }
}

/// Rognage d'une image : poignées (8) dessinées et tirées sur le canevas, actions ici.
#[component]
fn CropBar() -> Element {
    rsx! {
        div { id: "crop-bar", class: "sel-bar", role: "toolbar", "aria-label": crate::util::t("web-editor-rognage-image"),
            span { class: "dim small", {crate::util::t("web-editor-tirez-poignees-rogner")} }
            button { class: "btn small primary", onclick: move |_| { cmd(EditCommand::CommitCrop); }, {crate::util::t("web-learn-terminer")} }
            button { class: "btn small", onclick: move |_| { cmd(EditCommand::ResetCrop); }, {crate::util::t("web-editor-reinitialiser")} }
            button { class: "btn small", onclick: move |_| { cmd(EditCommand::CancelCrop); }, {crate::util::t("web-calendar-annuler")} }
        }
    }
}
