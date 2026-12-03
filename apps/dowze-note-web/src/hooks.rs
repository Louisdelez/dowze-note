//! Crochets de test et de mesure (`window.dowzeNote.*`) pour la phase 2 : état de l'éditeur, import
//! de cartes d'étude, archive de la bibliothèque. Utilisés par le banc CDP (Chromium sans tête).

use nb_app::commands::{EditCommand, EditReply};
use wasm_bindgen::prelude::*;

use crate::core::{self, with};

/// État résumé (JSON) : note, pages, sélection, rognage, onglets, vue partagée, modes.
fn state() -> String {
    let account = crate::account::signed_in().map(|a| a.1);
    core::try_with(|c| {
        let s = c.session.as_ref();
        let ed = s.map(|s| &s.ed);
        let st = ed.map(|e| e.note.state());
        let crop = ed.and_then(|e| e.overlay().crop).map(|cr| cr.handles.iter().map(|h| { let (x, y) = e_screen(ed.unwrap(), *h); [x + s.map(|s| s.pane_x).unwrap_or(0.0), y] }).collect::<Vec<_>>());
        serde_json::json!({
            "screen": format!("{:?}", c.screen),
            "note": s.map(|s| s.id.clone()),
            "title": ed.map(|e| e.title()),
            "layout": ed.map(|e| format!("{:?}", e.layout)),
            "pages": ed.map(|e| e.pages.len()),
            "page": ed.map(|e| e.current_page()),
            "bookmarks": ed.map(|e| e.pages.iter().filter(|p| p.bookmarked).count()),
            "page_sizes": ed.map(|e| e.pages.iter().map(|p| [p.rect.width().round(), p.rect.height().round()]).collect::<Vec<_>>()),
            "papers": ed.map(|e| e.pages.iter().map(|p| format!("{:?}", p.paper)).collect::<Vec<_>>()),
            "entities": st.map(|st| st.live_entities().count()),
            "missing_assets": ed.map(|e| crate::engines::missing_assets(c, e.note_id).iter().map(|m| m.mime_type.clone()).collect::<Vec<_>>()),
            "sidebar": c.lib.view().rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
            "workspace": nb_app::types::id_of(c.lib.workspace),
            "store_workspace": nb_app::store::LibraryStore::private_workspace(&c.lib.store).ok().map(nb_app::types::id_of),
            "selection": ed.map(|e| e.selection.len()),
            "selection_bounds": ed.and_then(|e| e.selection_bounds()).map(|b| { let (x0, y0) = e_screen(ed.unwrap(), b.min); let (x1, y1) = e_screen(ed.unwrap(), b.max); [x0, y0, x1, y1] }),
            "single_image": ed.map(|e| e.selected_image().is_some()),
            "cropping": ed.map(|e| e.crop.is_some()),
            "crop_handles": crop,
            "text_editing": ed.map(|e| e.text_session.is_some()),
            "tabs": c.tabs.ids.len(),
            "split": c.other.is_some(),
            "right_focused": c.right_focused,
            "other_note": c.other.as_ref().map(|o| o.id.clone()),
            "focus_mode": c.ui.focus_mode,
            "presenting": c.ui.presenting.map(|p| format!("{p:?}")),
            "find": c.find.as_ref().map(|f| (f.count, f.current)),
            "modal": c.ui.modal.as_ref().map(|m| format!("{m:?}").chars().take(40).collect::<String>()),
            "can_undo": ed.map(|e| e.can_undo()),
            "read_only": s.map(|s| s.read_only),
            "query": c.lib.query.clone(),
            "notes": c.lib.view().notes.len(),
            "note_titles": c.lib.view().notes.iter().map(|n| n.title.clone()).collect::<Vec<_>>(),
            "tool_color": ed.map(|e| e.toolbox.active().style.color.to_hex()),
            "account": account,
            "device": nb_app::store::StoreAccess::call_store(&c.lib.store, |s: &mut dyn nb_store::store::Store| s.library_state().ok().and_then(|l| l.device_id)).map(nb_app::types::id_of),
        })
        .to_string()
    })
    .unwrap_or_else(|| "{}".into())
}

fn e_screen(ed: &nb_app::EditorController, p: nb_ink::Vec2) -> (f32, f32) {
    ed.viewport.doc_to_screen(p)
}

pub fn install() {
    let f = Closure::<dyn Fn() -> String>::new(state);
    crate::util::expose("state", f.as_ref());
    f.forget();
    // Import de cartes d'étude (le sélecteur de fichiers n'est pas pilotable sans tête).
    let imp = Closure::<dyn Fn(String, js_sys::Uint8Array) -> String>::new(|name: String, bytes: js_sys::Uint8Array| {
        let r = crate::ui::editor::cmd(EditCommand::StudyImport { deck_name: String::new(), file_name: name, bytes: bytes.to_vec(), limit: Some(nb_app::formats::FREE_IMPORT_CARD_LIMIT as u32) });
        match r {
            EditReply::Created { id } => {
                with(|c| {
                    c.study_deck = id.clone();
                    c.study_open = true;
                });
                core::refresh();
                id
            }
            other => format!("{other:?}"),
        }
    });
    crate::util::expose("studyImport", imp.as_ref());
    imp.forget();
    // Archive de la bibliothèque : octets (zip), puis restauration.
    let ex = Closure::<dyn Fn() -> JsValue>::new(|| match with(|c| nb_app::formats::export_library(&c.lib.store, nb_app::now_ms())) {
        Ok(f) => js_sys::Uint8Array::from(f.bytes.as_slice()).into(),
        Err(e) => JsValue::from_str(&e),
    });
    crate::util::expose("libraryExport", ex.as_ref());
    ex.forget();
    let re = Closure::<dyn Fn(js_sys::Uint8Array) -> String>::new(|b: js_sys::Uint8Array| {
        let r = with(|c| nb_app::formats::restore_library(&c.lib.store, b.to_vec(), true));
        with(|c| {
            c.lib.search.library_changed();
            let _ = c.lib.reload();
        });
        core::refresh();
        match r {
            Ok(s) => format!("restaurées {} · ignorées {} · assets {}", s.restored, s.skipped, s.assets),
            Err(e) => format!("erreur : {e}"),
        }
    });
    crate::util::expose("libraryRestore", re.as_ref());
    re.forget();
    // Ouvrir une note par identifiant (note restaurée d'un autre espace de travail).
    let op = Closure::<dyn Fn(String)>::new(|id: String| core::open_note(&id));
    crate::util::expose("openNote", op.as_ref());
    op.forget();
    // Réglage brut (diagnostic : compte, synchronisation).
    let st = Closure::<dyn Fn(String) -> Option<String>>::new(|k: String| core::try_with(|c| nb_app::store::LibraryStore::setting(&c.lib.store, &k).ok().flatten().map(|b| String::from_utf8_lossy(&b).into_owned())).flatten());
    crate::util::expose("setting", st.as_ref());
    st.forget();
    // Pipette sans l'API EyeDropper (repli : pixel du canevas au prochain appui).
    let pk = Closure::<dyn Fn()>::new(crate::canvas::arm_pick);
    crate::util::expose("armPick", pk.as_ref());
    pk.forget();
    // Configuration de la synchronisation (banc de convergence).
    let sy = Closure::<dyn Fn(String, String)>::new(|url: String, token: String| crate::engines::configure_sync(&url, &token));
    crate::util::expose("configureSync", sy.as_ref());
    sy.forget();
    let rec = Closure::<dyn Fn() -> String>::new(|| {
        crate::engines::sync_record()
            .map(|r| serde_json::json!({ "enabled": r.enabled, "status": r.label, "pending": r.pending_ops, "error": r.last_error, "peers": r.peers.len(), "read_only": r.read_only }).to_string())
            .unwrap_or_else(|| "null".into())
    });
    crate::util::expose("syncState", rec.as_ref());
    rec.forget();
    // Banc d'accessibilité (bench/a11y.mjs) : ouvre une fenêtre ou un panneau par son nom.
    let a11y = Closure::<dyn Fn(String) -> bool>::new(|name: String| a11y_open(&name));
    crate::util::expose("a11yOpen", a11y.as_ref());
    a11y.forget();
}

/// Fenêtres et panneaux ouverts directement (sans dépendre de la position des boutons).
fn a11y_open(name: &str) -> bool {
    use nb_app::ui_state::{Modal, SettingsSection as S};
    let first_note = || with(|c| c.lib.view().notes.first().map(|n| n.id.clone()));
    let modal = match name {
        "settings-account" => Some(Modal::Settings(S::Account)),
        "settings-appearance" => Some(Modal::Settings(S::Appearance)),
        "settings-editor" => Some(Modal::Settings(S::NoteEditor)),
        "settings-handwriting" => Some(Modal::Settings(S::Handwriting)),
        "settings-library" => Some(Modal::Settings(S::Library)),
        "settings-trash" => Some(Modal::Settings(S::RecentlyDeleted)),
        "settings-about" => Some(Modal::About),
        "settings-sync" => Some(Modal::Settings(S::Sync)),
        "rename" => first_note().map(|id| Modal::RenameNote { id }),
        "move" => first_note().map(|id| Modal::MoveNotes { ids: vec![id] }),
        "delete" => first_note().map(|id| Modal::DeleteNotes { ids: vec![id] }),
        "empty-trash" => Some(Modal::EmptyTrash),
        "customise" => Some(Modal::CustomiseToolbox),
        "paper" => Some(Modal::PaperPicker),
        "error" => Some(Modal::Error { title: "Test".into(), message: "Test".into() }),
        _ => None,
    };
    if let Some(m) = modal {
        with(|c| c.ui.open_modal(m));
        core::refresh();
        crate::util::focus_first_in("modal".into());
        return true;
    }
    match name {
        "switcher" => crate::ui::extras::open_switcher(false),
        "templates" => crate::ui::extras::open_templates(false),
        "find" => crate::ui::find::open(),
        "study" => crate::ui::study::open(),
        "learn" => crate::learn::open(),
        "calendar" => crate::calendar::open(),
        "graph" => crate::recognize::open_graph_editor(),
        "help" => crate::a11y::open_help(),
        "open-first" => {
            if let Some(id) = first_note() {
                core::open_note(&id);
            }
        }
        "pages" => {
            with(|c| c.ui.toggle_page_manager());
            core::refresh();
        }
        "theme-dark" | "theme-light" => {
            with(|c| {
                c.lib.prefs.theme = if name == "theme-dark" { nb_app::types::Theme::Dark } else { nb_app::types::Theme::Light };
                c.lib.save_prefs();
            });
            core::refresh();
        }
        "close" => {
            if crate::a11y::help_open() {
                crate::a11y::close_help();
            }
            with(|c| {
                c.ui.close_modal();
                c.ui.close_popovers();
            });
            core::refresh();
        }
        _ => return false,
    }
    true
}
