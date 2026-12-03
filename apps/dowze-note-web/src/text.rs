//! Texte : zones de texte, tableaux, corps des notes sans pages, liens, recherche — tout passe
//! par la session de texte de **nb-app** (`EditCommand::Text*`, comme la coquille de bureau) ;
//! le texte, le curseur, la sélection et la composition IME sont dessinés par le canevas
//! (`CanvasView.text`). La coquille ne garde que le **pont IME** : un `<textarea id="ime-bridge">`
//! invisible posé sur le curseur reçoit le clavier (`keydown` → `TextKey`), la saisie
//! (`beforeinput` → `TextInsert`), la composition (`composition*` → `TextPreedit` /
//! `TextCommitPreedit`) et le presse-papiers (`copy` / `cut` / `paste`).

use std::cell::RefCell;
use std::rc::Rc;

use nb_app::commands::{EditCommand, EditReply, TextRecord};
use nb_app::text::TextService;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::core::{self, Session};
use crate::util::{by_id, perf_now};

thread_local! {
    static SERVICE: Rc<TextService> = Rc::new(TextService::new());
    static BRIDGE: RefCell<bool> = const { RefCell::new(false) };
    /// Saisie arrivée avant que la zone touchée soit en édition (rejouée par [`focus`]).
    static EARLY: RefCell<Option<Vec<EditCommand>>> = const { RefCell::new(None) };
}

/// Appui sur le canevas : avec l'outil Texte, le pont IME prend le focus **pendant le geste**
/// et la saisie qui précède la création de la zone est gardée. Renvoie `true` si c'est le cas.
pub fn arm_for_pointer() -> bool {
    let text_tool = core::try_with(|c| c.session.as_ref().is_some_and(|s| s.ed.toolbox.active_kind() == nb_app::toolbox::ToolKind::Text)).unwrap_or(false);
    if !text_tool {
        return false;
    }
    EARLY.with(|e| *e.borrow_mut() = Some(Vec::new()));
    if let Some(b) = by_id("ime-bridge") {
        let _ = b.focus();
    }
    // Rien n'est créé (appui hors de la page…) : la mémoire est abandonnée.
    crate::util::set_timeout(1500, || EARLY.with(|e| *e.borrow_mut() = None));
    true
}

/// Commande de saisie arrivée avant la session : gardée si un appui de l'outil Texte l'attend.
fn keep_early(cmd: &EditCommand) -> bool {
    if is_editing() {
        return false;
    }
    EARLY.with(|e| match e.borrow_mut().as_mut() {
        Some(v) => {
            v.push(cmd.clone());
            true
        }
        None => false,
    })
}

/// Service de texte de l'onglet (polices chargées une fois), partagé par les éditeurs et les
/// canevas.
pub fn service() -> Rc<TextService> {
    SERVICE.with(|s| s.clone())
}

/// Pont IME (une fois).
pub fn install() {
    if BRIDGE.with(|b| b.replace(true)) {
        return;
    }
    install_bridge();
    expose_debug();
}

/// Une zone est-elle en édition (le clavier va au texte) ?
pub fn is_editing() -> bool {
    core::try_with(|c| c.session.as_ref().is_some_and(|s| s.ed.text_session.is_some())).unwrap_or(false)
}

/// Applique une commande de texte à la note active ; suites (presse-papiers, lien, recherche).
pub fn apply(cmd: EditCommand) -> EditReply {
    let r = core::try_with(|c| {
        let Some(s) = c.session.as_mut() else { return EditReply::Error { message: {crate::util::t("web-io-aucune-note-ouverte")}.into() } };
        s.ed.text_service.get_or_insert_with(service);
        let r = s.ed.apply_with(cmd, perf_now(), &c.lib.store);
        s.ed.flush(&c.lib.store);
        r
    })
    .unwrap_or(EditReply::Error { message: {crate::util::t("web-text-occupe")}.into() });
    if let EditReply::Text(rec) = &r {
        handle_record(rec.clone());
    }
    view_changed();
    crate::canvas::request_redraw();
    core::refresh();
    r
}

/// Suites d'un résultat de texte.
pub fn handle_record(r: TextRecord) {
    if let Some(p) = &r.clipboard_plain {
        write_clipboard(p, r.clipboard_html.as_deref());
    }
    if r.wants_paste {
        read_clipboard_and_paste();
    }
    if let Some(url) = &r.open_link {
        open_link(url);
    }
    if let Some((url, text)) = &r.edit_link {
        core::with(|c| c.link_edit = Some(crate::core::LinkEdit { url: url.clone().unwrap_or_default(), text: text.clone() }));
        crate::util::focus_later("link-url");
    }
    if r.open_find {
        crate::ui::find::open();
    }
    if r.ended {
        blur_bridge();
    }
}

/// Lien touché : nouvel onglet (jamais dans l'application).
pub fn open_link(url: &str) {
    let u = url.trim();
    let safe = u.starts_with("http://") || u.starts_with("https://") || u.starts_with("mailto:");
    if safe {
        let _ = crate::util::window().open_with_url_and_target_and_features(u, "_blank", "noopener,noreferrer");
    } else {
        core::toast(crate::util::t("web-text-lien-non-pris-charge"));
    }
}

/// Termine l'édition (sortie de la note, Échap, changement d'outil).
pub fn end_editing() {
    let had = core::try_with(|c| {
        let s = c.session.as_mut()?;
        s.ed.text_session.as_ref()?;
        s.ed.text_end();
        s.ed.flush(&c.lib.store);
        Some(())
    })
    .flatten()
    .is_some();
    core::try_with(|c| c.link_edit = None);
    blur_bridge();
    if had {
        crate::canvas::request_redraw();
        core::refresh();
    }
}

/// Nouvelle zone ou zone touchée : le pont IME prend le focus.
pub fn focus() {
    view_changed();
    // Saisie tapée entre l'appui et la création de la zone : rejouée dans l'ordre.
    if let Some(early) = EARLY.with(|e| e.borrow_mut().take()) {
        let replay = move || {
            for c in early {
                apply(c);
            }
        };
        if is_editing() {
            replay();
        } else {
            crate::util::set_timeout(0, replay);
        }
    }
    crate::util::set_timeout(0, || {
        if let Some(b) = by_id("ime-bridge") {
            let _ = b.focus();
        }
    });
    core::refresh();
}

fn blur_bridge() {
    if let Some(b) = by_id("ime-bridge") {
        if crate::util::document().active_element().is_some_and(|a| a.id() == "ime-bridge") {
            let _ = b.blur();
            let _ = by_id("ink").map(|c| c.focus());
        }
    }
}

/// Place le pont IME sur le curseur (fenêtre des candidats au bon endroit).
pub fn view_changed() {
    // État emprunté (appel depuis l'image du canevas) : après la tâche en cours.
    let Some(ui) = core::try_with(|c| c.session.as_ref().and_then(|s| s.ed.text_ui().map(|u| (u, s.pane_x)))) else {
        crate::util::set_timeout(0, view_changed);
        return;
    };
    let Some(bridge) = by_id("ime-bridge") else { return };
    let st = bridge.style();
    match ui {
        Some((u, px)) => {
            let _ = st.set_property("left", &format!("{}px", px + u.caret.x));
            let _ = st.set_property("top", &format!("{}px", u.caret.y));
            let _ = st.set_property("height", &format!("{}px", u.caret.h.max(8.0)));
            let _ = st.set_property("font-size", &format!("{}px", (u.caret.h * 0.8).max(8.0)));
        }
        None => {
            let _ = st.set_property("left", "-1000px");
        }
    }
}

/// Clé d'état de l'édition (barre de mise en forme, menus) : l'interface est redessinée quand
/// elle change.
pub fn ui_key(s: &Session) -> Option<String> {
    let u = s.ed.text_ui()?;
    Some(format!("{}|{}{}{}{}|{:?}|{:?}|{:?}|{}|{}|{:.0},{:.0}", u.field, u.bold as u8, u.italic as u8, u.underline as u8, u.strikethrough as u8, u.link, u.slash, u.emoji, u.cell, u.body, u.frame.x, u.frame.y))
}

// ---------------------------------------------------------------------- presse-papiers

fn write_clipboard(plain: &str, _html: Option<&str>) {
    let nav = crate::util::window().navigator();
    let _ = nav.clipboard().write_text(plain);
}

fn read_clipboard_and_paste() {
    let nav = crate::util::window().navigator();
    let p = nav.clipboard().read_text();
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(v) = wasm_bindgen_futures::JsFuture::from(p).await {
            if let Some(plain) = v.as_string() {
                apply(EditCommand::TextPaste { plain, html: None, match_style: false });
            }
        }
    });
}

// ---------------------------------------------------------------------- pont IME

/// Nom de touche de nb-app (`"left"`, `"backspace"`…), sinon `None`.
fn key_name(k: &str) -> Option<&'static str> {
    Some(match k {
        "Enter" => "enter",
        "Tab" => "tab",
        "Backspace" => "backspace",
        "Delete" => "delete",
        "ArrowLeft" => "left",
        "ArrowRight" => "right",
        "ArrowUp" => "up",
        "ArrowDown" => "down",
        "Home" => "home",
        "End" => "end",
        "PageUp" => "pageup",
        "PageDown" => "pagedown",
        "Escape" => "escape",
        _ => return None,
    })
}

fn composing() -> bool {
    core::try_with(|c| c.session.as_ref().and_then(|s| s.ed.text_session.as_ref()).is_some_and(|t| t.editor.preedit.is_some())).unwrap_or(false)
}

fn install_bridge() {
    let Some(el) = by_id("ime-bridge") else { return };
    let ta: web_sys::HtmlTextAreaElement = el.unchecked_into();
    // Clavier : touches d'édition et raccourcis (le texte imprimable passe par beforeinput).
    {
        let ta2 = ta.clone();
        let cb = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |e: web_sys::KeyboardEvent| {
            if e.is_composing() || e.key_code() == 229 {
                return;
            }
            // Pas de zone en édition (session terminée ailleurs) : le clavier va aux raccourcis.
            if !is_editing() {
                if EARLY.with(|x| x.borrow().is_some()) {
                    // Touches nommées tapées très vite après l'appui : gardées aussi.
                    if let Some(n) = key_name(&e.key()).filter(|n| *n != "escape") {
                        e.prevent_default();
                        keep_early(&EditCommand::TextKey { key: n.into(), shift: e.shift_key(), alt: e.alt_key(), ctrl: e.ctrl_key(), meta: e.meta_key() });
                    }
                    return;
                }
                let _ = ta2.blur();
                return;
            }
            let key = e.key();
            let primary = if crate::util::is_apple() { e.meta_key() } else { e.ctrl_key() };
            // Copier / couper / coller : événements du presse-papiers (données riches).
            if primary && matches!(key.as_str(), "c" | "x" | "v" | "C" | "X" | "V") {
                return;
            }
            // ⌘F : barre de recherche de la note (aussi pendant l'édition).
            if primary && key.eq_ignore_ascii_case("f") {
                e.prevent_default();
                crate::ui::find::open();
                return;
            }
            let name = match key_name(&key) {
                Some(n) => n.to_string(),
                None if (primary || e.ctrl_key()) && key.chars().count() == 1 => key.to_lowercase(),
                None => return,
            };
            let r = apply(EditCommand::TextKey { key: name, shift: e.shift_key(), alt: e.alt_key(), ctrl: e.ctrl_key(), meta: e.meta_key() });
            if matches!(r, EditReply::Text(_)) {
                e.prevent_default();
                e.stop_propagation();
            }
            ta2.set_value("");
        });
        let _ = ta.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    // Saisie (hors composition) ; les retraits « mot » et les retours à la ligne passent par
    // les touches nommées (les claviers virtuels n'envoient que beforeinput).
    {
        let ta2 = ta.clone();
        let cb = Closure::<dyn FnMut(web_sys::InputEvent)>::new(move |e: web_sys::InputEvent| {
            let kind = e.input_type();
            if e.is_composing() || kind == "insertCompositionText" {
                return;
            }
            let data = e.data().unwrap_or_default();
            let key = |k: &str, alt: bool, shift: bool| EditCommand::TextKey { key: k.into(), shift, alt, ctrl: false, meta: false };
            let cmd = match kind.as_str() {
                "insertText" | "insertReplacementText" if !data.is_empty() => Some(EditCommand::TextInsert { text: data }),
                "insertLineBreak" => Some(key("enter", false, true)),
                "insertParagraph" => Some(key("enter", false, false)),
                "deleteContentBackward" => Some(key("backspace", false, false)),
                "deleteWordBackward" => Some(key("backspace", true, false)),
                "deleteContentForward" => Some(key("delete", false, false)),
                _ => None,
            };
            if let Some(cmd) = cmd {
                e.prevent_default();
                if !keep_early(&cmd) {
                    apply(cmd);
                }
            }
            ta2.set_value("");
        });
        let _ = ta.add_event_listener_with_callback("beforeinput", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    // Composition IME (accents morts, CJK, dictée).
    {
        let cb = Closure::<dyn FnMut(web_sys::CompositionEvent)>::new(move |e: web_sys::CompositionEvent| {
            let data = e.data().unwrap_or_default();
            if data.is_empty() && !composing() {
                return;
            }
            let len = data.len() as u32;
            apply(if data.is_empty() { EditCommand::TextCancelPreedit } else { EditCommand::TextPreedit { text: data, cursor: Some((len, len)) } });
        });
        let _ = ta.add_event_listener_with_callback("compositionupdate", cb.as_ref().unchecked_ref());
        cb.forget();
        let ta2 = ta.clone();
        let cb = Closure::<dyn FnMut(web_sys::CompositionEvent)>::new(move |e: web_sys::CompositionEvent| {
            let data = e.data().unwrap_or_default();
            apply(if data.is_empty() { EditCommand::TextCancelPreedit } else { EditCommand::TextCommitPreedit { text: data } });
            ta2.set_value("");
        });
        let _ = ta.add_event_listener_with_callback("compositionend", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    // Presse-papiers (données riches : HTML).
    for kind in ["copy", "cut"] {
        let cb = Closure::<dyn FnMut(web_sys::ClipboardEvent)>::new(move |e: web_sys::ClipboardEvent| {
            let cut = e.type_() == "cut";
            let r = core::try_with(|c| {
                let s = c.session.as_mut()?;
                let r = s.ed.apply_with(if cut { EditCommand::TextCut } else { EditCommand::TextCopy }, perf_now(), &c.lib.store);
                s.ed.flush(&c.lib.store);
                Some(r)
            })
            .flatten();
            if let (Some(EditReply::Text(r)), Some(dt)) = (r, e.clipboard_data()) {
                if let Some(p) = &r.clipboard_plain {
                    let _ = dt.set_data("text/plain", p);
                    if let Some(h) = &r.clipboard_html {
                        let _ = dt.set_data("text/html", h);
                    }
                    e.prevent_default();
                }
            }
            crate::canvas::request_redraw();
        });
        let _ = ta.add_event_listener_with_callback(kind, cb.as_ref().unchecked_ref());
        cb.forget();
    }
    {
        let cb = Closure::<dyn FnMut(web_sys::ClipboardEvent)>::new(move |e: web_sys::ClipboardEvent| {
            let Some(dt) = e.clipboard_data() else { return };
            let plain = dt.get_data("text/plain").unwrap_or_default();
            let html = dt.get_data("text/html").ok().filter(|h| !h.is_empty());
            e.prevent_default();
            apply(EditCommand::TextPaste { plain, html, match_style: false });
        });
        let _ = ta.add_event_listener_with_callback("paste", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

/// Diagnostic (`dowzeNote.textDebug()`) : champ édité, texte des zones.
pub fn debug_json() -> String {
    let ed = core::try_with(|c| {
        c.session.as_ref().map(|s| {
            let st = s.ed.note.state();
            let blocks: Vec<String> = st.live_entities().filter_map(|e| st.text(e.id).map(|t| t.plain_text())).collect();
            let ui = s.ed.text_ui();
            serde_json::json!({
                "editing": ui.as_ref().map(|u| u.field.clone()),
                "selection": ui.as_ref().map(|u| [u.selection.0, u.selection.1]),
                "caret": ui.as_ref().map(|u| [u.caret.x, u.caret.y, u.caret.h]),
                "body": st.text(nb_model::op::BODY_TEXT).map(|t| t.plain_text()),
                "model_blocks": blocks,
                "find": s.ed.find_status(),
                "log": s.ed.note.log().len(),
            })
        })
    })
    .flatten();
    serde_json::json!({ "session": ed }).to_string()
}

fn expose_debug() {
    let f = Closure::<dyn Fn() -> String>::new(debug_json);
    crate::util::expose("textDebug", f.as_ref());
    f.forget();
    // Commande de texte scriptée (tests) : `dowzeNote.textCmd('{"TextInsert":{"text":"…"}}')` n'est
    // pas possible (EditCommand n'est pas sérialisable) ; on expose les plus utiles.
    let ins = Closure::<dyn Fn(String)>::new(|t: String| {
        apply(EditCommand::TextInsert { text: t });
    });
    crate::util::expose("textInsert", ins.as_ref());
    ins.forget();
    let key = Closure::<dyn Fn(String, bool)>::new(|k: String, meta: bool| {
        apply(EditCommand::TextKey { key: k, shift: false, alt: false, ctrl: !crate::util::is_apple() && meta, meta: crate::util::is_apple() && meta });
    });
    crate::util::expose("textKey", key.as_ref());
    key.forget();
}
