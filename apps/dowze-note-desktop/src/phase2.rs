//! Phase 2 de la coquille : onglets et sélecteur de notes, présentation sur un écran externe,
//! mode concentration, pipette et roue chromatique, modèles de page, autocollants, image →
//! encre, impression, export en images, fichiers déposés, pincement du trackpad.
//!
//! Module enfant de `window.rs` : il partage `Win` et ses aides (`edit`, `style`…). La logique
//! commune aux coquilles vit dans `nb-app` (`tabs`, `colors`, `templates`, `stickers`,
//! `vectorize`, `image_export`, `ui_state`).

use super::*;
use nb_app::ui_state::PresentMode;

thread_local! {
    /// Fenêtre utilisée en dernier (pincement du trackpad, qui n'indique pas sa fenêtre).
    static ACTIVE: RefCell<Weak<RefCell<Win>>> = const { RefCell::new(Weak::new()) };
    /// Aperçus des modèles : (identifiant, paysage) → image.
    static TEMPLATE_THUMBS: RefCell<HashMap<(String, bool), Image>> = RefCell::new(HashMap::new());
    static PINCH_INSTALLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Couleur d'accent de Dowze Note (sarcelle), utilisée par les modèles de page.
const ACCENT: Color = Color(0x1d8582ff);
/// Côté de l'image de la roue chromatique (px ; affichée à 168 px logiques).
const WHEEL_PX: u32 = 336;

pub(super) fn set_active(w: &Rc<RefCell<Win>>) {
    ACTIVE.with(|a| *a.borrow_mut() = Rc::downgrade(w));
}

/// Fenêtre active (dernière touchée), si elle existe encore.
pub(super) fn active_window() -> Option<Rc<RefCell<Win>>> {
    ACTIVE.with(|a| a.borrow().upgrade())
}

// ------------------------------------------------------------------ branchements

pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let u = app.global::<Ui>();
    let e = app.global::<Ed>();
    on!(u, on_action, win, |name| ui_action(&win, &name));
    on!(u, on_switcher_filter, win, |q| {
        let w = win.borrow();
        if let Some(a) = w.app() {
            a.global::<Ui>().set_switcher_query(q.clone());
        }
        push_switcher(&w, &q);
    });
    on!(u, on_switcher_pick, win, |id, right| switcher_pick(&win, &id, right));
    on!(u, on_template_pick, win, |id| template_pick(&win, &id));
    on!(e, on_action, win, |name| ed_action(&win, &name));
    on!(e, on_tab_select, win, |id| {
        let mut w = win.borrow_mut();
        let cur = w.panes[0].as_ref().map(|p| nb_app::types::id_of(p.ed.note_id));
        if cur.as_deref() != Some(id.as_str()) {
            w.open_note(&id, 0);
        }
    });
    on!(e, on_tab_close, win, |id| tab_close(&win, &id));
    on!(e, on_wheel_pick, win, |x, y| {
        let (x, y) = clamp_unit(x, y);
        let v = {
            let w = win.borrow();
            let Some(a) = w.app() else { return };
            let ed = a.global::<Ed>();
            ed.set_wheel_x(x);
            ed.set_wheel_y(y);
            ed.get_wheel_value()
        };
        let c = nb_app::colors::wheel_color(x, y, v);
        style(&win, EditCommand::SetColor { rgba: c.0 }, Some(c));
    });
    on!(e, on_wheel_brightness, win, |v| {
        let (x, y) = {
            let w = win.borrow();
            let Some(a) = w.app() else { return };
            let ed = a.global::<Ed>();
            ed.set_wheel_value(v);
            ed.set_wheel_image(wheel_image(v));
            (ed.get_wheel_x(), ed.get_wheel_y())
        };
        let c = nb_app::colors::wheel_color(x, y, v);
        style(&win, EditCommand::SetColor { rgba: c.0 }, Some(c));
    });
    install_pinch();
}

fn clamp_unit(x: f32, y: f32) -> (f32, f32) {
    let r = (x * x + y * y).sqrt();
    if r > 1.0 {
        (x / r, y / r)
    } else {
        (x, y)
    }
}

fn wheel_image(v: f32) -> Image {
    rgba_image(WHEEL_PX, WHEEL_PX, &nb_app::colors::wheel_image(WHEEL_PX, v))
}

/// Pincement du trackpad → zoom du panneau sous le pointeur (fenêtre active).
pub(super) fn install_pinch() {
    if PINCH_INSTALLED.with(|c| c.replace(true)) {
        return;
    }
    crate::input::set_pinch_handler(Box::new(|factor, x, y| {
        let Some(w) = ACTIVE.with(|a| a.borrow().upgrade()) else { return };
        let Ok(mut win) = w.try_borrow_mut() else { return };
        let Some(a) = win.app() else { return };
        if a.global::<Ui>().get_screen() != 1 {
            return;
        }
        let left = if a.global::<Ed>().get_page_manager() { 260.0 } else { 0.0 };
        let top = if a.global::<Ui>().get_focus_mode() { 0.0 } else { 52.0 + if a.global::<Ed>().get_tabs().row_count() > 1 { 34.0 } else { 0.0 } };
        let (mut xl, yl) = (x - left, y - top);
        let pane = if win.panes[1].is_some() && xl > a.get_pane_a_w() + 8.0 { 1 } else { 0 };
        if pane == 1 {
            xl -= a.get_pane_a_w() + 8.0;
        }
        if let Some(p) = win.panes[pane].as_mut() {
            p.ed.zoom_by(factor, (xl, yl));
        }
        win.focused = pane;
        win.push_editor();
        win.request_redraw();
    }));
}

/// Fichiers déposés sur la fenêtre (événements winit) : mis de côté, importés par `poll`.
pub(super) fn install_drop(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
    let drops = win.borrow().drops.clone();
    let weak = Rc::downgrade(win);
    app.window().on_winit_window_event(move |_w, ev| {
        match ev {
            winit::event::WindowEvent::DroppedFile(p) => {
                drops.borrow_mut().push(p.clone());
                if let Some(w) = weak.upgrade() {
                    set_active(&w);
                }
            }
            winit::event::WindowEvent::Focused(true) => {
                if let Some(w) = weak.upgrade() {
                    set_active(&w);
                }
            }
            _ => {}
        }
        EventResult::Propagate
    });
}

// ------------------------------------------------------------------ onglets et sélecteur

pub(super) fn push_tabs(win: &Win, e: &Ed) {
    let cur = win.panes[0].as_ref().map(|p| (nb_app::types::id_of(p.ed.note_id), p.ed.title()));
    let items: Vec<crate::TabItem> = win
        .tabs
        .ids
        .iter()
        .map(|id| {
            let title = match &cur {
                Some((cid, t)) if cid == id => t.clone(),
                _ => uuid_of(id).and_then(|u| win.lib.store.note(u).ok().flatten()).map(|n| n.title).unwrap_or_default(),
            };
            let title = if title.is_empty() { tr("library-untitled") } else { title };
            crate::TabItem { id: id.into(), title: title.into(), active: cur.as_ref().is_some_and(|(c, _)| c == id) }
        })
        .collect();
    let model = e.get_tabs();
    let same = model.row_count() == items.len() && items.iter().enumerate().all(|(i, it)| model.row_data(i).as_ref() == Some(it));
    if !same {
        e.set_tabs(ModelRc::new(VecModel::from(items)));
    }
}

fn tab_close(w: &Rc<RefCell<Win>>, id: &str) {
    let mut win = w.borrow_mut();
    let cur = win.panes[0].as_ref().map(|p| nb_app::types::id_of(p.ed.note_id));
    let next = win.tabs.close(id);
    if cur.as_deref() == Some(id) {
        match next {
            Some(n) => win.open_note(&n, 0),
            None => win.back_to_library(),
        }
    } else {
        win.push_editor();
    }
}

fn push_switcher(win: &Win, q: &str) {
    let Some(a) = win.app() else { return };
    let items: Vec<crate::SwitchItem> = nb_app::tabs::switcher_entries(&win.lib, q)
        .into_iter()
        .map(|e| crate::SwitchItem { open: win.tabs.ids.contains(&e.id), id: e.id.into(), title: e.title.into(), subtitle: e.subtitle.into() })
        .collect();
    a.global::<Ui>().set_switcher_items(ModelRc::new(VecModel::from(items)));
}

fn switcher_pick(w: &Rc<RefCell<Win>>, id: &str, right: bool) {
    let mut win = w.borrow_mut();
    win.ui.close_modal();
    win.push_ui();
    win.open_note(id, if right { 1 } else { 0 });
    if let Some(a) = win.app() {
        request_keys_focus(&a, "switcher");
    }
}

// ------------------------------------------------------------------ actions

/// Actions du global `Ui` (menus, bibliothèque).
pub(super) fn ui_action(w: &Rc<RefCell<Win>>, name: &str) {
    match name {
        "switcher" => {
            let mut win = w.borrow_mut();
            win.ui.open_modal(Modal::NoteSwitcher);
            if let Some(a) = win.app() {
                a.global::<Ui>().set_switcher_query("".into());
                a.global::<Ui>().set_switcher_right(false);
            }
            push_switcher(&win, "");
            win.push_ui();
        }
        "template-new-note" | "template-insert-page" => {
            let new_note = name == "template-new-note";
            let mut win = w.borrow_mut();
            if !new_note && win.pane().is_none() {
                return;
            }
            win.ui.open_modal(Modal::Templates { new_note });
            if let Some(a) = win.app() {
                a.global::<Ui>().set_template_target(if new_note { "new-note" } else { "insert-page" }.into());
            }
            push_templates(&win);
            win.push_ui();
        }
        "templates-refresh" => push_templates(&w.borrow()),
        "print" => print_note(w),
        other => super::engines_ui::ui_action(w, other),
    }
}

/// Actions du global `Ed` (éditeur).
pub(super) fn ed_action(w: &Rc<RefCell<Win>>, name: &str) {
    set_active(w);
    match name {
        "favorite-toggle" => {
            let mut win = w.borrow_mut();
            let Some(id) = win.pane().map(|p| nb_app::types::id_of(p.ed.note_id)) else { return };
            let _ = win.lib.toggle_favorite(std::slice::from_ref(&id));
            win.push_library();
            win.push_editor();
        }
        "edit-tags" => {
            let id = w.borrow().pane().map(|p| nb_app::types::id_of(p.ed.note_id));
            if let Some(id) = id {
                super::open_tags_modal(w, &id);
            }
        }
        "wheel-open" => {
            let win = w.borrow();
            let Some(a) = win.app() else { return };
            let e = a.global::<Ed>();
            let (x, y, v) = nb_app::colors::wheel_position(hex_of(e.get_style_color()));
            e.set_wheel_x(x);
            e.set_wheel_y(y);
            e.set_wheel_value(v);
            e.set_wheel_image(wheel_image(v));
            e.set_wheel_mode(true);
        }
        "eyedropper" => {
            let mut win = w.borrow_mut();
            let Some(a) = win.app() else { return };
            let on = !a.global::<Ed>().get_eyedropper();
            a.global::<Ed>().set_eyedropper(on);
            if on {
                win.ui.close_popovers();
                win.push_ui();
            }
        }
        "present" => {
            let mut win = w.borrow_mut();
            let next = if win.ui.presenting.is_some() { None } else { Some(PresentMode::Left) };
            win.ui.set_presenting(next);
            win.push_ui();
            if next.is_some() {
                win.toast(&tr("desktop-phase2-presentation-note-gauche-recopiee-autre"));
            }
        }
        "present-left" | "present-right" => {
            let mut win = w.borrow_mut();
            let mode = if name == "present-right" { PresentMode::Right } else { PresentMode::Left };
            if mode == PresentMode::Right && win.panes[1].is_none() {
                win.toast(&tr("desktop-phase2-ouvrez-seconde-note-vue-partagee"));
                return;
            }
            win.ui.set_presenting(Some(mode));
            win.ui.close_popovers();
            win.push_ui();
        }
        "focus-mode" => {
            let mut win = w.borrow_mut();
            win.ui.toggle_focus_mode();
            win.push_ui();
            win.push_editor();
            win.request_redraw();
        }
        "swap-panes" => {
            let mut win = w.borrow_mut();
            if win.panes[1].is_none() {
                return;
            }
            win.panes.swap(0, 1);
            for p in win.panes.iter_mut().flatten() {
                // Les textures sont liées au côté (page-a / page-b) : recréées à la prochaine image.
                p.target = None;
            }
            win.focused = 1 - win.focused;
            if let Some(id) = win.panes[0].as_ref().map(|p| nb_app::types::id_of(p.ed.note_id)) {
                win.tabs.open(&id);
            }
            win.push_editor();
            win.request_redraw();
        }
        "image-to-ink" => image_file_to_ink(w),
        "image-block-to-ink" => image_block_to_ink(w),
        "stickers" => {
            let mut win = w.borrow_mut();
            win.stickers = nb_app::stickers::StickerBook::load(&win.lib.store);
            push_stickers(&win);
            win.ui.toggle_popover(Popover::Stickers);
            win.push_ui();
        }
        "save-sticker" => save_sticker(w),
        n if n.starts_with("settings:") => super::engines_ui::ui_action(w, n),
        n if n.starts_with("sticker:") => {
            let id = &n["sticker:".len()..];
            let mut win = w.borrow_mut();
            let Win { panes, focused, lib, .. } = &mut *win;
            let i = if panes[*focused].is_some() { *focused } else { 0 };
            let n = match panes[i].as_mut() {
                Some(p) => match p.ed.apply_with(EditCommand::InsertSticker { id: id.to_string(), at: None }, mono_ms(), &lib.store) {
                    EditReply::Effect(fx) => fx.selection.len(),
                    _ => 0,
                },
                None => 0,
            };
            win.ui.close_popovers();
            win.after_edit();
            win.push_ui();
            if n == 0 {
                win.toast(&tr("editor-unknown-sticker"));
            }
        }
        _ => {}
    }
}

// ------------------------------------------------------------------ modèles de page

fn push_templates(win: &Win) {
    let Some(a) = win.app() else { return };
    let landscape = a.global::<Ui>().get_template_landscape();
    let size = win.lib.prefs.default_page_size;
    let items: Vec<crate::PickItem> = nb_app::templates::catalog()
        .into_iter()
        .map(|t| {
            let thumb = TEMPLATE_THUMBS.with(|c| {
                c.borrow_mut()
                    .entry((t.id.to_string(), landscape))
                    .or_insert_with(|| {
                        let choice = nb_app::templates::TemplateChoice { id: t.id.into(), size, landscape, accent: ACCENT };
                        nb_app::templates::template_preview(&win.pdf, &choice, 240).map(|(w, h, px)| rgba_image(w, h, &px)).unwrap_or_default()
                    })
                    .clone()
            });
            let has = thumb.size().width > 0;
            crate::PickItem { id: t.id.into(), name: t.name.into(), category: t.category.into(), thumb, has_thumb: has }
        })
        .collect();
    a.global::<Ui>().set_templates(ModelRc::new(VecModel::from(items)));
}

fn template_pick(w: &Rc<RefCell<Win>>, id: &str) {
    let mut win = w.borrow_mut();
    let Some(Modal::Templates { new_note }) = win.ui.modal.clone() else { return };
    if !new_note && win.pane().is_some_and(|p| p.ed.layout == Layout::Whiteboard) {
        win.ui.close_modal();
        win.push_ui();
        win.toast(&tr("web-extras-modeles-page-appliquent-notes"));
        return;
    }
    let landscape = win.app().is_some_and(|a| a.global::<Ui>().get_template_landscape());
    let choice = nb_app::templates::TemplateChoice { id: id.into(), size: win.lib.prefs.default_page_size, landscape, accent: ACCENT };
    win.ui.close_modal();
    win.push_ui();
    if new_note {
        let Some(nid) = win.new_note(false) else { return };
        let _ = nid;
    }
    // Même commande que les coquilles iOS et Web (`EditCommand::InsertTemplate`).
    let size = match choice.size {
        nb_app::types::PageSize::A4 => 1,
        nb_app::types::PageSize::Legal => 2,
        nb_app::types::PageSize::A5 => 3,
        _ => 0,
    };
    let cmd = EditCommand::InsertTemplate { id: choice.id.clone(), size, landscape: choice.landscape, accent: choice.accent.0, page: if new_note { Some(0) } else { None } };
    drop(win);
    let res = match crate::window::edit_command(w, cmd) {
        EditReply::Index { value } => Ok(value),
        EditReply::Error { message } => Err(message),
        _ => Err(tr("desktop-phase2-reponse-inattendue")),
    };
    let mut win = w.borrow_mut();
    match res {
        Ok(_) => {
            let name = nb_app::templates::catalog().into_iter().find(|t| t.id == id).map(|t| t.name.to_string()).unwrap_or_else(|| tr("ios-features-modele"));
            win.after_edit();
            win.toast(&tr1("desktop-phase2-modele-applique", &name));
        }
        Err(e) => win.error(&tr("web-extras-modele-impossible"), &e),
    }
}

// ------------------------------------------------------------------ autocollants

fn push_stickers(win: &Win) {
    let Some(a) = win.app() else { return };
    let items: Vec<crate::PickItem> = win
        .stickers
        .list()
        .iter()
        .map(|s| {
            let thumb = s.thumb_png.as_deref().and_then(decode_png);
            crate::PickItem { id: s.id.clone().into(), name: s.name.clone().into(), category: "".into(), has_thumb: thumb.is_some(), thumb: thumb.unwrap_or_default() }
        })
        .collect();
    a.global::<Ed>().set_stickers(ModelRc::new(VecModel::from(items)));
}

fn save_sticker(w: &Rc<RefCell<Win>>) {
    let mut win = w.borrow_mut();
    let name = tr1("desktop-phase2-autocollant-numero", nb_app::stickers::StickerBook::load(&win.lib.store).list().len() + 1);
    let device = win.gpu.as_ref().map(|g| g.0.clone());
    let saved = {
        let Win { panes, focused, lib, .. } = &mut *win;
        let i = if panes[*focused].is_some() { *focused } else { 0 };
        panes[i].as_mut().and_then(|p| {
            // Même commande que les coquilles iOS et Web (`EditCommand::SaveSticker`).
            let EditReply::Created { id } = p.ed.apply_with(EditCommand::SaveSticker { name: name.clone() }, mono_ms(), &lib.store) else { return None };
            // Vignette : la zone de la sélection rendue hors écran (`Command::SetStickerThumbnail`
            // pour les autres coquilles).
            let png = match (p.canvas.as_mut(), p.ed.selection_bounds(), device.as_ref()) {
                (Some(c), Some(b), Some(d)) => c.begin_thumbnail(&p.ed, nb_app::canvas::ThumbnailArea::Region(b.inflate(6.0)), 160, true).and_then(|rb| {
                    let size = rb.size();
                    rb.wait(d).and_then(|rgba| nb_render::offscreen::encode_png(size.0, size.1, &rgba).ok())
                }),
                _ => None,
            };
            if let Some(png) = png {
                let mut book = nb_app::stickers::StickerBook::load(&lib.store);
                if book.set_thumbnail(&id, png) {
                    let _ = book.save(&lib.store);
                }
            }
            Some(id)
        })
    };
    win.stickers = nb_app::stickers::StickerBook::load(&win.lib.store);
    match saved {
        Some(_) => win.toast(&tr1("desktop-phase2-enregistre-inserer-autocollant", &name)),
        None => win.toast(&tr("web-extras-selectionnez-abord-traits-ou")),
    }
}

// ------------------------------------------------------------------ image → encre

fn image_file_to_ink(w: &Rc<RefCell<Win>>) {
    let Some(path) = rfd::FileDialog::new().set_title(tr("web-extras-image-encre")).add_filter(tr("desktop-learn-images"), &["png", "jpg", "jpeg", "gif", "webp"]).pick_file() else { return };
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => return w.borrow_mut().error(&tr("ios-share-lecture-impossible"), &e.to_string()),
    };
    image_bytes_to_ink(w, &bytes, None);
}

/// Vectorise une image et pose les traits au centre de la vue (ou au point `at` de la vue),
/// par `EditCommand::InsertImageAsInk`.
pub(crate) fn image_bytes_to_ink(w: &Rc<RefCell<Win>>, bytes: &[u8], at: Option<(f32, f32)>) -> usize {
    let r = crate::window::edit_command(w, EditCommand::InsertImageAsInk { bytes: bytes.to_vec(), at, max_side: 320.0, color: None });
    ink_result(w, r)
}

fn ink_result(w: &Rc<RefCell<Win>>, r: EditReply) -> usize {
    let mut win = w.borrow_mut();
    match r {
        EditReply::Effect(fx) => {
            let n = fx.selection.len();
            win.after_edit();
            win.toast(&tr1("desktop-phase2-trait-s-cree-s-partir", n));
            n
        }
        // Erreur déjà signalée par `edit` (toast).
        _ => 0,
    }
}

/// Image sélectionnée → traits à sa place (`EditCommand::ConvertImageToInk`).
fn image_block_to_ink(w: &Rc<RefCell<Win>>) {
    let r = crate::window::edit_command(w, EditCommand::ConvertImageToInk);
    ink_result(w, r);
}

// ------------------------------------------------------------------ pipette

pub(super) fn eyedrop(w: &Rc<RefCell<Win>>, pane: usize, x: f32, y: f32) {
    let picked = {
        let win = w.borrow();
        let Some(a) = win.app() else { return };
        let scale = a.window().scale_factor();
        let Some(p) = win.panes[pane].as_ref() else { return };
        let (Some(c), Some((tex, _, _)), Some((d, _))) = (p.canvas.as_ref(), p.target.as_ref(), win.gpu.as_ref()) else { return };
        c.begin_pixel_readback(tex, (x * scale).max(0.0) as u32, (y * scale).max(0.0) as u32).and_then(|rb| rb.wait(d)).map(|px| nb_app::colors::picked_color([px[0], px[1], px[2], px[3]]))
    };
    if let Some(a) = w.borrow().app() {
        a.global::<Ed>().set_eyedropper(false);
    }
    match picked {
        Some(c) => {
            style(w, EditCommand::SetColor { rgba: c.0 }, Some(c));
            w.borrow_mut().toast(&tr1("desktop-phase2-couleur-prise", c.to_hex()));
        }
        None => w.borrow_mut().toast(&tr("desktop-phase2-pipette-rien-lire-ici")),
    }
}

// ------------------------------------------------------------------ impression et images

/// Note à exporter : celle d'identifiant `id` (ouverte en lecture si besoin) ou la note active.
fn note_for_export(win: &mut Win, id: Option<String>) -> Option<nb_model::note::Note> {
    match &id {
        Some(i) if win.pane().is_none_or(|p| nb_app::types::id_of(p.ed.note_id) != *i) => {
            let u = uuid_of(i)?;
            let site = NoteStore::allocate_site(&win.lib.store);
            NoteStore::open_note(&win.lib.store, u, site).ok()
        }
        _ => win.pane().map(|p| {
            let mut n = nb_model::note::Note::new(p.ed.note.header().clone(), p.ed.note.site());
            n.receive_all(p.ed.note.log().iter().cloned());
            n
        }),
    }
}

fn print_note(w: &Rc<RefCell<Win>>) {
    let mut win = w.borrow_mut();
    let Some(note) = note_for_export(&mut win, None) else { return };
    win.pdf.load_note_assets(note.state(), &win.lib.store);
    let title = note.state().metadata.title.value.clone();
    let bytes = match win.pdf.export(note.state()) {
        Ok(b) => b,
        Err(e) => return win.error(&tr("web-io-impression-impossible"), &e),
    };
    drop(win);
    // Le panneau d'impression est modal : aucun emprunt de la fenêtre pendant son affichage.
    if let Err(e) = crate::platform::print_pdf(&bytes, &if title.is_empty() { tr("web-io-note") } else { title.clone() }) {
        w.borrow_mut().error(&tr("web-io-impression-impossible"), &e);
    }
}

/// Exporte les pages en images PNG ou JPEG dans un dossier choisi.
pub(super) fn export_images(w: &Rc<RefCell<Win>>, id: Option<String>, fmt: &str) {
    let open = w.borrow().pane().is_some_and(|p| id.as_ref().is_none_or(|i| nb_app::types::id_of(p.ed.note_id) == *i));
    let files: Vec<(String, Vec<u8>)> = if open {
        // Note ouverte : même commande que les autres coquilles (`EditCommand::ExportPageImages`).
        match crate::window::edit_command(w, EditCommand::ExportPageImages { format: if fmt == "jpeg" { 1 } else { 0 }, quality: 90, scale: 2.0, pages: None }) {
            EditReply::Files(f) => f.into_iter().map(|f| (f.file_name, f.bytes)).collect(),
            EditReply::Error { message } => return w.borrow_mut().error(&tr("ios-common-export-impossible"), &message),
            _ => return,
        }
    } else {
        let mut win = w.borrow_mut();
        let Some(note) = note_for_export(&mut win, id) else { return };
        win.pdf.load_note_assets(note.state(), &win.lib.store);
        let format = if fmt == "jpeg" { nb_app::image_export::ImageFormat::Jpeg(90) } else { nb_app::image_export::ImageFormat::Png };
        match nb_app::image_export::export_page_images(&win.pdf, note.state(), format, 2.0, None) {
            Ok(f) => f,
            Err(e) => return win.error(&tr("ios-common-export-impossible"), &e),
        }
    };
    let Some(dir) = rfd::FileDialog::new().set_title(tr("desktop-engines-exporter-pages-images")).pick_folder() else { return };
    let mut n = 0;
    for (name, bytes) in &files {
        if std::fs::write(dir.join(name), bytes).is_ok() {
            n += 1;
        }
    }
    let mut win = w.borrow_mut();
    win.toast(&tr2("desktop-engines-image-s-exportee-s", n, dir.display()));
    let _ = crate::platform::reveal(&dir);
}

// ------------------------------------------------------------------ fichiers déposés

/// Importe les fichiers déposés : dans la bibliothèque, chaque document devient une note (les
/// images forment une note, une page par image) ; dans l'éditeur, images et PDF s'insèrent dans
/// la note active.
pub(super) fn import_dropped(w: &Rc<RefCell<Win>>, paths: Vec<std::path::PathBuf>) {
    let mut win = w.borrow_mut();
    let editor = win.app().is_some_and(|a| a.global::<Ui>().get_screen() == 1) && win.pane().is_some();
    if !editor && !super::billing_ui::allow(&mut win, nb_app::billing::Gate::CreateNotes { count: paths.len() as i64, owned: 0 }) {
        return;
    }
    let mut images: Vec<(Vec<u8>, String)> = Vec::new();
    let mut done = 0;
    for path in paths {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("document").to_string();
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let res: Result<(), String> = if nb_app::images::sniff_mime(&bytes).is_some() {
            if editor {
                let Win { panes, focused, lib, .. } = &mut *win;
                let i = if panes[*focused].is_some() { *focused } else { 0 };
                panes[i].as_mut().map(|p| nb_app::images::insert_image(&mut p.ed, &lib.store, &bytes, &name).map(|_| ())).unwrap_or(Ok(()))
            } else {
                images.push((bytes, name.clone()));
                Ok(())
            }
        } else {
            match ext.as_str() {
                "pdf" if editor => {
                    let pdf = win.pdf.clone();
                    let Win { panes, focused, lib, .. } = &mut *win;
                    let i = if panes[*focused].is_some() { *focused } else { 0 };
                    panes[i].as_mut().map(|p| pdf.insert_into(&mut p.ed, &lib.store, bytes, &name).map(|_| ())).unwrap_or(Ok(()))
                }
                "pdf" => {
                    let pdf = win.pdf.clone();
                    pdf.import_as_note(&mut win.lib, bytes, &name).map(|_| ())
                }
                "ntb" => nb_app::ntb::read_ntb(&bytes, &name).and_then(|imp| nb_app::ntb::store_imported(&mut win.lib, imp)).map(|_| ()),
                _ => Err("format non pris en charge (PDF, .ntb, images)".into()),
            }
        };
        match res {
            Ok(()) => done += 1,
            Err(e) => win.error(&tr1("desktop-phase2-import-impossible", &name), &e),
        }
    }
    if !images.is_empty() {
        match nb_app::images::import_images_as_note(&mut win.lib, &images) {
            Ok(_) => {}
            Err(e) => win.error(&tr("desktop-engines-import-images-impossible"), &e),
        }
    }
    if editor {
        win.after_edit();
    } else {
        win.push_library();
    }
    if done > 0 {
        win.toast(&tr1("desktop-phase2-fichier-s-importe-s", done));
    }
}

// ------------------------------------------------------------------ présentation

/// Fenêtre de présentation (écran externe) : son propre périphérique wgpu et son canevas.
pub struct Presenter {
    pub window: crate::PresentWindow,
    canvas: Option<CanvasView>,
    gpu: Option<(wgpu::Device, wgpu::Queue)>,
    target: Option<(wgpu::Texture, wgpu::TextureView, (u32, u32))>,
}

/// Ouvre ou ferme la fenêtre de présentation selon `ui.presenting`.
pub(super) fn sync_presenter(win: &mut Win) {
    match (win.ui.presenting, win.presenter.is_some()) {
        (None, true) => {
            if let Some(p) = win.presenter.take() {
                let _ = p.window.hide();
                // Libérée hors du rappel en cours (qui peut venir de cette fenêtre).
                slint::Timer::single_shot(std::time::Duration::from_millis(0), move || drop(p));
            }
        }
        (Some(_), false) => open_presenter(win),
        (Some(_), true) => {
            if let Some(p) = &win.presenter {
                p.window.window().request_redraw();
            }
        }
        _ => {}
    }
}

fn open_presenter(win: &mut Win) {
    let me = WINDOWS.with(|ws| ws.borrow().iter().find(|r| std::ptr::eq(r.as_ptr(), win as *const Win)).cloned());
    let Some(me) = me else { return };
    let Ok(window) = crate::PresentWindow::new() else { return };
    super::install_tr(&window.global::<crate::Tr>());
    {
        let weak = Rc::downgrade(&me);
        window.on_exit(move || {
            if let Some(w) = weak.upgrade() {
                if let Ok(mut win) = w.try_borrow_mut() {
                    win.ui.set_presenting(None);
                    win.push_ui();
                }
            }
        });
    }
    {
        let weak = Rc::downgrade(&me);
        window.window().on_close_requested(move || {
            if let Some(w) = weak.upgrade() {
                if let Ok(mut win) = w.try_borrow_mut() {
                    win.ui.set_presenting(None);
                    win.push_ui();
                }
            }
            slint::CloseRequestResponse::HideWindow
        });
    }
    {
        let weak = Rc::downgrade(&me);
        let res = window.window().set_rendering_notifier(move |state, api| {
            let Some(w) = weak.upgrade() else { return };
            let Ok(mut win) = w.try_borrow_mut() else { return };
            match (state, api) {
                (slint::RenderingState::RenderingSetup, slint::GraphicsAPI::WGPU30 { device, queue, .. }) => {
                    if let Some(p) = win.presenter.as_mut() {
                        p.gpu = Some((device.clone(), queue.clone()));
                    }
                }
                (slint::RenderingState::BeforeRendering, _) => render_presenter(&mut win),
                _ => {}
            }
        });
        if let Err(e) = res {
            eprintln!("présentation : rendu wgpu indisponible : {e:?}");
        }
    }
    let _ = window.show();
    place_on_external_display(&window);
    win.presenter = Some(Presenter { window, canvas: None, gpu: None, target: None });
}

/// Plein écran sur un autre moniteur que celui de la fenêtre principale, s'il y en a un.
fn place_on_external_display(window: &crate::PresentWindow) {
    use slint::winit_030::{winit, WinitWindowAccessor};
    window.window().with_winit_window(|ww: &winit::window::Window| {
        let current = ww.current_monitor();
        let other = ww.available_monitors().find(|m| current.as_ref() != Some(m));
        if let Some(m) = other {
            ww.set_fullscreen(Some(winit::window::Fullscreen::Borderless(Some(m))));
        }
    });
}

/// Rendu de la note recopiée dans la fenêtre de présentation : même zone que le panneau du
/// présentateur, mise à l'échelle de l'écran externe (laser et encre en direct compris).
pub(super) fn render_presenter(win: &mut Win) {
    let Some(a) = win.app() else { return };
    let pane = if win.ui.presenting == Some(PresentMode::Right) && win.panes[1].is_some() { 1 } else { 0 };
    let pane_w = if pane == 0 { a.get_pane_a_w() } else { a.get_pane_b_w() };
    let now = mono_ms();
    let Win { presenter, panes, pdf, text, .. } = win;
    let Some(pr) = presenter.as_mut() else { return };
    let Some((device, queue)) = pr.gpu.clone() else { return };
    let size = pr.window.window().size();
    let px = (size.width.max(1), size.height.max(1));
    let Some(p) = panes[pane].as_ref() else {
        pr.window.set_caption(tr("desktop-phase2-aucune-note").into());
        return;
    };
    let canvas = pr.canvas.get_or_insert_with(|| new_canvas(&device, &queue, pdf, text));
    canvas.set_desk([0.106, 0.114, 0.129, 1.0]);
    if pr.target.as_ref().is_none_or(|t| t.2 != px) {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dowze-note-presentation"),
            size: wgpu::Extent3d { width: px.0, height: px.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        if let Ok(img) = Image::try_from(tex.clone()) {
            pr.window.set_page(img);
        }
        pr.target = Some((tex, view, px));
    }
    let scale = px.0 as f32 / pane_w.max(1.0);
    let (_, view, _) = pr.target.as_ref().unwrap();
    let st = canvas.render(view, px, scale, &p.ed, now);
    if canvas.pending(&p.ed, px, scale) || st.tiles_pending > 0 || !p.ed.laser.is_empty() {
        pr.window.window().request_redraw();
    }
}
