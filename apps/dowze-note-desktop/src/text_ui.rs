//! Texte dans le canevas (coquille de bureau) : le texte, le curseur, la sélection et la
//! composition IME sont dessinés par `nb-text` ; un `TextInput` Slint invisible, posé sur le
//! curseur, ne sert que de source clavier et IME. Chaque action passe par les commandes
//! `EditCommand::Text*` de `nb-app` (même chemin que les autres coquilles).
//!
//! Aussi : liens (⌘K, ⌘ + clic), recherche et remplacement dans la note (⌘F), tableaux,
//! formules (aperçu direct sur la page), corps de la note en disposition sans pages.
//!
//! Module enfant de `window.rs` (partage `Win`, `edit`, la macro `on!`).

use super::*;
use nb_app::commands::TextRecord;

/// Panneau du champ édité (sinon le panneau actif).
fn text_pane(win: &Win) -> usize {
    win.panes.iter().position(|p| p.as_ref().is_some_and(|p| p.ed.text_session.is_some())).unwrap_or(if win.panes[win.focused].is_some() { win.focused } else { 0 })
}

/// Applique une commande de texte au panneau du champ édité.
fn apply_text(win: &mut Win, cmd: EditCommand) -> EditReply {
    let i = text_pane(win);
    let Win { panes, lib, text, .. } = win;
    match panes[i].as_mut() {
        Some(p) => {
            p.ed.text_service.get_or_insert_with(|| text.clone());
            p.ed.apply_with(cmd, mono_ms(), &lib.store)
        }
        None => EditReply::Error { message: tr("web-io-aucune-note-ouverte") },
    }
}

/// Presse-papiers du système.
fn clipboard_set(plain: &str, html: Option<&str>) {
    let Ok(mut c) = arboard::Clipboard::new() else { return };
    let _ = match html {
        Some(h) => c.set_html(h, Some(plain)),
        None => c.set_text(plain),
    };
}

fn clipboard_get() -> Option<(String, Option<String>)> {
    let mut c = arboard::Clipboard::new().ok()?;
    let html = c.get().html().ok();
    let plain = c.get_text().ok().unwrap_or_default();
    (!plain.is_empty() || html.is_some()).then_some((plain, html))
}

/// Suite d'un résultat de texte : presse-papiers, lien, popover, recherche.
fn handle_record(w: &Rc<RefCell<Win>>, r: TextRecord) {
    if let Some(p) = &r.clipboard_plain {
        clipboard_set(p, r.clipboard_html.as_deref());
    }
    if r.wants_paste {
        if let Some((plain, html)) = clipboard_get() {
            let mut win = w.borrow_mut();
            apply_text(&mut win, EditCommand::TextPaste { plain, html, match_style: false });
        }
    }
    if let Some(url) = &r.open_link {
        if let Err(e) = crate::platform::open_url(url) {
            w.borrow_mut().toast(&e);
        }
    }
    if let Some((url, text)) = &r.edit_link {
        let win = w.borrow();
        if let Some(a) = win.app() {
            let e = a.global::<Ed>();
            e.set_link_url(url.clone().unwrap_or_default().into());
            e.set_link_text(text.clone().into());
            e.set_link_open(true);
        }
    }
    if r.open_find {
        open_find(w);
    }
    if r.ended {
        let win = w.borrow();
        if let Some(a) = win.app() {
            request_keys_focus(&a, "fin du texte");
        }
    }
}

/// Après une commande de texte : écriture, vues, redessin.
fn after(w: &Rc<RefCell<Win>>) {
    let mut win = w.borrow_mut();
    win.after_edit();
}

/// Ouvre la barre de recherche (requête : sélection du texte édité, sinon la précédente).
pub(super) fn open_find(w: &Rc<RefCell<Win>>) {
    let win = w.borrow();
    let sel = win.panes.iter().flatten().find_map(|p| p.ed.text_session.as_ref().map(|s| s.editor.selected_text())).filter(|s| !s.is_empty() && !s.contains('\n'));
    if let Some(a) = win.app() {
        let e = a.global::<Ed>();
        if let Some(q) = sel {
            e.set_find_query(q.into());
        }
        e.set_find_open(true);
        e.set_find_focus_request(e.get_find_focus_request() + 1);
        let (q, c, wd) = (e.get_find_query().to_string(), e.get_find_case(), e.get_find_word());
        drop(win);
        if !q.is_empty() {
            find(w, &q, c, wd);
        }
    }
}

fn set_find_status(w: &Rc<RefCell<Win>>, r: &TextRecord) {
    let win = w.borrow();
    if let Some(a) = win.app() {
        let s = match (r.find_count, r.find_current) {
            (0, _) => tr("web-find-aucun-resultat"),
            (n, Some(c)) => tr2("desktop-text-sur", c + 1, n),
            (n, None) => tr1("desktop-text-resultat-s", n),
        };
        a.global::<Ed>().set_find_status(if a.global::<Ed>().get_find_query().is_empty() { "".into() } else { s.into() });
    }
}

fn find(w: &Rc<RefCell<Win>>, q: &str, case: bool, word: bool) {
    let r = {
        let mut win = w.borrow_mut();
        let i = if win.panes[win.focused].is_some() { win.focused } else { 0 };
        let svc = win.text.clone();
        match win.panes[i].as_mut() {
            Some(p) => {
                p.ed.text_service.get_or_insert(svc);
                p.ed.apply(EditCommand::Find { query: q.to_string(), case_sensitive: case, whole_word: word }, mono_ms())
            }
            None => return,
        }
    };
    if let EditReply::Text(r) = r {
        set_find_status(w, &r);
    }
    w.borrow_mut().push_editor();
    w.borrow().request_redraw();
}

fn find_cmd(w: &Rc<RefCell<Win>>, cmd: EditCommand) {
    let r = {
        let mut win = w.borrow_mut();
        let i = if win.panes[win.focused].is_some() { win.focused } else { 0 };
        let Win { panes, lib, .. } = &mut *win;
        match panes[i].as_mut() {
            Some(p) => p.ed.apply_with(cmd, mono_ms(), &lib.store),
            None => return,
        }
    };
    if let EditReply::Text(r) = r {
        set_find_status(w, &r);
    }
    after(w);
}

/// Le champ édité a-t-il une session (le clavier va au texte) ?
pub(super) fn editing(win: &Win) -> bool {
    win.panes.iter().flatten().any(|p| p.ed.text_session.is_some())
}

/// Menu Édition pendant l'édition du texte (les raccourcis ⌘C… sont pris par la barre des
/// menus avant le champ). Renvoie `true` si l'action a été traitée.
pub(super) fn menu_text(w: &Rc<RefCell<Win>>, cmd: &str) -> bool {
    if cmd == "find" {
        open_find(w);
        return true;
    }
    if !editing(&w.borrow()) {
        return false;
    }
    let c = match cmd {
        "copy" => EditCommand::TextCopy,
        "cut" => EditCommand::TextCut,
        "paste" => {
            let Some((plain, html)) = clipboard_get() else { return true };
            EditCommand::TextPaste { plain, html, match_style: false }
        }
        "select-all" => EditCommand::TextKey { key: "a".into(), shift: false, alt: false, ctrl: !cfg!(target_os = "macos"), meta: cfg!(target_os = "macos") },
        _ => return false,
    };
    let r = apply_text(&mut w.borrow_mut(), c);
    if let EditReply::Text(r) = r {
        handle_record(w, r);
    }
    after(w);
    true
}

/// Pousse l'état de l'édition vers Slint (curseur, barre, menus).
/// Miroir du champ caché (texte, curseur en caractères) et état de la note à la dernière saisie
/// (champ en édition, sélection) : si la note a bougé autrement, le champ est vidé.
#[derive(Default)]
struct ImeField {
    text: String,
    caret: usize,
    field: String,
    selection: Option<(usize, usize)>,
}

thread_local! {
    static IME: RefCell<ImeField> = RefCell::new(ImeField::default());
}

/// Vide le champ caché (Slint) et son miroir.
fn reset_ime(a: &AppWindow, field: &str, selection: Option<(usize, usize)>) {
    let had_text = IME.with(|m| {
        let mut m = m.borrow_mut();
        let had = !m.text.is_empty();
        *m = ImeField { field: field.to_string(), selection, ..Default::default() };
        had
    });
    if had_text {
        let e = a.global::<Ed>();
        e.set_ime_reset(e.get_ime_reset() + 1);
    }
}

pub(super) fn push_text(win: &Win, a: &AppWindow) {
    let e = a.global::<Ed>();
    let mut found = None;
    for (i, p) in win.panes.iter().enumerate() {
        if let Some(u) = p.as_ref().and_then(|p| p.ed.text_ui()) {
            found = Some((i, u));
        }
    }
    match found {
        Some((i, u)) => {
            // Curseur déplacé (clic, flèches, autre commande) ou autre champ : le champ caché
            // repart vide, sinon le clavier croirait encore à son ancien contexte.
            let moved = IME.with(|m| {
                let m = m.borrow();
                m.field != u.field || m.selection.is_some_and(|s| s != u.selection)
            });
            if moved && !u.composing {
                reset_ime(a, &u.field, Some(u.selection));
            }
            let pane_x = if i == 1 { a.get_pane_a_w() + 8.0 } else { 0.0 };
            if e.get_text_editing().as_str() != u.field {
                e.set_text_editing(u.field.clone().into());
            }
            e.set_text_pane(i as i32);
            e.set_caret_x(u.caret.x);
            e.set_caret_y(u.caret.y);
            e.set_caret_h(u.caret.h.max(8.0));
            e.set_tbar_x(pane_x + u.frame.x);
            e.set_tbar_y(u.frame.y.max(56.0));
            e.set_text_bold(u.bold);
            e.set_text_italic(u.italic);
            e.set_text_underline(u.underline);
            e.set_text_strike(u.strikethrough);
            e.set_text_cell(u.cell);
            e.set_text_body(u.body);
            e.set_text_link(u.link.unwrap_or_default().into());
            let menu = u.slash.or(u.emoji);
            match menu {
                Some((items, active)) => {
                    e.set_slash_items(ModelRc::new(VecModel::from(items.into_iter().map(SharedString::from).collect::<Vec<_>>())));
                    e.set_slash_active(active as i32);
                    e.set_slash_open(true);
                }
                None => {
                    e.set_slash_open(false);
                    e.set_slash_active(-1);
                }
            }
        }
        None => {
            reset_ime(a, "", None);
            if !e.get_text_editing().is_empty() {
                e.set_text_editing("".into());
            }
            e.set_slash_open(false);
            e.set_link_open(false);
        }
    }
}

/// Nouveau champ en édition : le champ caché reprend le focus.
pub(super) fn focus_text(win: &Win) {
    if let Some(a) = win.app() {
        let e = a.global::<Ed>();
        push_text(win, &a);
        e.set_text_focus_request(e.get_text_focus_request() + 1);
    }
}

/// Outil Texte : appui sur une formule → son popover d'édition. Renvoie `true` si traité.
pub(super) fn math_click(win: &mut Win, pane: usize, x: f32, y: f32) -> bool {
    let Some(p) = win.panes[pane].as_mut() else { return false };
    if p.ed.toolbox.active_kind() != ToolKind::Text {
        return false;
    }
    let d = p.ed.viewport.screen_to_doc(x, y);
    let Some((id, latex)) = p.ed.math_at(d) else { return false };
    p.ed.text_end();
    if let Some(a) = win.app() {
        let e = a.global::<Ed>();
        e.set_math_id(nb_app::commands::entity_key(id).into());
        e.set_math_latex(latex.into());
        e.set_math_error("".into());
        e.set_math_open(true);
    }
    true
}

pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let e = app.global::<Ed>();
    on!(e, on_text_key, win, |key, shift, alt, ctrl, meta| {
        // Slint donne ⌘ comme « control » sur macOS : on rétablit la convention de nb-text.
        let (ctrl, meta) = if cfg!(target_os = "macos") { (meta, ctrl) } else { (ctrl, meta) };
        let key = key.to_string();
        let k = if key.chars().count() == 1 { key.to_lowercase() } else { key };
        let r = apply_text(&mut win.borrow_mut(), EditCommand::TextKey { key: k, shift, alt, ctrl, meta });
        let handled = matches!(r, EditReply::Text(_));
        if let EditReply::Text(r) = r {
            handle_record(&win, r);
        }
        after(&win);
        handled
    });
    on!(e, on_text_input, win, |text| {
        if std::env::var_os("DOWZE_NOTE_DEBUG").is_some() {
            eprintln!("texte : saisie {text:?}");
        }
        apply_text(&mut win.borrow_mut(), EditCommand::TextInsert { text: text.to_string() });
        win.borrow_mut().ui.on_text_typing();
        after(&win);
    });
    on!(e, on_text_ime, win, |text, cursor| {
        let text = text.to_string();
        let caret = nb_app::ime::char_index(&text, usize::try_from(cursor).unwrap_or(0));
        let (old, old_caret) = IME.with(|m| {
            let m = m.borrow();
            (m.text.clone(), m.caret)
        });
        let d = nb_app::ime::ime_diff(&old, &text, old_caret, caret);
        if std::env::var_os("DOWZE_NOTE_DEBUG").is_some() {
            eprintln!("texte : champ {text:?} → {d:?}");
        }
        let (field, selection) = {
            let mut w = win.borrow_mut();
            if !d.is_noop() {
                apply_text(&mut w, EditCommand::TextImeEdit { move_before: d.move_before, delete_before: d.delete_before, delete_after: d.delete_after, insert: d.insert.clone(), move_after: d.move_after });
                if d.changes_text() {
                    w.ui.on_text_typing();
                }
            }
            let u = w.panes.iter().flatten().find_map(|p| p.ed.text_ui());
            (u.as_ref().map(|u| u.field.clone()).unwrap_or_default(), u.map(|u| u.selection))
        };
        // Miroir à jour ; au-delà de MAX_FIELD, vidé à une coupure de mot.
        let long = text.chars().count() > nb_app::ime::MAX_FIELD && text.ends_with(char::is_whitespace);
        IME.with(|m| *m.borrow_mut() = ImeField { text, caret, field: field.clone(), selection });
        if long {
            if let Some(a) = win.borrow().app() {
                reset_ime(&a, &field, selection);
            }
        }
        after(&win);
    });
    on!(e, on_text_preedit, win, |text| {
        let empty = text.is_empty();
        let mut w = win.borrow_mut();
        let composing = w.panes.iter().flatten().any(|p| p.ed.text_session.as_ref().is_some_and(|s| s.editor.preedit.is_some()));
        if empty && !composing {
            return;
        }
        apply_text(&mut w, if empty { EditCommand::TextCancelPreedit } else { EditCommand::TextPreedit { text: text.to_string(), cursor: None } });
        w.push_editor();
        w.request_redraw();
    });
    on!(e, on_text_focus, win, |id| {
        apply_text(&mut win.borrow_mut(), EditCommand::TextFocus { id: id.to_string() });
        focus_text(&win.borrow());
        after(&win);
    });
    on!(e, on_text_done, win, |_id| {
        apply_text(&mut win.borrow_mut(), EditCommand::TextEnd);
        after(&win);
    });
    on!(e, on_text_format, win, |op, value, color| {
        let fmt = match op {
            0 => nb_app::text::TextFormat::Bold,
            1 => nb_app::text::TextFormat::Italic,
            2 => nb_app::text::TextFormat::Underline,
            3 => nb_app::text::TextFormat::Strikethrough,
            4 => nb_app::text::TextFormat::BulletList,
            5 => nb_app::text::TextFormat::NumberedList,
            6 => nb_app::text::TextFormat::Checklist,
            7 => nb_app::text::TextFormat::Size(value),
            8 => nb_app::text::TextFormat::Color(hex_of(color)),
            _ => nb_app::text::TextFormat::Slash(value as usize),
        };
        {
            let mut w = win.borrow_mut();
            let i = text_pane(&w);
            if let Some(p) = w.panes[i].as_mut() {
                p.ed.text_format_session(fmt);
            }
        }
        after(&win);
        focus_text(&win.borrow());
    });
    on!(e, on_link_request, win, | | {
        let r = apply_text(&mut win.borrow_mut(), EditCommand::TextLinkRequest);
        if let EditReply::Text(r) = r {
            handle_record(&win, r);
        }
    });
    on!(e, on_link_apply, win, |url, text| {
        let url = url.trim().to_string();
        if !url.is_empty() {
            let text = Some(text.to_string()).filter(|t| !t.is_empty());
            apply_text(&mut win.borrow_mut(), EditCommand::TextSetLink { url, text });
        }
        if let Some(a) = win.borrow().app() {
            a.global::<Ed>().set_link_open(false);
        }
        after(&win);
        focus_text(&win.borrow());
    });
    on!(e, on_link_remove, win, | | {
        apply_text(&mut win.borrow_mut(), EditCommand::TextRemoveLink);
        if let Some(a) = win.borrow().app() {
            a.global::<Ed>().set_link_open(false);
        }
        after(&win);
        focus_text(&win.borrow());
    });
    on!(e, on_find, win, |q, case, word| find(&win, &q, case, word));
    on!(e, on_find_step, win, |dir| find_cmd(&win, EditCommand::FindStep { dir }));
    on!(e, on_find_replace_one, win, |rep| find_cmd(&win, EditCommand::ReplaceCurrent { replacement: rep.to_string() }));
    on!(e, on_find_replace_all, win, |rep| {
        let n = {
            let mut win2 = win.borrow_mut();
            let i = if win2.panes[win2.focused].is_some() { win2.focused } else { 0 };
            let Win { panes, lib, .. } = &mut *win2;
            let Some(p) = panes[i].as_mut() else { return };
            let before = p.ed.find_status().0;
            p.ed.apply_with(EditCommand::ReplaceAll { replacement: rep.to_string() }, mono_ms(), &lib.store);
            before - p.ed.find_status().0
        };
        find_cmd(&win, EditCommand::FindStep { dir: 0 });
        win.borrow_mut().toast(&format!("{n} remplacement(s)"));
    });
    on!(e, on_find_close, win, | | {
        find_cmd(&win, EditCommand::FindClose);
        let w = win.borrow();
        if let Some(a) = w.app() {
            a.global::<Ed>().set_find_open(false);
        }
        if editing(&w) {
            focus_text(&w);
        } else if let Some(a) = w.app() {
            request_keys_focus(&a, "fin de la recherche");
        }
    });
    on!(e, on_table_op, win, |op| {
        apply_text(&mut win.borrow_mut(), EditCommand::TableOp { op: op as u8 });
        after(&win);
        focus_text(&win.borrow());
    });
    on!(e, on_insert_table, win, |rows, cols| {
        {
            let mut w = win.borrow_mut();
            w.ui.close_popovers();
            let i = if w.panes[w.focused].is_some() { w.focused } else { 0 };
            let svc = w.text.clone();
            if let Some(p) = w.panes[i].as_mut() {
                p.ed.toolbox.activate_kind(ToolKind::Text);
                p.ed.tool_changed();
                p.ed.text_service.get_or_insert(svc);
                p.ed.apply(EditCommand::InsertTable { rows: rows.max(1) as u32, cols: cols.max(1) as u32, at: None }, mono_ms());
            }
            w.push_ui();
        }
        after(&win);
        focus_text(&win.borrow());
    });
    on!(e, on_math_edit, win, |latex, commit| {
        let latex = latex.to_string();
        let mut w = win.borrow_mut();
        let Some(a) = w.app() else { return };
        let eg = a.global::<Ed>();
        let id = eg.get_math_id().to_string();
        let i = if w.panes[w.focused].is_some() { w.focused } else { 0 };
        let svc = w.text.clone();
        let err = svc.layout_math(&latex, nb_text_color()).err();
        if let Some(p) = w.panes[i].as_mut() {
            p.ed.text_service.get_or_insert_with(|| svc.clone());
            if id.is_empty() {
                if !latex.trim().is_empty() {
                    if let EditReply::Created { id } = p.ed.apply(EditCommand::InsertMath { latex: latex.clone(), at: None }, mono_ms()) {
                        eg.set_math_id(id.into());
                    }
                }
            } else {
                p.ed.apply(EditCommand::SetMathLatex { id, latex: latex.clone() }, mono_ms());
            }
        }
        eg.set_math_error(err.map(|e| tr1("desktop-text-formule-erreur", e)).unwrap_or_default().into());
        if commit {
            eg.set_math_open(false);
            request_keys_focus(&a, "formule");
        }
        w.after_edit();
    });
    on!(e, on_math_close, win, | | {
        let w = win.borrow();
        if let Some(a) = w.app() {
            a.global::<Ed>().set_math_open(false);
            request_keys_focus(&a, "formule");
        }
    });
}

/// Couleur des formules (texte par défaut de nb-text).
fn nb_text_color() -> nb_model::values::Color {
    nb_model::values::Color::rgb(0x17, 0x1a, 0x20)
}
