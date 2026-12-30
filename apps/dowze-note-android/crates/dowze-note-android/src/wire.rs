//! Callbacks of the Slint globals (`Lib`, `Ui`, `Ed`, `Au`, `Droid`) → `App`.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use nb_app::audio::AudioCommand;
use nb_app::commands::EditCommand;
use nb_app::library::Collection;
use nb_app::prefs::{NotesView, SortBy};
use nb_app::types::Color;
use nb_store::OrganizerKind;
use slint::ComponentHandle;

use crate::app::{hex_of, mono_ms, App};
use crate::{Au, Droid, Ed, Lib, MobileWindow, Ui};

macro_rules! on {
    ($global:expr, $method:ident, $w:ident, |$($arg:ident),*| $body:expr) => {{
        let weak: Weak<RefCell<App>> = Rc::downgrade($w);
        $global.$method(move |$($arg),*| {
            let Some($w) = weak.upgrade() else { return Default::default() };
            #[allow(clippy::unused_unit, clippy::let_unit_value)]
            let r = $body;
            r
        });
    }};
}

fn note_title(w: &App, id: &str) -> String {
    nb_app::types::uuid_of(id).and_then(|u| nb_app::store::LibraryStore::note(&w.lib.store, u).ok().flatten()).map(|n| n.title).filter(|t| !t.is_empty()).unwrap_or_else(|| "Note sans titre".into())
}

pub fn wire(app: &MobileWindow, win: &Rc<RefCell<App>>) {
    let l = app.global::<Lib>();
    let u = app.global::<Ui>();
    let e = app.global::<Ed>();
    let au = app.global::<Au>();
    let d = app.global::<Droid>();

    // ---- library
    l.set_touch_menus(true);
    on!(l, on_select_row, win, |id| {
        let mut w = win.borrow_mut();
        match Collection::from_id(&id) {
            Collection::Folder(id) => {
                w.lib.open_folder(&id);
                if let Some(a) = w.window() {
                    a.global::<Lib>().set_query("".into());
                }
            }
            c => w.lib.select_collection(c),
        }
        if w.window().is_some_and(|a| a.global::<Ui>().get_screen() == 1) {
            w.back_to_library();
        }
        w.push_library();
    });
    on!(l, on_toggle_row, win, |id| {
        let mut w = win.borrow_mut();
        w.lib.toggle_expanded(&id);
        w.push_library();
    });
    on!(l, on_new_folder, win, |parent, kind| {
        let mut w = win.borrow_mut();
        let k = match kind {
            3 => OrganizerKind::Subject,
            4 => OrganizerKind::Divider,
            _ => OrganizerKind::Folder,
        };
        let p = (!parent.is_empty()).then(|| parent.to_string());
        match w.lib.create_folder(p.as_deref(), k) {
            Ok(None) => w.toast("Six niveaux de dossiers au plus."),
            Err(e) => w.error("Création impossible", &e.to_string()),
            _ => {}
        }
        w.push_library();
    });
    on!(l, on_rename_folder, win, |id, title| {
        let mut w = win.borrow_mut();
        let _ = w.lib.rename_folder(&id, &title);
        w.push_library();
    });
    on!(l, on_begin_rename, win, |id| {
        let mut w = win.borrow_mut();
        w.lib.begin_rename_folder(&id);
        w.push_library();
    });
    on!(l, on_cancel_rename, win, | | {
        let mut w = win.borrow_mut();
        w.lib.cancel_rename_folder();
        w.push_library();
    });
    on!(l, on_delete_folder, win, |id| {
        let mut w = win.borrow_mut();
        let _ = w.lib.delete_folder(&id);
        w.push_library();
    });
    on!(l, on_open_note, win, |id| win.borrow_mut().open_note(&id));
    on!(l, on_open_note_window, win, |id| win.borrow_mut().open_note(&id));
    on!(l, on_card_clicked, win, |id, add| {
        let mut w = win.borrow_mut();
        if w.lib.view().select_mode || add {
            w.lib.toggle_selected(&id);
            w.push_library();
        } else {
            w.open_note(&id);
        }
    });
    on!(l, on_new_note, win, | | {
        win.borrow_mut().new_note(false);
    });
    on!(l, on_new_whiteboard, win, | | {
        win.borrow_mut().new_note(true);
    });
    on!(l, on_record_note, win, | | {
        let created = win.borrow_mut().new_note(false);
        if created.is_some() {
            crate::audio::toggle_record_later();
        }
    });
    on!(l, on_import, win, | | {
        let _ = win;
        crate::files::import();
    });
    on!(l, on_search, win, |q| {
        let mut w = win.borrow_mut();
        w.lib.set_query((!q.trim().is_empty()).then(|| q.to_string()));
        w.push_library();
    });
    on!(l, on_search_commit, win, | | {
        let mut w = win.borrow_mut();
        w.lib.commit_search();
        w.push_library();
    });
    on!(l, on_search_close, win, | | {
        let mut w = win.borrow_mut();
        w.lib.set_query(None);
        if let Some(a) = w.window() {
            a.global::<Lib>().set_query("".into());
        }
        w.push_library();
    });
    on!(l, on_pick_recent, win, |q| {
        let mut w = win.borrow_mut();
        w.lib.set_query(Some(q.to_string()));
        if let Some(a) = w.window() {
            a.global::<Lib>().set_query(q.clone());
        }
        w.push_library();
    });
    on!(l, on_remove_recent, win, |q| {
        let mut w = win.borrow_mut();
        w.lib.remove_recent_search(&q);
        w.push_library();
    });
    on!(l, on_set_sort, win, |k, asc| {
        let mut w = win.borrow_mut();
        let by = match k {
            0 => SortBy::Name,
            1 => SortBy::Modified,
            _ => SortBy::Created,
        };
        w.lib.set_sort(by, asc);
        w.push_library();
    });
    on!(l, on_set_grid, win, |g| {
        let mut w = win.borrow_mut();
        w.lib.set_view(if g { NotesView::Grid } else { NotesView::List });
        w.push_library();
    });
    on!(l, on_set_select_mode, win, |on| {
        let mut w = win.borrow_mut();
        w.lib.set_select_mode(on);
        w.push_library();
    });
    on!(l, on_select_all, win, | | {
        let mut w = win.borrow_mut();
        w.lib.select_all();
        w.push_library();
    });
    on!(l, on_deselect_all, win, | | {
        let mut w = win.borrow_mut();
        w.lib.deselect_all();
        w.push_library();
    });
    on!(l, on_duplicate, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        let _ = w.lib.duplicate(&t);
        w.push_library();
    });
    on!(l, on_favorite, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        let _ = w.lib.toggle_favorite(&t);
        w.push_library();
    });
    on!(l, on_delete, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        if w.lib.collection == Collection::Trash {
            let _ = w.lib.purge(&t);
        } else {
            let _ = w.lib.trash(&t);
        }
        w.push_library();
    });
    on!(l, on_export, win, |id| {
        let w = win.borrow();
        let title = note_title(&w, &id);
        if let Some(a) = w.window() {
            let d = a.global::<Droid>();
            d.set_sheet_id(id.clone());
            d.set_sheet_title(title.into());
            d.set_sheet("note".into());
        }
        w.sync_back();
    });
    on!(l, on_rename_note, win, |id| {
        let w = win.borrow();
        let title = note_title(&w, &id);
        if let Some(a) = w.window() {
            let d = a.global::<Droid>();
            d.set_sheet_id(id.clone());
            d.set_rename_text(title.into());
            d.set_sheet("rename".into());
        }
        w.sync_back();
    });
    on!(l, on_restore, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        let _ = w.lib.restore(&t);
        w.push_library();
    });
    on!(l, on_purge, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        let _ = w.lib.purge(&t);
        w.push_library();
    });
    on!(l, on_empty_trash, win, | | {
        let mut w = win.borrow_mut();
        let _ = w.lib.empty_trash();
        w.push_library();
    });
    on!(l, on_drop_note, win, |note, folder| {
        let mut w = win.borrow_mut();
        let _ = w.lib.drop_note(&note, (!folder.is_empty()).then_some(folder.as_str()));
        w.push_library();
    });

    // ---- application
    on!(u, on_open_settings, win, | | {
        let mut w = win.borrow_mut();
        w.push_droid();
        if let Some(a) = w.window() {
            a.global::<Droid>().set_sheet("settings".into());
        }
        w.sync_back();
    });
    on!(u, on_set_theme, win, |dark| {
        let mut w = win.borrow_mut();
        w.lib.prefs.theme = if dark { nb_app::types::Theme::Dark } else { nb_app::types::Theme::Light };
        w.lib.save_prefs();
        w.push_library();
        w.request_redraw();
    });
    on!(u, on_settings_changed, win, | | {
        let mut w = win.borrow_mut();
        let Some(a) = w.window() else { return };
        let ui = a.global::<Ui>();
        w.lib.prefs.shape_detection = ui.get_s_shape_detection();
        w.lib.prefs.prediction = ui.get_s_prediction();
        w.lib.save_prefs();
        let (sd, pr) = (w.lib.prefs.shape_detection, w.lib.prefs.prediction);
        if let Some(p) = w.pane.as_mut() {
            p.ed.shape_detection = sd;
            p.ed.prediction = pr;
        }
    });
    on!(u, on_close_modal, win, | | {
        let mut w = win.borrow_mut();
        w.ui.modal = None;
        w.push_ui();
    });
    on!(u, on_escape, win, | | {
        let mut w = win.borrow_mut();
        w.ui.close_popovers();
        w.push_ui();
    });
    on!(u, on_action, win, |what| {
        let mut w = win.borrow_mut();
        match what.as_str() {
            "settings" => {
                w.push_droid();
                if let Some(a) = w.window() {
                    a.global::<Droid>().set_sheet("settings".into());
                }
            }
            "import" => {
                drop(w);
                crate::files::import();
            }
            other => log::info!("action non prise en charge sur Android : {other}"),
        }
    });

    // ---- editor
    on!(e, on_back, win, | | win.borrow_mut().back_to_library());
    on!(e, on_set_title, win, |t| {
        let mut w = win.borrow_mut();
        let App { pane, lib, .. } = &mut *w;
        if let Some(p) = pane.as_mut() {
            p.ed.apply(EditCommand::SetTitle { title: t.to_string() }, mono_ms());
            let (id, title, pages) = (nb_app::types::id_of(p.ed.note_id), p.ed.title(), p.ed.pages.len() as u32);
            lib.note_edited(&id, &title, pages);
        }
        w.after_edit();
    });
    on!(e, on_undo, win, | | {
        win.borrow_mut().edit(EditCommand::Undo);
    });
    on!(e, on_redo, win, | | {
        win.borrow_mut().edit(EditCommand::Redo);
    });
    on!(e, on_tool_tapped, win, |id, x, y| win.borrow_mut().tool_tapped(id as u32, x, y));
    on!(e, on_set_dock, win, |d| win.borrow_mut().style(EditCommand::SetDock { dock: d.clamp(0, 3) as u8, x: 0.0, y: 0.0 }, None));
    on!(e, on_set_color, win, |c| {
        let col = hex_of(c);
        win.borrow_mut().style(EditCommand::SetColor { rgba: col.0 }, Some(col));
    });
    on!(e, on_set_hex, win, |h| {
        let mut w = win.borrow_mut();
        match Color::parse_hex(&h) {
            Some(col) => w.style(EditCommand::SetColor { rgba: col.0 }, Some(col)),
            None => w.toast("Code hexadécimal invalide (6 caractères)."),
        }
    });
    on!(e, on_set_width, win, |i| win.borrow_mut().style(EditCommand::SetWidthStep { step: i.clamp(0, 13) as u32 }, None));
    on!(e, on_set_stroke, win, |i| win.borrow_mut().style(EditCommand::SetStroke { kind: i.clamp(0, 3) as u8 }, None));
    on!(e, on_set_stabilization, win, |i| win.borrow_mut().style(EditCommand::SetStabilization { level: i.clamp(0, 3) as u8 }, None));
    on!(e, on_add_preset, win, | | win.borrow_mut().style(EditCommand::AddPreset, None));
    on!(e, on_apply_preset, win, |i| win.borrow_mut().style(EditCommand::ApplyPreset { index: i.max(0) as u32 }, None));
    on!(e, on_remove_preset, win, |i| win.borrow_mut().style(EditCommand::RemovePreset { index: i.max(0) as u32 }, None));
    on!(e, on_set_eraser, win, |mode, size| win.borrow_mut().style(EditCommand::SetEraser { mode: mode.clamp(0, 1) as u8, size: size.clamp(0, 11) as u8 }, None));
    on!(e, on_set_select_mode, win, |m| win.borrow_mut().style(EditCommand::SetSelectMode { mode: m.clamp(0, 1) as u8 }, None));
    on!(e, on_set_shape, win, |i, sides, fill| win.borrow_mut().style(EditCommand::SetShape { kind: i.clamp(0, 7) as u8, sides: sides.clamp(5, 8) as u8, fill }, None));
    on!(e, on_close_popover, win, | | {
        let mut w = win.borrow_mut();
        w.ui.close_popovers();
        w.push_ui();
    });
    on!(e, on_open_popover, win, |which, x, y| {
        let mut w = win.borrow_mut();
        let p = match which.as_str() {
            "zoom" => Some(nb_app::ui_state::Popover::Zoom),
            "options" => Some(nb_app::ui_state::Popover::NoteOptions),
            "more-tools" => Some(nb_app::ui_state::Popover::MoreTools),
            _ => None,
        };
        if let Some(p) = p {
            w.ui.toggle_popover(p);
        }
        if let Some(a) = w.window() {
            a.global::<Ed>().set_pop_x(x);
            a.global::<Ed>().set_pop_y(y);
        }
        w.push_ui();
    });
    on!(e, on_zoom_step, win, |d| {
        win.borrow_mut().edit(EditCommand::ZoomStep { dir: d.signum() });
    });
    on!(e, on_zoom_set, win, |p| {
        let mut w = win.borrow_mut();
        w.edit(EditCommand::ZoomSet { percent: p });
        w.ui.close_popovers();
        w.push_ui();
    });
    on!(e, on_zoom_reset, win, | | {
        let mut w = win.borrow_mut();
        w.edit(EditCommand::ZoomReset);
        w.ui.close_popovers();
        w.push_ui();
    });
    on!(e, on_go_page, win, |i| {
        win.borrow_mut().edit(EditCommand::GoToPage { index: i.max(0) as u32 });
    });
    on!(e, on_page_step, win, |d| {
        win.borrow_mut().edit(EditCommand::PageStep { dir: d });
    });
    on!(e, on_add_page, win, |after| {
        win.borrow_mut().edit(EditCommand::AddPage { after: Some(after.max(0) as u32) });
    });
    on!(e, on_delete_page, win, |i| {
        win.borrow_mut().edit(EditCommand::DeletePage { index: i.max(0) as u32 });
    });
    on!(e, on_duplicate_page, win, |i| {
        win.borrow_mut().edit(EditCommand::DuplicatePage { index: i.max(0) as u32 });
    });
    on!(e, on_move_page, win, |a, b| {
        win.borrow_mut().edit(EditCommand::MovePage { from: a.max(0) as u32, to: b.max(0) as u32 });
    });
    on!(e, on_bookmark_page, win, |i| {
        win.borrow_mut().edit(EditCommand::ToggleBookmark { index: i.max(0) as u32 });
    });
    on!(e, on_toggle_page_manager, win, | | {
        let mut w = win.borrow_mut();
        w.ui.page_manager_open = !w.ui.page_manager_open;
        w.push_editor();
    });
    on!(e, on_set_layout, win, |l| {
        let mut w = win.borrow_mut();
        if let Some(p) = w.pane.as_mut() {
            p.ed.set_layout(match l {
                1 => nb_app::types::Layout::Pageless,
                2 => nb_app::types::Layout::Whiteboard,
                _ => nb_app::types::Layout::Paged,
            });
        }
        w.after_edit();
    });
    on!(e, on_sel_cut, win, | | {
        win.borrow_mut().edit(EditCommand::Cut);
    });
    on!(e, on_sel_copy, win, | | {
        win.borrow_mut().edit(EditCommand::Copy);
    });
    on!(e, on_sel_delete, win, | | {
        win.borrow_mut().edit(EditCommand::Delete);
    });
    on!(e, on_sel_duplicate, win, | | {
        win.borrow_mut().edit(EditCommand::Duplicate);
    });
    on!(e, on_sel_color, win, |c| {
        let col = hex_of(c);
        win.borrow_mut().edit(EditCommand::Recolor { rgba: col.0 });
    });
    on!(e, on_sel_action, win, |a| {
        #[cfg(feature = "recognize")]
        {
            let target = match a.as_str() {
                "convert-text" => Some(nb_app::commands::ConvertTarget::Text),
                "convert-latex" => Some(nb_app::commands::ConvertTarget::Latex),
                "convert-graph" => Some(nb_app::commands::ConvertTarget::Graph),
                _ => None,
            };
            if let Some(t) = target.filter(|t| *t != nb_app::commands::ConvertTarget::Graph) {
                let _ = win;
                crate::recognize::convert(t);
                return;
            }
            if crate::graph::action(&a) {
                return;
            }
        }
        let cmd = match a.as_str() {
            "group" => EditCommand::Group,
            "ungroup" => EditCommand::Ungroup,
            "front" => EditCommand::ZOrder { op: 0 },
            "forward" => EditCommand::ZOrder { op: 1 },
            "backward" => EditCommand::ZOrder { op: 2 },
            "back" => EditCommand::ZOrder { op: 3 },
            "lock" => EditCommand::Lock,
            "unlock-page" => EditCommand::UnlockPage,
            "crop" => EditCommand::BeginCrop,
            "crop-done" => EditCommand::CommitCrop,
            "crop-cancel" => EditCommand::CancelCrop,
            "crop-reset" => EditCommand::ResetCrop,
            "rotate-cw" => EditCommand::RotateImage { clockwise: true },
            "rotate-ccw" => EditCommand::RotateImage { clockwise: false },
            "flip-h" => EditCommand::FlipImage { horizontal: true },
            "flip-v" => EditCommand::FlipImage { horizontal: false },
            _ => return,
        };
        let mut w = win.borrow_mut();
        match w.edit(cmd) {
            nb_app::commands::EditReply::Index { value } if a.as_str() == "unlock-page" => {
                let msg = if value == 0 { "Rien de verrouillé sur cette page".to_string() } else { format!("{value} élément(s) déverrouillé(s)") };
                w.toast(&msg);
            }
            _ => {}
        }
    });
    on!(e, on_paste, win, | | {
        win.borrow_mut().edit(EditCommand::Paste { at: None });
    });
    on!(e, on_select_all, win, | | {
        win.borrow_mut().edit(EditCommand::SelectAll);
    });
    on!(e, on_text_input, win, |t| {
        let mut w = win.borrow_mut();
        w.edit(EditCommand::TextInsert { text: t.to_string() });
        w.ui.on_text_typing();
    });
    on!(e, on_text_preedit, win, |t| {
        let mut w = win.borrow_mut();
        let composing = w.pane.as_ref().is_some_and(|p| p.ed.text_session.as_ref().is_some_and(|s| s.editor.preedit.is_some()));
        if t.is_empty() && !composing {
            return;
        }
        w.edit(if t.is_empty() { EditCommand::TextCancelPreedit } else { EditCommand::TextPreedit { text: t.to_string(), cursor: None } });
    });
    on!(e, on_text_key, win, |key, shift, alt, ctrl, meta| {
        let mut w = win.borrow_mut();
        let key = key.to_string();
        let k = if key.chars().count() == 1 { key.to_lowercase() } else { key };
        matches!(w.edit(EditCommand::TextKey { key: k, shift, alt, ctrl, meta }), nb_app::commands::EditReply::Text(_))
    });
    on!(e, on_text_focus, win, |id| {
        let mut w = win.borrow_mut();
        w.edit(EditCommand::TextFocus { id: id.to_string() });
        w.focus_text();
    });
    on!(e, on_text_done, win, |_id| {
        win.borrow_mut().edit(EditCommand::TextEnd);
    });
    // In-note find (text, PDF text layer).
    on!(e, on_find, win, |q, case, word| {
        let r = win.borrow_mut().edit(EditCommand::Find { query: q.to_string(), case_sensitive: case, whole_word: word });
        find_status(&win, &r);
    });
    on!(e, on_find_step, win, |dir| {
        let r = win.borrow_mut().edit(EditCommand::FindStep { dir: dir.signum() });
        find_status(&win, &r);
    });
    on!(e, on_find_replace_one, win, |rep| {
        let r = win.borrow_mut().edit(EditCommand::ReplaceCurrent { replacement: rep.to_string() });
        find_status(&win, &r);
    });
    on!(e, on_find_replace_all, win, |rep| {
        let r = win.borrow_mut().edit(EditCommand::ReplaceAll { replacement: rep.to_string() });
        find_status(&win, &r);
    });
    on!(e, on_find_close, win, | | {
        let mut w = win.borrow_mut();
        w.edit(EditCommand::FindClose);
        if let Some(a) = w.window() {
            a.global::<Ed>().set_find_open(false);
        }
    });
    on!(e, on_export_note, win, | | {
        let _ = win;
        crate::files::share(None, "pdf");
    });
    on!(e, on_scroll, win, |_pane, dx, dy, zoom, mx, my| {
        let mut w = win.borrow_mut();
        let Some(p) = w.pane.as_mut() else { return };
        if zoom {
            p.ed.zoom_by((dy * 0.01).exp(), (mx, my));
        } else {
            p.ed.scroll_by(-dx, -dy, mono_ms());
        }
        w.push_editor();
        w.request_redraw();
    });
    on!(e, on_canvas_pointer, win, |_pane, phase, x, y, _shift, _cmd| win.borrow_mut().pointer(phase, x, y));
    on!(e, on_action, win, |what| {
        let mut w = win.borrow_mut();
        match what.as_str() {
            "share" | "export" => {
                drop(w);
                crate::files::share(None, "pdf");
            }
            "insert-pdf" | "insert-image" => {
                drop(w);
                crate::files::import();
            }
            "ruler" => {
                w.edit(EditCommand::ToggleRuler);
            }
            #[cfg(feature = "recognize")]
            "graph-new" | "insert-graph" => {
                drop(w);
                crate::graph::action("graph-new");
            }
            other => log::info!("action d'éditeur non prise en charge sur Android : {other}"),
        }
    });

    // ---- audio
    au.on_record(|| crate::audio::record());
    au.on_stop(|| {
        crate::audio::run(AudioCommand::Stop);
    });
    au.on_pause_resume(|| {
        let paused = app_rec_state() == 2;
        crate::audio::run(if paused { AudioCommand::Resume } else { AudioCommand::Pause });
    });
    au.on_skip_countdown(|| {
        crate::audio::run(AudioCommand::SkipCountdown);
    });
    au.on_toggle_play(|| {
        crate::audio::run(AudioCommand::TogglePlayback);
    });
    au.on_skip(|ms| {
        crate::audio::run(AudioCommand::Skip { delta_ms: ms as i64 });
    });
    au.on_set_speed(|s| {
        crate::audio::run(AudioCommand::SetSpeed { speed: s });
    });
    au.on_play_rec(|id| {
        crate::audio::run(AudioCommand::PlayRecording { id: id.to_string() });
    });
    au.on_return_to_recording({
        let weak = Rc::downgrade(win);
        move || {
            let Some(w) = weak.upgrade() else { return };
            let id = w.borrow().window().map(|a| a.global::<Au>().get_elsewhere_id().to_string()).unwrap_or_default();
            if !id.is_empty() {
                w.borrow_mut().open_note(&id);
            }
        }
    });

    // ---- Android
    on!(d, on_import, win, | | {
        let _ = win;
        crate::files::import();
    });
    on!(d, on_export_note, win, |id, fmt| {
        close_sheet(&win);
        crate::files::export((!id.is_empty()).then(|| id.to_string()), &fmt);
    });
    on!(d, on_share_note, win, |id, fmt| {
        close_sheet(&win);
        crate::files::share((!id.is_empty()).then(|| id.to_string()), &fmt);
    });
    on!(d, on_open_sheet, win, |sheet, id| {
        let mut w = win.borrow_mut();
        w.push_droid();
        let title = if id.is_empty() { String::new() } else { note_title(&w, &id) };
        if let Some(a) = w.window() {
            let d = a.global::<Droid>();
            d.set_sheet_id(id.clone());
            if !id.is_empty() {
                d.set_sheet_title(title.clone().into());
                d.set_rename_text(title.into());
            }
            d.set_sheet(sheet.clone());
        }
        w.sync_back();
    });
    on!(d, on_close_sheet, win, | | close_sheet(&win));
    on!(d, on_rename, win, |id, title| {
        let mut w = win.borrow_mut();
        let _ = w.lib.rename_note(&id, &title);
        w.push_library();
        drop(w);
        close_sheet(&win);
    });
    on!(d, on_delete, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets(Some(id.as_str()));
        let _ = w.lib.trash(&t);
        w.push_library();
        drop(w);
        close_sheet(&win);
    });
    on!(d, on_favorite, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets(Some(id.as_str()));
        let _ = w.lib.toggle_favorite(&t);
        w.push_library();
        drop(w);
        close_sheet(&win);
    });
    on!(d, on_duplicate, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets(Some(id.as_str()));
        let _ = w.lib.duplicate(&t);
        w.push_library();
        drop(w);
        close_sheet(&win);
    });
    on!(d, on_set_language, win, |code| {
        let got = nb_app::i18n::set_locale(&code);
        log::info!("langue : {code} → {got}");
        if let Some(a) = win.borrow().window() {
            let tr = a.global::<crate::Tr>();
            tr.set_rev(tr.get_rev() + 1);
        }
        let mut w = win.borrow_mut();
        // Choice kept in <files>/language (the system language is used when absent).
        let _ = std::fs::write(w.data_dir.join("language"), got);
        let _ = w.lib.reload();
        w.push_all();
        w.toast(&nb_app::i18n::t("library-all-notes"));
    });
    on!(d, on_set_finger_draws, win, |v| {
        crate::input::set_finger_draws(Some(v));
        win.borrow_mut().push_droid();
    });
    on!(d, on_set_dark, win, |dark| {
        let mut w = win.borrow_mut();
        w.lib.prefs.theme = if dark { nb_app::types::Theme::Dark } else { nb_app::types::Theme::Light };
        w.lib.save_prefs();
        w.push_library();
        w.request_redraw();
    });
    // Soft keyboard (hidden field of mobile.slint).
    on!(d, on_ime_edited, win, |t| win.borrow_mut().ime_edited(&t));
    on!(d, on_ime_preedit, win, |t| {
        let mut w = win.borrow_mut();
        let composing = w.pane.as_ref().is_some_and(|p| p.ed.text_session.as_ref().is_some_and(|s| s.editor.preedit.is_some()));
        if t.is_empty() && !composing {
            return;
        }
        w.edit(if t.is_empty() { EditCommand::TextCancelPreedit } else { EditCommand::TextPreedit { text: t.to_string(), cursor: None } });
    });
    on!(d, on_ime_key, win, |key, shift, alt, ctrl, meta| {
        let mut w = win.borrow_mut();
        let key = key.to_string();
        let k = if key.chars().count() == 1 { key.to_lowercase() } else { key };
        let r = w.edit(EditCommand::TextKey { key: k.clone(), shift, alt, ctrl, meta });
        // Moving the caret makes the field's content stale for the keyboard: start afresh.
        if matches!(k.as_str(), "left" | "right" | "up" | "down" | "escape") {
            w.ime_prev.clear();
            if let Some(a) = w.window() {
                a.global::<Droid>().set_ime_text("".into());
            }
            #[cfg(target_os = "android")]
            crate::droid::restart_ime();
        }
        matches!(r, nb_app::commands::EditReply::Text(_))
    });
    on!(d, on_record_toggle, win, | | {
        let _ = win;
        crate::audio::toggle_record_later();
    });
}

fn find_status(win: &Rc<RefCell<App>>, r: &nb_app::commands::EditReply) {
    let nb_app::commands::EditReply::Text(r) = r else { return };
    let Some(a) = win.borrow().window() else { return };
    let s = match (r.find_count, r.find_current) {
        (0, _) => "Aucun résultat".to_string(),
        (n, Some(c)) => format!("{} sur {n}", c + 1),
        (n, None) => format!("{n} résultat(s)"),
    };
    let e = a.global::<Ed>();
    e.set_find_status(if e.get_find_query().is_empty() { "".into() } else { s.into() });
}

fn close_sheet(win: &Rc<RefCell<App>>) {
    let w = win.borrow();
    if let Some(a) = w.window() {
        a.global::<Droid>().set_sheet("".into());
    }
    w.sync_back();
}

fn app_rec_state() -> i32 {
    crate::app::app().and_then(|a| a.borrow().window()).map(|a| a.global::<Au>().get_rec_state()).unwrap_or(0)
}
