//! Raccourcis clavier globaux (`10-editeur.md` §5, `11-boite-a-outils.md` §5, `04` §5).

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use nb_app::commands::EditCommand as C;

use crate::core::{self, with, Screen};
use crate::ui::editor::cmd;

pub fn install() {
    let down = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(on_key);
    let _ = crate::util::window().add_event_listener_with_callback("keydown", down.as_ref().unchecked_ref());
    down.forget();
    let up = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(|e: web_sys::KeyboardEvent| {
        if e.key() == " " {
            crate::canvas::set_space(false);
        }
    });
    let _ = crate::util::window().add_event_listener_with_callback("keyup", up.as_ref().unchecked_ref());
    up.forget();
}

fn on_key(e: web_sys::KeyboardEvent) {
    if !core::ready() || e.default_prevented() {
        return;
    }
    let key = e.key();
    let primary = if crate::util::is_apple() { e.meta_key() } else { e.ctrl_key() };
    let shift = e.shift_key();
    let (screen, modal) = with(|c| (c.screen, c.ui.modal.is_some()));
    let editing_text = crate::text::is_editing() && crate::util::document().active_element().map(|a| a.id() == "ime-bridge").unwrap_or(false);
    let in_field = crate::util::typing_in_field();
    if key == "Escape" {
        if crate::a11y::help_open() {
            crate::a11y::close_help();
            return;
        }
        let closed = with(|c| c.ui.escape());
        if closed {
            core::refresh();
            return;
        }
        if screen == Screen::Editor {
            with(|c| {
                if let Some(s) = c.session.as_mut() {
                    s.ed.clear_selection();
                }
                c.selection_bar = false;
            });
            crate::canvas::request_redraw();
            core::refresh();
        }
        return;
    }
    if modal || editing_text || crate::a11y::help_open() {
        return;
    }
    // Fenêtre des raccourcis : ? (hors champ) ou ⌘/.
    if (key == "?" && !in_field && !primary) || (primary && key == "/") {
        e.prevent_default();
        crate::a11y::open_help();
        return;
    }
    // Audio : ⌘R, Espace (lecture), ⌘⇧← / →.
    if screen == Screen::Editor && !in_field && crate::audio::key(&key, primary, shift) {
        e.prevent_default();
        return;
    }
    // Raccourcis avec modificateur (aussi depuis un champ, sauf édition de texte).
    if primary {
        let k = key.to_ascii_lowercase();
        let handled = match k.as_str() {
            "," => {
                with(|c| c.ui.open_settings());
                true
            }
            "n" if !in_field => {
                core::new_note(false);
                true
            }
            "f" if screen == Screen::Library => {
                crate::util::focus_later("search-input");
                true
            }
            "f" if screen == Screen::Editor => {
                crate::ui::find::open();
                true
            }
            "k" if !in_field => {
                crate::ui::extras::open_switcher(e.alt_key());
                true
            }
            "\\" | "|" if screen == Screen::Editor && shift => {
                crate::ui::editor::toggle_focus_mode();
                true
            }
            "z" if screen == Screen::Editor && !in_field => {
                if shift {
                    crate::ui::editor::redo()
                } else {
                    crate::ui::editor::undo()
                }
                true
            }
            "y" if screen == Screen::Editor && !in_field && !crate::util::is_apple() => {
                crate::ui::editor::redo();
                true
            }
            "0" if screen == Screen::Editor => {
                cmd(C::ZoomReset);
                true
            }
            "=" | "+" if screen == Screen::Editor => {
                cmd(C::ZoomStep { dir: 1 });
                true
            }
            "-" if screen == Screen::Editor => {
                cmd(C::ZoomStep { dir: -1 });
                true
            }
            "p" if screen == Screen::Editor && e.alt_key() => {
                with(|c| c.ui.toggle_page_manager());
                true
            }
            "p" if screen == Screen::Editor => {
                crate::io::print_current();
                true
            }
            "a" if screen == Screen::Editor && !in_field => {
                cmd(C::SelectAll);
                with(|c| c.selection_bar = c.session.as_ref().map(|s| !s.ed.selection.is_empty()).unwrap_or(false));
                true
            }
            "c" if screen == Screen::Editor && !in_field && has_selection() => {
                cmd(C::Copy);
                true
            }
            "x" if screen == Screen::Editor && !in_field && has_selection() => {
                cmd(C::Cut);
                true
            }
            "v" if screen == Screen::Editor && !in_field && with(|c| c.session.as_ref().map(|s| s.ed.can_paste()).unwrap_or(false)) => {
                cmd(C::Paste { at: None });
                true
            }
            "d" if screen == Screen::Editor && !in_field && has_selection() => {
                cmd(C::Duplicate);
                true
            }
            "g" if screen == Screen::Editor && !in_field && has_selection() => {
                cmd(if shift { C::Ungroup } else { C::Group });
                true
            }
            d if screen == Screen::Editor && !in_field && d.len() == 1 && d.chars().next().is_some_and(|c| c.is_ascii_digit() && c != '0') => {
                let n = d.parse::<usize>().unwrap_or(1);
                crate::ui::toolbox::tb(|t| {
                    t.shortcut(n);
                });
                true
            }
            _ => false,
        };
        if handled {
            e.prevent_default();
            core::refresh();
        }
        return;
    }
    if in_field || screen != Screen::Editor || e.alt_key() || e.ctrl_key() || e.meta_key() {
        return;
    }
    let ro = with(|c| c.read_only());
    match key.as_str() {
        " " => {
            crate::canvas::set_space(true);
            e.prevent_default();
        }
        "Delete" | "Backspace" if has_selection() && !ro => {
            cmd(C::Delete);
            with(|c| c.selection_bar = false);
            e.prevent_default();
        }
        "ArrowDown" | "ArrowUp" | "ArrowLeft" | "ArrowRight" => {
            let (dx, dy) = match key.as_str() {
                "ArrowDown" => (0.0, nb_app::editor::KEY_SCROLL_PX),
                "ArrowUp" => (0.0, -nb_app::editor::KEY_SCROLL_PX),
                "ArrowLeft" => (-nb_app::editor::KEY_SCROLL_PX, 0.0),
                _ => (nb_app::editor::KEY_SCROLL_PX, 0.0),
            };
            if crate::util::document().active_element().map(|a| a.id() == "ink").unwrap_or(false) {
                crate::ui::editor::edit(|ed| ed.scroll_by(dx, dy, crate::util::perf_now()));
                crate::text::view_changed();
                e.prevent_default();
            }
        }
        "PageDown" | "PageUp" => {
            cmd(C::PageStep { dir: if key == "PageDown" { 1 } else { -1 } });
            e.prevent_default();
        }
        // Raccourcis à une lettre (outils) : seulement quand le canevas a le focus (WCAG 2.1.4).
        k if k.chars().count() == 1 && !ro && canvas_focused() => {
            let ch = k.chars().next().unwrap_or(' ');
            let mut changed = false;
            crate::ui::toolbox::tb(|t| changed = t.letter_shortcut(ch, shift));
            if changed {
                crate::text::end_editing();
                with(|c| c.ui.on_tool_changed());
                e.prevent_default();
            }
        }
        _ => {}
    }
}

fn canvas_focused() -> bool {
    crate::util::document().active_element().is_none_or(|a| a.id() == "ink" || a.tag_name() == "BODY")
}

fn has_selection() -> bool {
    with(|c| c.session.as_ref().map(|s| !s.ed.selection.is_empty()).unwrap_or(false))
}
