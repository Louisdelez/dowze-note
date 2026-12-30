//! Fenêtres modales (une seule à la fois, `UiState::modal`) : renommer, modifier un dossier,
//! déplacer, supprimer, vider la corbeille, disposition, personnalisation de la boîte à outils,
//! erreurs (`54-erreurs-etats-globaux.md`). Focus piégé, Échap ferme, focus rendu à la fermeture.

use dioxus::prelude::*;
use nb_app::library::{Collection, RowKind};
use nb_app::types::{Color, Layout};
use nb_app::ui_state::Modal;

use super::{use_rev, Icon};
use crate::core::{self, with};

pub fn close() {
    with(|c| c.ui.close_modal());
    core::refresh();
    // Le focus revient à l'élément qui a ouvert la fenêtre (`a11y::track_layer`).
}

#[component]
pub fn ModalHost() -> Element {
    let _ = use_rev();
    let m = with(|c| c.ui.modal.clone());
    let Some(m) = m else { return rsx! {} };
    let wide = matches!(m, Modal::Settings(_) | Modal::About | Modal::CustomiseToolbox | Modal::Templates { .. });
    use_hook(|| crate::util::focus_first_in("modal".into()));
    let body = match m.clone() {
        Modal::Settings(sec) => rsx! { super::settings::Settings { section: sec } },
        Modal::About => rsx! { super::settings::Settings { section: nb_app::ui_state::SettingsSection::About } },
        Modal::RenameNote { id } => rsx! { RenameNote { id: id } },
        Modal::EditTags { id } => rsx! { EditTags { id: id } },
        Modal::EditFolder { id } => rsx! { EditFolder { id: id } },
        Modal::MoveNotes { ids } => rsx! { MoveNotes { ids: ids } },
        Modal::DeleteNotes { ids } => rsx! { Confirm {
            title: if ids.len() == 1 { {crate::util::t("web-dialogs-supprimer-definitivement-note")}.to_string() } else { crate::util::tn("web-dialogs-supprimer-definitivement-notes", &[("len", crate::util::Arg::from(ids.len()))]) },
            text: {crate::util::t("web-dialogs-action-definitive-note-fichiers")}.to_string(),
            action: {crate::util::t("web-dialogs-supprimer-definitivement")}.to_string(), danger: true,
            on_ok: move |_| { let ids = ids.clone(); let _ = with(|c| { c.ui.close_modal(); c.lib.purge(&ids) }); core::toast(crate::util::t("web-dialogs-supprimee-definitivement")); },
        } },
        Modal::DeleteFolder { id } => {
            let (title, n) = with(|c| (c.lib.organizer(&id).map(|o| o.title.clone()).unwrap_or_default(), c.lib.folder_delete_count(&id)));
            rsx! { Confirm {
                title: crate::util::tf("web-dialogs-supprimer", &[("title", title.to_string())]),
                text: if n > 0 { crate::util::tn("web-dialogs-sous-dossiers-sont-supprimes", &[("n", crate::util::Arg::from(n))]) } else { {crate::util::t("web-dialogs-dossier-sous-dossiers-sont")}.to_string() },
                action: {crate::util::t("web-dialogs-supprimer-2")}.to_string(), danger: true,
                on_ok: move |_| { let _ = with(|c| { c.ui.close_modal(); c.lib.delete_folder(&id) }); core::refresh(); },
            } }
        }
        Modal::EmptyTrash => rsx! { Confirm {
            title: {crate::util::t("web-dialogs-vider-supprimees-recemment")}.to_string(),
            text: {crate::util::t("web-dialogs-toutes-notes-corbeille-seront")}.to_string(),
            action: {crate::util::t("web-dialogs-vider")}.to_string(), danger: true,
            on_ok: move |_| { let _ = with(|c| { c.ui.close_modal(); c.lib.empty_trash() }); core::toast(crate::util::t("web-dialogs-corbeille-videe")); },
        } },
        Modal::LayoutSwitch { to } => {
            let (t, d, a, done) = match to {
                Layout::Paged => ({crate::util::t("web-dialogs-passer-disposition-paginee")}, {crate::util::t("web-dialogs-contenu-suit-marges-limites")}, {crate::util::t("web-dialogs-continuer-paginee")}, {crate::util::t("web-dialogs-disposition-paginee-appliquee")}),
                _ => ({crate::util::t("web-dialogs-passer-disposition-sans-pages")}, {crate::util::t("web-dialogs-plus-limites-page-contenu")}, {crate::util::t("web-dialogs-continuer-sans-pages")}, {crate::util::t("web-dialogs-disposition-sans-pages-appliquee")}),
            };
            rsx! { Confirm { title: t.to_string(), text: d.to_string(), action: a.to_string(), danger: false,
                on_ok: move |_| { with(|c| c.ui.close_modal()); super::editor::cmd(nb_app::commands::EditCommand::SetLayout { layout: match to { Layout::Paged => 0, Layout::Pageless => 1, Layout::Whiteboard => 2 } }); core::toast(done.clone()); },
            } }
        }
        Modal::PaperPicker => rsx! { super::pages::PaperPicker {} },
        Modal::CustomiseToolbox => rsx! { Customise {} },
        Modal::Error { title, message } => rsx! {
            h2 { id: "modal-title", "{title}" }
            p { "{message}" }
            div { class: "modal-actions", button { class: "btn primary", "data-autofocus": "1", onclick: move |_| close(), "OK" } }
        },
        Modal::NoteSwitcher => rsx! { super::extras::Switcher {} },
        Modal::Templates { new_note } => rsx! { super::extras::Templates { new_note: new_note } },
        Modal::NewFolder { .. } | Modal::Export { .. } => rsx! {
            p { "…" }
            div { class: "modal-actions", button { class: "btn", onclick: move |_| close(), {crate::util::t("web-billing-fermer")} } }
        },
    };
    rsx! {
        div { class: "scrim", onclick: move |_| { if !matches!(m, Modal::CustomiseToolbox) { close(); } } }
        div { id: "modal", class: if wide { "modal wide" } else { "modal" }, role: "dialog", "aria-modal": "true", "aria-labelledby": "modal-title",
            onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { e.stop_propagation(); close(); } else { crate::a11y::trap(&e, "modal"); } },
            {body}
        }
    }
}

#[component]
fn Confirm(title: String, text: String, action: String, danger: bool, on_ok: EventHandler<()>) -> Element {
    rsx! {
        h2 { id: "modal-title", "{title}" }
        p { "{text}" }
        div { class: "modal-actions",
            button { class: "btn", "data-autofocus": "1", onclick: move |_| close(), {crate::util::t("web-calendar-annuler")} }
            button { class: if danger { "btn danger" } else { "btn primary" }, onclick: move |_| on_ok.call(()), "{action}" }
        }
    }
}

#[component]
fn RenameNote(id: String) -> Element {
    let title = with(|c| c.lib.view().notes.into_iter().find(|n| n.id == id).map(|n| n.title).unwrap_or_default());
    let mut v = use_signal(|| title.clone());
    let save = {
        let id = id.clone();
        move || {
            let t = v();
            let _ = with(|c| {
                c.ui.close_modal();
                c.lib.rename_note(&id, &t)
            });
            with(|c| {
                if let Some(s) = c.session.as_mut().filter(|s| s.id == id) {
                    s.ed.set_title(&t);
                    s.ed.flush(&c.lib.store);
                }
            });
            core::refresh();
        }
    };
    let save2 = save.clone();
    rsx! {
        h2 { id: "modal-title", {crate::util::t("web-dialogs-renommer-note")} }
        label { class: "field",
            span { {crate::util::t("web-dialogs-titre")} }
            input { "data-autofocus": "1", value: "{v}", maxlength: "200", oninput: move |e: FormEvent| v.set(e.value()), onkeydown: move |e: KeyboardEvent| if e.key() == Key::Enter { save2() } }
        }
        div { class: "modal-actions",
            button { class: "btn", onclick: move |_| close(), {crate::util::t("web-calendar-annuler")} }
            button { class: "btn primary", onclick: move |_| save(), {crate::util::t("web-dialogs-renommer")} }
        }
    }
}

#[component]
fn EditTags(id: String) -> Element {
    let tags = with(|c| c.lib.tags_of(&id).join(", "));
    let mut v = use_signal(|| tags);
    let save = {
        let id = id.clone();
        move || {
            let _ = with(|c| {
                c.ui.close_modal();
                c.lib.set_tags(&id, &v())
            });
            core::refresh();
        }
    };
    let save2 = save.clone();
    rsx! {
        h2 { id: "modal-title", {crate::util::t("desktop-library-edit-tags")} }
        label { class: "field",
            span { {crate::util::t("desktop-library-tags")} }
            input { "data-autofocus": "1", value: "{v}", oninput: move |e: FormEvent| v.set(e.value()), onkeydown: move |e: KeyboardEvent| if e.key() == Key::Enter { save2() } }
        }
        p { class: "small dim", {crate::util::t("desktop-library-tags-hint")} }
        div { class: "modal-actions",
            button { class: "btn", onclick: move |_| close(), {crate::util::t("web-calendar-annuler")} }
            button { class: "btn primary", onclick: move |_| save(), {crate::util::t("common-ok")} }
        }
    }
}

const FOLDER_COLORS: [u32; 12] = [0xe14e41, 0xeda138, 0xe0c341, 0x5ac561, 0x307140, 0x1d8582, 0x5cc4db, 0x4498f7, 0x1724cb, 0x961dc0, 0xea33ce, 0x8d683d];

#[component]
fn EditFolder(id: String) -> Element {
    let o = with(|c| c.lib.organizer(&id).cloned());
    let Some(o) = o else { return rsx! {} };
    let mut title = use_signal(|| o.title.clone());
    let mut color = use_signal(|| o.color.clone().and_then(|c| Color::parse_hex(&c)));
    let mut emoji = use_signal(|| o.emoji.clone().unwrap_or_default());
    rsx! {
        h2 { id: "modal-title", {crate::util::t("web-dialogs-modifier-dossier")} }
        label { class: "field", span { {crate::util::t("web-dialogs-nom")} } input { "data-autofocus": "1", value: "{title}", oninput: move |e: FormEvent| title.set(e.value()) } }
        div { class: "field",
            span { id: "fc-label", {crate::util::t("web-dialogs-couleur")} }
            div { class: "swatches wrap", role: "radiogroup", "aria-labelledby": "fc-label",
                button { class: "swatch none", role: "radio", "aria-checked": "{color().is_none()}", "aria-label": crate::util::t("web-dialogs-aucune-couleur"), onclick: move |_| color.set(None), Icon { name: "x" } }
                for c in FOLDER_COLORS {
                    button { key: "{c}", class: "swatch", role: "radio", "aria-checked": "{color() == Some(Color::from_u24(c))}", "data-on": "{color() == Some(Color::from_u24(c))}", style: "background:#{c:06x}", "aria-label": "#{c:06x}", onclick: move |_| color.set(Some(Color::from_u24(c))) }
                }
            }
        }
        label { class: "field", span { {crate::util::t("web-dialogs-emoji-facultatif")} } input { value: "{emoji}", maxlength: "8", placeholder: "📘", oninput: move |e: FormEvent| emoji.set(e.value()) } }
        div { class: "modal-actions",
            button { class: "btn", onclick: move |_| close(), {crate::util::t("web-calendar-annuler")} }
            button { class: "btn primary", onclick: move |_| {
                let e = emoji();
                let r = with(|c| { c.ui.close_modal(); c.lib.edit_folder(&id, &title(), color(), if e.trim().is_empty() { None } else { Some(e.trim().to_string()) }) });
                if let Err(e) = r { core::error(&{crate::util::t("web-dialogs-modification-impossible")}, e.to_string()); }
                core::refresh();
            }, {crate::util::t("web-calendar-enregistrer")} }
        }
    }
}

#[component]
fn MoveNotes(ids: Vec<String>) -> Element {
    let rows = with(|c| c.lib.view().rows);
    let folders: Vec<_> = rows.into_iter().filter(|r| matches!(r.kind, RowKind::Folder | RowKind::Subject)).collect();
    let n = ids.len();
    let ids2 = ids.clone();
    rsx! {
        h2 { id: "modal-title", if n == 1 { {crate::util::t("web-dialogs-deplacer-note")} } else { {crate::util::tn("web-dialogs-deplacer-notes", &[("n", crate::util::Arg::from(n))])} } }
        ul { class: "move-list", "aria-label": crate::util::t("web-dialogs-destination"),
            li {
                button { class: "menu-item", "data-autofocus": "1", onclick: move |_| { let _ = with(|c| { c.ui.close_modal(); c.lib.move_notes(&ids2, None) }); core::toast(crate::util::t("web-dialogs-deplacee-non-classees")); }, Icon { name: "inbox" } span { {crate::util::t("web-dialogs-non-classees")} } }
            }
            for f in folders {
                li { key: "{f.id}",
                    button { class: "menu-item", style: "padding-left:{12 + f.depth * 16}px", onclick: { let ids = ids.clone(); let fid = f.id.clone(); let t = f.title.clone(); move |_| { let _ = with(|c| { c.ui.close_modal(); c.lib.move_notes(&ids, Some(&fid)) }); core::toast(crate::util::tf("web-dialogs-deplacee", &[("t", t.to_string())])); } },
                        Icon { name: "folder" } span { "{f.title}" }
                    }
                }
            }
        }
        div { class: "modal-actions", button { class: "btn", onclick: move |_| close(), {crate::util::t("web-calendar-annuler")} } }
    }
}

/// Personnalisation de la boîte à outils (`11-boite-a-outils.md` §3.6).
#[component]
fn Customise() -> Element {
    let _ = use_rev();
    let lists = with(|c| c.session.as_ref().and_then(|s| s.ed.toolbox.customise_lists().map(|(a, b)| (a.to_vec(), b.to_vec()))));
    let dock = with(|c| c.session.as_ref().map(|s| s.ed.toolbox.dock));
    let Some((shown, hidden)) = lists else {
        return rsx! {
            h2 { id: "modal-title", {crate::util::t("web-dialogs-personnaliser-boite-outils")} }
            p { {crate::util::t("web-dialogs-ouvrez-note-personnaliser-boite")} }
            div { class: "modal-actions", button { class: "btn", "data-autofocus": "1", onclick: move |_| close(), "OK" } }
        };
    };
    let tbm = |f: Box<dyn FnOnce(&mut nb_app::toolbox::Toolbox)>| {
        with(|c| {
            if let Some(s) = c.session.as_mut() {
                f(&mut s.ed.toolbox);
            }
        });
        core::refresh();
    };
    let n = shown.len();
    let bottom = matches!(dock, Some(nb_app::toolbox::Dock::Bottom));
    rsx! {
        h2 { id: "modal-title", {crate::util::t("web-dialogs-personnaliser-boite-outils")} }
        div { class: "field",
            span { {crate::util::t("web-dialogs-position")} }
            div { class: "segmented", role: "radiogroup", "aria-label": crate::util::t("web-dialogs-position-boite-outils"),
                button { role: "radio", "aria-checked": "{!bottom}", onclick: move |_| tbm(Box::new(|t| t.dock = nb_app::toolbox::Dock::Top)), {crate::util::t("web-dialogs-haut")} }
                button { role: "radio", "aria-checked": "{bottom}", onclick: move |_| tbm(Box::new(|t| t.dock = nb_app::toolbox::Dock::Bottom)), {crate::util::t("web-dialogs-bas")} }
            }
        }
        h3 { class: "small upper dim", {crate::util::t("web-dialogs-outils-affiches")} }
        ol { class: "cust-list",
            for (i, t) in shown.iter().cloned().enumerate() {
                li { key: "{t.id}", class: "cust-row",
                    super::Icon { name: super::toolbox::icon_of(t.kind, t.style.shape) }
                    span { class: "grow", "{t.label}" }
                    button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-dialogs-monter", &[("label", t.label.to_string())]), disabled: i == 0, onclick: move |_| tbm(Box::new(move |tb| tb.customise_move(i, i - 1))), Icon { name: "arrow-up" } }
                    button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-dialogs-descendre", &[("label", t.label.to_string())]), disabled: i + 1 >= n, onclick: move |_| tbm(Box::new(move |tb| tb.customise_move(i, i + 1))), Icon { name: "arrow-down" } }
                    if t.kind.can_duplicate() {
                        button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-dialogs-dupliquer", &[("label", t.label.to_string())]), onclick: move |_| tbm(Box::new(move |tb| { tb.customise_duplicate(i); })), Icon { name: "copy" } }
                    }
                    button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-dialogs-masquer", &[("label", t.label.to_string())]), disabled: n <= 1, onclick: move |_| tbm(Box::new(move |tb| tb.customise_hide(i))), Icon { name: "eye-off" } }
                }
            }
        }
        if !hidden.is_empty() {
            h3 { class: "small upper dim", {crate::util::t("web-dialogs-outils-masques")} }
            ul { class: "cust-list",
                for (i, t) in hidden.iter().cloned().enumerate() {
                    li { key: "{t.id}", class: "cust-row",
                        super::Icon { name: super::toolbox::icon_of(t.kind, t.style.shape) }
                        span { class: "grow dim", "{t.label}" }
                        button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-dialogs-afficher", &[("label", t.label.to_string())]), onclick: move |_| tbm(Box::new(move |tb| tb.customise_unhide(i))), Icon { name: "plus" } }
                    }
                }
            }
        }
        div { class: "modal-actions",
            button { class: "btn", onclick: move |_| { with(|c| { if let Some(s) = c.session.as_mut() { s.ed.toolbox.customise_cancel(); } c.ui.close_modal(); }); core::refresh(); }, {crate::util::t("web-calendar-annuler")} }
            button { class: "btn primary", onclick: move |_| { with(|c| { if let Some(s) = c.session.as_mut() { s.ed.toolbox.customise_done(); } c.save_toolbox(); c.ui.close_modal(); }); core::refresh(); }, "OK" }
        }
    }
}

pub fn goto_trash() {
    with(|c| c.ui.close_modal());
    core::select_collection(Collection::Trash);
}
