//! Raccourcis clavier globaux.

use crate::state::{AppState, Selection, Tool, View};
use dioxus::prelude::*;
use dowze_note_core::lasso;

pub fn set_tool(mut app: AppState, t: Tool) {
    app.tools.write().tool = t;
    if t != Tool::Lasso {
        app.selection.set(Selection::default());
    }
}

pub fn delete_selection(mut app: AppState) {
    let sel = app.selection.peek().clone();
    if sel.ids.is_empty() {
        return;
    }
    app.edit(move |n| {
        if let Some(p) = n.pages.get_mut(sel.page) {
            p.remove(&sel.ids);
        }
    });
    app.selection.set(Selection::default());
}

pub fn copy_selection(mut app: AppState) {
    let sel = app.selection.peek().clone();
    let copied = app.note.peek().as_ref().and_then(|n| n.pages.get(sel.page)).map(|p| lasso::copy(p, &sel.ids)).unwrap_or_default();
    if !copied.is_empty() {
        app.clipboard.set(copied);
        app.toast("Sélection copiée");
    }
}

pub fn paste(mut app: AppState) {
    let clip = app.clipboard.peek().clone();
    if clip.is_empty() {
        return;
    }
    let page = *app.current_page.peek();
    let mut ids = Vec::new();
    app.edit(|n| {
        if let Some(p) = n.pages.get_mut(page) {
            ids = lasso::paste(p, &clip, 16.0);
        }
    });
    app.tools.write().tool = Tool::Lasso;
    app.selection.set(Selection { page, ids });
}

pub fn handle_key(app: AppState, e: KeyboardEvent) {
    if *app.view.peek() != View::Editor {
        return;
    }
    let m = e.modifiers();
    let cmd = m.contains(Modifiers::META) || m.contains(Modifiers::CONTROL);
    let shift = m.contains(Modifiers::SHIFT);
    match e.key() {
        Key::Character(c) => {
            let c = c.to_lowercase();
            match (cmd, c.as_str()) {
                (true, "z") if shift => app.redo(),
                (true, "z") => app.undo(),
                (true, "y") => app.redo(),
                (true, "c") => copy_selection(app),
                (true, "v") => paste(app),
                (true, "x") => {
                    copy_selection(app);
                    delete_selection(app);
                }
                (true, "d") => {
                    copy_selection(app);
                    paste(app);
                }
                (false, "p") => set_tool(app, Tool::Pen),
                (false, "h") => set_tool(app, Tool::Highlighter),
                (false, "e") => set_tool(app, Tool::Eraser),
                (false, "l") => set_tool(app, Tool::Lasso),
                (false, "t") => set_tool(app, Tool::Text),
                (false, "s") => set_tool(app, Tool::Shape),
                (false, "k") => set_tool(app, Tool::Laser),
                (false, "u") => set_tool(app, Tool::Tape),
                (false, " ") => set_tool(app, Tool::Hand),
                (false, "+") | (false, "=") => {
                    let mut z = app.zoom;
                    let v = (*z.peek() * 1.15).min(4.0);
                    z.set(v);
                }
                (false, "-") => {
                    let mut z = app.zoom;
                    let v = (*z.peek() / 1.15).max(0.3);
                    z.set(v);
                }
                _ => return,
            }
            e.prevent_default();
        }
        Key::Backspace | Key::Delete => {
            if !app.selection.peek().ids.is_empty() {
                delete_selection(app);
                e.prevent_default();
            }
        }
        Key::Escape => {
            let mut a = app;
            a.selection.set(Selection::default());
            a.modal.set(None);
        }
        _ => {}
    }
}
