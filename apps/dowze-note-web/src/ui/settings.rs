//! Réglages (`41-reglages.md`) : modale à sections (liste à gauche, contenu à droite ; liste
//! puis détail sur écran étroit). Réglages persistés par `nb_app::prefs::Prefs`.

use dioxus::prelude::*;
use nb_app::prefs::{NotesView, SortBy};
use nb_app::toolbox::STABILIZATION;
use nb_app::types::{PageSize, PaperKind, Theme};
use nb_app::ui_state::{Modal, SettingsSection};

use super::pages::{paper_label, size_label};
use super::{use_rev, Icon};
use crate::core::{self, with};

/// Sections : (section, clé du libellé, icône).
const SECTIONS: [(SettingsSection, &str, &str); 8] = [
    (SettingsSection::Account, "web-settings-compte", "hard-drive"),
    (SettingsSection::Appearance, "web-settings-apparence", "palette"),
    (SettingsSection::NoteEditor, "web-settings-editeur-notes", "pen-line"),
    (SettingsSection::Handwriting, "web-settings-ecriture-dessin", "highlighter"),
    (SettingsSection::Library, "web-editor-bibliotheque", "files"),
    (SettingsSection::Sync, "web-settings-synchronisation", "cloud"),
    (SettingsSection::RecentlyDeleted, "web-settings-supprimees-recemment", "trash-2"),
    (SettingsSection::About, "web-settings-propos", "info"),
];

fn prefs(f: impl FnOnce(&mut nb_app::prefs::Prefs)) {
    with(|c| {
        f(&mut c.lib.prefs);
        c.lib.save_prefs();
    });
    core::apply_editor_prefs();
    core::refresh();
}

fn go(s: SettingsSection) {
    with(|c| {
        c.ui.recent_setting = s;
        c.ui.modal = Some(Modal::Settings(s));
    });
    core::refresh();
}

#[component]
fn Toggle(label: String, hint: String, on: bool, set: EventHandler<bool>) -> Element {
    rsx! {
        label { class: "setting",
            div { class: "grow", span { class: "s-label", "{label}" } if !hint.is_empty() { span { class: "dim small block", "{hint}" } } }
            input { r#type: "checkbox", role: "switch", checked: on, "aria-checked": "{on}", onchange: move |e: FormEvent| set.call(e.checked()) }
        }
    }
}

#[component]
pub fn Settings(section: SettingsSection) -> Element {
    let _ = use_rev();
    let p = with(|c| c.lib.prefs.clone());
    let title = SECTIONS.iter().find(|s| s.0 == section).map(|s| crate::util::t(s.1)).unwrap_or_else(|| crate::util::t("web-library-reglages-2"));
    let content = match section {
        SettingsSection::Account => rsx! {
            AccountCard {}
            crate::billing::PlanCard {}
            div { class: "card",
                h3 { {crate::util::t("web-calendar-calendrier")} }
                p { class: "small", {crate::util::t("web-settings-cours-reunions-venir-note")} }
                div { class: "row", button { class: "btn", onclick: move |_| { with(|c| c.ui.modal = None); crate::calendar::open(); }, Icon { name: "calendar" } span { {crate::util::t("web-settings-ouvrir-calendrier")} } } }
            }
            StorageCard {}
            div { class: "card",
                h3 { {crate::util::t("web-settings-archive-bibliotheque")} }
                p { class: "small", {crate::util::t("web-settings-toutes-notes-ntb-dossiers")} }
                div { class: "row",
                    button { class: "btn", onclick: move |_| crate::io::export_library(), Icon { name: "download" } span { {crate::util::t("web-settings-exporter-bibliotheque")} } }
                    button { class: "btn", onclick: move |_| crate::io::restore_library(), Icon { name: "upload" } span { {crate::util::t("web-settings-restaurer-archive")} } }
                }
            }
        },
        SettingsSection::Appearance => rsx! {
            div { class: "setting",
                span { class: "s-label grow", id: "theme-l", {crate::util::t("web-settings-theme")} }
                div { class: "segmented", role: "radiogroup", "aria-labelledby": "theme-l",
                    for (l, t) in [({crate::util::t("web-settings-clair")}, Theme::Light), ({crate::util::t("web-settings-sombre")}, Theme::Dark), ({crate::util::t("web-settings-systeme")}, Theme::System)] {
                        button { key: "{l}", role: "radio", "aria-checked": "{p.theme == t}", onclick: move |_| prefs(|p| p.theme = t), "{l}" }
                    }
                }
            }
            div { class: "setting",
                span { class: "s-label grow", id: "lang-l", {crate::util::t("web-settings-langue")} }
                select { "aria-labelledby": "lang-l", onchange: move |e: FormEvent| crate::locale::change(e.value()),
                    option { value: "auto", selected: crate::locale::preference() == "auto", {crate::util::t("web-settings-langue-navigateur")} }
                    for (tag, name) in crate::locale::NAMES.iter() { option { key: "{tag}", value: "{tag}", selected: crate::locale::preference() == *tag, "{name}" } }
                }
            }
        },
        SettingsSection::NoteEditor => rsx! {
            div { class: "setting",
                span { class: "s-label grow", {crate::util::t("web-settings-papier-nouvelles-notes")} }
                select { "aria-label": crate::util::t("web-settings-papier-nouvelles-notes"), onchange: move |e: FormEvent| { if let Some(k) = PaperKind::ALL.into_iter().find(|k| paper_label(*k) == e.value()) { prefs(|p| p.default_paper = k); } },
                    for k in PaperKind::ALL { option { key: "{paper_label(k)}", value: "{paper_label(k)}", selected: p.default_paper == k, "{paper_label(k)}" } }
                }
            }
            div { class: "setting",
                span { class: "s-label grow", {crate::util::t("web-settings-format-pages")} }
                select { "aria-label": crate::util::t("web-settings-format-pages"), onchange: move |e: FormEvent| { if let Some(s) = PageSize::ALL.into_iter().find(|s| size_label(*s) == e.value()) { prefs(|p| p.default_page_size = s); } },
                    for s in PageSize::ALL { option { key: "{size_label(s)}", value: "{size_label(s)}", selected: p.default_page_size == s, "{size_label(s)}" } }
                }
            }
            Toggle { label: crate::util::t("web-settings-titre-date"), hint: crate::util::t("web-settings-note-13-nov-2026"), on: p.dated_titles, set: move |v| prefs(|p| p.dated_titles = v) }
            Toggle { label: crate::util::t("web-settings-bibliotheque-cote-note"), hint: crate::util::t("web-settings-grand-ecran"), on: p.show_library_in_editor, set: move |v| { prefs(|p| p.show_library_in_editor = v); with(|c| c.sidebar_in_editor = v); } }
        },
        SettingsSection::Handwriting => rsx! {
            crate::recognize::RecognitionSettings {}
            Toggle { label: crate::util::t("web-settings-formes-parfaites"), hint: crate::util::t("web-settings-tracer-puis-maintenir-forme"), on: p.shape_detection, set: move |v| prefs(|p| p.shape_detection = v) }
            Toggle { label: crate::util::t("web-settings-lignes-droites"), hint: crate::util::t("web-settings-tracer-puis-maintenir-redresse"), on: p.straight_lines, set: move |v| prefs(|p| p.straight_lines = v) }
            Toggle { label: crate::util::t("web-settings-prediction-trait"), hint: crate::util::t("web-settings-reduit-retard-percu-encre"), on: p.prediction, set: move |v| prefs(|p| p.prediction = v) }
            Toggle { label: crate::util::t("web-settings-ecrire-avec-souris-ou"), hint: crate::util::t("web-settings-sinon-seul-stylet-ecrit"), on: p.draw_with_mouse, set: move |v| prefs(|p| p.draw_with_mouse = v) }
            div { class: "setting",
                span { class: "s-label grow", {crate::util::t("web-settings-stabilisation-defaut")} }
                select { "aria-label": crate::util::t("web-settings-stabilisation-defaut"), onchange: move |e: FormEvent| { if let Ok(i) = e.value().parse::<usize>() { prefs(|p| p.stabilization = STABILIZATION[i.min(3)]); } },
                    for (i, l) in [{crate::util::t("web-settings-aucune")}, {crate::util::t("web-settings-faible")}, {crate::util::t("web-settings-moyenne")}, {crate::util::t("web-settings-forte")}].iter().enumerate() { option { key: "{i}", value: "{i}", selected: (STABILIZATION[i] - p.stabilization).abs() < 0.05, "{l}" } }
                }
            }
        },
        SettingsSection::Library => rsx! {
            div { class: "setting",
                span { class: "s-label grow", {crate::util::t("web-settings-affichage-notes")} }
                div { class: "segmented", role: "radiogroup", "aria-label": crate::util::t("web-settings-affichage-notes"),
                    button { role: "radio", "aria-checked": "{p.notes_view == NotesView::Grid}", onclick: move |_| { with(|c| c.lib.set_view(NotesView::Grid)); core::refresh(); }, {crate::util::t("web-settings-grille")} }
                    button { role: "radio", "aria-checked": "{p.notes_view == NotesView::List}", onclick: move |_| { with(|c| c.lib.set_view(NotesView::List)); core::refresh(); }, {crate::util::t("web-settings-liste")} }
                }
            }
            div { class: "setting",
                span { class: "s-label grow", {crate::util::t("web-library-trier")} }
                select { "aria-label": crate::util::t("web-library-trier"), onchange: move |e: FormEvent| { let b = match e.value().as_str() { "m" => SortBy::Modified, "n" => SortBy::Name, _ => SortBy::Created }; with(|c| c.lib.set_sort(b, b == SortBy::Name)); core::refresh(); },
                    option { value: "c", selected: p.sort_by == SortBy::Created, {crate::util::t("web-library-date-creation")} }
                    option { value: "m", selected: p.sort_by == SortBy::Modified, {crate::util::t("web-library-date-modification")} }
                    option { value: "n", selected: p.sort_by == SortBy::Name, {crate::util::t("web-dialogs-nom")} }
                }
            }
            div { class: "setting", span { class: "s-label grow", {crate::util::t("web-library-recherches-recentes")} } button { class: "btn small", onclick: move |_| { prefs(|p| p.recent_searches = Default::default()); }, {crate::util::t("web-settings-effacer")} } }
        },
        SettingsSection::RecentlyDeleted => {
            let n = with(|c| c.lib.view().trash_count);
            rsx! {
                p { {crate::util::t("web-settings-notes-supprimees-restent-30")} }
                p { if n == 1 { {crate::util::t("web-settings-1-note-trouve-actuellement")} } else { {crate::util::tn("web-settings-notes-trouvent-actuellement", &[("n", crate::util::Arg::from(n))])} } }
                button { class: "btn", onclick: move |_| super::dialogs::goto_trash(), Icon { name: "trash-2" } span { {crate::util::t("web-settings-ouvrir-supprimees-recemment")} } }
            }
        }
        SettingsSection::About => rsx! { About {} },
        SettingsSection::Sync => rsx! { SyncSettings {} },
    };
    rsx! {
        div { class: "settings",
            nav { class: "settings-nav", "aria-label": crate::util::t("web-settings-sections-reglages"),
                h2 { id: "modal-title", {crate::util::t("web-library-reglages-2")} }
                ul { role: "list",
                    for (s, l, ic) in SECTIONS {
                        li { key: "{l}",
                            button { class: "sb-row", "aria-current": if s == section { "page" } else { "false" }, "data-selected": "{s == section}", onclick: move |_| go(s), Icon { name: ic } span { {crate::util::t(l)} } }
                        }
                    }
                }
            }
            section { class: "settings-body", "aria-labelledby": "settings-title",
                div { class: "settings-head",
                    h2 { id: "settings-title", "{title}" }
                    button { class: "icon-btn", "aria-label": crate::util::t("web-settings-fermer-reglages"), onclick: move |_| super::dialogs::close(), Icon { name: "x" } }
                }
                {content}
            }
        }
    }
}

#[component]
fn StorageCard() -> Element {
    let mut usage = use_signal(|| None::<(f64, f64)>);
    use_hook(move || {
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(v) = wasm_bindgen_futures::JsFuture::from(crate::persist::storage_estimate()).await {
                let get = |k: &str| js_sys::Reflect::get(&v, &k.into()).ok().and_then(|x| x.as_f64()).unwrap_or(0.0);
                usage.set(Some((get("usage"), get("quota"))));
            }
        });
    });
    let persisted = crate::persist::get().map(|p| p.persisted.get()).unwrap_or(false);
    rsx! {
        div { class: "card",
            h3 { {crate::util::t("web-settings-stockage")} }
            if let Some((u, q)) = usage() {
                p { {crate::util::tf("web-settings-utilise-mo-go-disponibles", &[("v0", format!("{:.1}", u / 1048576.0)), ("v1", format!("{:.1}", q / 1073741824.0))])} }
            }
            p { if persisted { {crate::util::t("web-settings-stockage-persistant-accorde-navigateur")} } else { {crate::util::t("web-settings-stockage-persistant-non-accorde")} } }
        }
    }
}

#[component]
fn About() -> Element {
    let backend = crate::canvas::backend_name();
    let pdf = {crate::util::t("web-settings-hayro-web-worker")};
    let lat = crate::canvas::latency_line();
    rsx! {
        div { class: "card",
            h3 { {crate::util::tf("web-settings-encre-web", &[("v0", format!("{}", env!("CARGO_PKG_VERSION")))])} }
            p { {crate::util::tf("web-settings-coquille-dioxus-web-canevas", &[("pdf", pdf.to_string())])} }
            p { class: "dim small", "GPU : {backend}" }
            if !lat.is_empty() { p { class: "dim small", {crate::util::tf("web-settings-mesures-session", &[("lat", lat.to_string())])} } }
        }
        div { class: "card",
            h3 { {crate::util::t("web-settings-licences")} }
            p { class: "small", {crate::util::t("web-settings-icones-lucide-isc-polices")} }
        }
    }
}

#[component]
fn SyncSettings() -> Element {
    let rec = crate::engines::sync_record();
    let mut url = use_signal(|| rec.as_ref().map(|r| r.url.clone()).unwrap_or_default());
    let mut token = use_signal(crate::engines::sync_token);
    let Some(rec) = rec else {
        return rsx! { p { {crate::util::t("web-settings-synchronisation-ne-tourne-que")} } };
    };
    rsx! {
        div { class: "card",
            h3 { {crate::util::t("web-settings-statut")} }
            p { role: "status", "data-sync": "{rec.label}", span { class: "sync-dot", "data-status": "{rec.status.label()}" } " {rec.label}" }
            if rec.enabled {
                p { class: "small dim", {crate::util::tn("web-settings-op-attente-envoi", &[("pending_ops", crate::util::Arg::from(rec.pending_ops))])} }
            }
            if let Some(e) = rec.last_error.clone() { p { class: "small danger-text", "{e}" } }
            if !rec.peers.is_empty() {
                p { class: "small", {crate::util::t("web-settings-presents")} {rec.peers.iter().map(|p| format!("{}{}", p.name, if p.can_edit { "" } else { " (lecture)" })).collect::<Vec<_>>().join(", ")} }
            }
        }
        div { class: "card",
            h3 { {crate::util::t("web-settings-serveur")} }
            p { class: "small dim", "Désactivée par défaut. Adresse du point WebSocket du serveur Dowze Note (ex. ws://127.0.0.1:8080/v1/sync) et jeton d'accès." }
            label { class: "field", span { {crate::util::t("web-find-adresse")} }
                input { r#type: "url", placeholder: "wss://…/v1/sync", value: "{url}", oninput: move |e: FormEvent| url.set(e.value()) } }
            label { class: "field", span { {crate::util::t("web-settings-jeton-acces")} }
                input { r#type: "password", autocomplete: "off", value: "{token}", oninput: move |e: FormEvent| token.set(e.value()) } }
            div { class: "row",
                button { class: "btn primary", onclick: move |_| { crate::engines::configure_sync(&url(), &token()); core::toast(if url().trim().is_empty() { crate::util::t("web-settings-synchronisation-desactivee") } else { crate::util::t("web-settings-synchronisation-configuree") }); }, {crate::util::t("web-calendar-enregistrer")} }
                if rec.enabled {
                    button { class: "btn", onclick: move |_| { url.set(String::new()); crate::engines::configure_sync("", ""); core::toast(crate::util::t("web-settings-synchronisation-desactivee")); }, {crate::util::t("web-settings-desactiver")} }
                }
            }
        }
    }
}

/// Compte Dowze Note : e-mail et mot de passe (comptes Supabase du serveur, `account.rs`).
#[component]
fn AccountCard() -> Element {
    let _ = use_rev();
    let mut server = use_signal(crate::account::default_server);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut name = use_signal(String::new);
    let mut register = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    if let Some((srv, mail)) = crate::account::signed_in() {
        return rsx! {
            div { class: "card",
                h3 { {crate::util::t("web-settings-compte-encre")} }
                p { {nb_app::i18n::t_args("account-signed-in-as", &[("email", mail.clone().into())])} }
                p { class: "dim small", {crate::util::tf("web-settings-serveur-notes-compte-apparaissent", &[("srv", srv.to_string())])} }
                button { class: "btn", onclick: move |_| { crate::account::sign_out(); core::refresh(); }, Icon { name: "x" } span { {nb_app::i18n::t("account-sign-out")} } }
            }
        };
    }
    let hosted = crate::account::default_server().starts_with("https://");
    let ready = email().contains('@') && password().chars().count() >= 8 && !server().trim().is_empty();
    rsx! {
        div { class: "card",
            h3 { {crate::util::t("web-settings-mode-local")} }
            p { {crate::util::t("web-settings-encre-fonctionne-sans-compte")} }
            h3 { if register() { {crate::util::t("web-account-create")} } else { {nb_app::i18n::t("auth-title")} } }
            p { class: "dim small", {crate::util::t("web-account-intro")} }
            if !hosted {
                label { class: "field", span { {nb_app::i18n::t("auth-server")} }
                    input { r#type: "url", value: "{server}", oninput: move |e: FormEvent| server.set(e.value()) } }
            }
            if register() {
                label { class: "field", span { {crate::util::t("web-account-name")} }
                    input { id: "login-name", r#type: "text", autocomplete: "name", value: "{name}", oninput: move |e: FormEvent| name.set(e.value()) } }
            }
            label { class: "field", span { {nb_app::i18n::t("auth-email")} }
                input { id: "login-email", r#type: "email", autocomplete: "email", value: "{email}", oninput: move |e: FormEvent| email.set(e.value()) } }
            label { class: "field", span { {crate::util::t("web-account-password")} }
                input { id: "login-password", r#type: "password", minlength: "8", autocomplete: if register() { "new-password" } else { "current-password" }, value: "{password}", oninput: move |e: FormEvent| password.set(e.value()) } }
            if let Some(e) = error() {
                p { class: "small", role: "alert", style: "color: var(--danger, #c0392b)", "{e}" }
            }
            div { class: "row",
                button { id: "login-send", class: "btn primary", disabled: busy() || !ready, onclick: move |_| {
                    busy.set(true);
                    error.set(None);
                    let (srv, mail, pw, nm, reg) = (server(), email(), password(), name(), register());
                    wasm_bindgen_futures::spawn_local(async move {
                        match crate::account::password_login(&srv, &mail, &pw, reg.then_some(nm.as_str())).await {
                            Ok(()) => {
                                password.set(String::new());
                                core::toast(nb_app::i18n::t_args("account-signed-in-as", &[("email", mail.clone().into())]));
                                core::refresh();
                            }
                            Err(e) => error.set(Some(e)),
                        }
                        busy.set(false);
                    });
                }, if busy() { {nb_app::i18n::t("auth-signing-in")} } else if register() { {crate::util::t("web-account-create")} } else { {crate::util::t("web-account-sign-in")} } }
                button { class: "btn", onclick: move |_| { register.set(!register()); error.set(None); },
                    if register() { {crate::util::t("web-account-switch-login")} } else { {crate::util::t("web-account-switch-register")} } }
            }
        }
    }
}
