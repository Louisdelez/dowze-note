//! Bibliothèque de démonstration (`--demo`) et captures scriptées (`--shots <dossier>`) :
//! parcours des écrans P0 enregistré avec `Window::take_snapshot` (pas besoin de l'autorisation
//! d'enregistrement de l'écran).

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use nb_app::commands::EditCommand;
use nb_app::store::{LibraryStore, NoteStore};
use nb_app::types::{id_of, uuid_of, Color, PointerEvent, PointerPhase, PointerSample};
use nb_app::{EditorController, LibraryController};
use nb_model::ids::SiteId;
use nb_store::server::StoreClient;
use nb_store::OrganizerKind;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model};

use crate::window::{mono_ms, Win};
use crate::{Ed, Ui};

fn scribble(ed: &mut EditorController, x0: f32, y0: f32, len: f32, seed: f32, t0: f64) {
    let n = 60;
    let ev = |ph, x: f32, y: f32, t: f64| PointerEvent::single(ph, PointerSample::mouse(x, y, t));
    ed.pointer(&ev(PointerPhase::Down, x0, y0, t0), t0);
    for i in 1..n {
        let f = i as f32 / (n - 1) as f32;
        let x = x0 + f * len;
        let y = y0 + ((f * 22.0 + seed).sin() * 7.0) + ((f * 5.0 + seed).cos() * 3.0);
        let t = t0 + i as f64 * 8.0;
        ed.pointer(&ev(PointerPhase::Move, x, y, t), t);
    }
    ed.pointer(&ev(PointerPhase::Up, x0 + len, y0, t0 + n as f64 * 8.0), t0 + n as f64 * 8.0);
}

fn fill_note(ed: &mut EditorController, lines: usize, accent: Color) {
    ed.resize(900.0, 760.0);
    let mut t = 0.0;
    for i in 0..lines {
        if i % 4 == 2 {
            ed.toolbox.set_color(accent);
        } else {
            ed.toolbox.set_color(Color::BLACK);
        }
        scribble(ed, 140.0 + (i % 3) as f32 * 12.0, 170.0 + i as f32 * 26.0, 300.0 + (i * 37 % 180) as f32, i as f32, t);
        t += 2000.0;
    }
}

/// Remplit une bibliothèque vide : séparateur et sujets, dossiers imbriqués, notes manuscrites.
/// Petite image de démonstration : dégradé sarcelle → ambre, disque clair au centre.
fn demo_png() -> Vec<u8> {
    let (w, h) = (240u32, 160u32);
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / w as f32;
            let (dx, dy) = (x as f32 - 120.0, y as f32 - 80.0);
            let disc = (dx * dx + dy * dy).sqrt() < 40.0;
            let (r, g, b) = if disc { (250.0, 246.0, 236.0) } else { (29.0 + t * 200.0, 133.0 + t * 40.0 - y as f32 * 0.2, 130.0 - t * 90.0) };
            px.extend_from_slice(&[r as u8, g as u8, b as u8, 255]);
        }
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().expect("PNG");
        wr.write_image_data(&px).expect("PNG");
    }
    out
}

/// Image de démonstration pour « Image en encre » : quelques boucles et traits sombres
/// épais sur fond clair (comme une photo d'écriture).
fn ink_demo_png() -> Vec<u8> {
    let (w, h) = (360u32, 160u32);
    let mut px = vec![250u8; (w * h * 4) as usize];
    let mut dot = |x: f32, y: f32| {
        for dy in -3i32..=3 {
            for dx in -3i32..=3 {
                if dx * dx + dy * dy > 10 {
                    continue;
                }
                let (xi, yi) = (x as i32 + dx, y as i32 + dy);
                if xi >= 0 && yi >= 0 && (xi as u32) < w && (yi as u32) < h {
                    let o = ((yi as u32 * w + xi as u32) * 4) as usize;
                    px[o..o + 3].copy_from_slice(&[24, 30, 60]);
                }
            }
        }
    };
    // Trois boucles cursives et un soulignement.
    for i in 0..600 {
        let t = i as f32 / 600.0 * std::f32::consts::TAU * 3.0;
        dot(40.0 + t * 14.0 + 22.0 * t.sin(), 70.0 - 30.0 * t.cos());
    }
    for i in 0..280 {
        dot(30.0 + i as f32, 130.0 + (i as f32 * 0.05).sin() * 4.0);
    }
    for i in 0..60 {
        let a = i as f32 / 60.0 * std::f32::consts::TAU;
        dot(320.0 + 18.0 * a.cos(), 60.0 + 18.0 * a.sin());
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().expect("PNG");
        wr.write_image_data(&px).expect("PNG");
    }
    out
}

pub fn seed_demo(store: &StoreClient) {
    let Ok(mut lib) = LibraryController::new(store_clone(store)) else { return };
    if !lib.view().notes.is_empty() {
        return;
    }
    let mk = |lib: &mut LibraryController<StoreClient>, parent: Option<&str>, kind, title: &str, color: u32, emoji: Option<&str>| {
        let id = lib.create_folder(parent, kind).ok().flatten().unwrap();
        lib.rename_folder(&id, title).ok();
        lib.edit_folder(&id, title, Some(Color::from_u24(color)), emoji.map(str::to_string)).ok();
        id
    };
    let sem = mk(&mut lib, None, OrganizerKind::Divider, "Semestre 1", 0x6a6964, None);
    let bio = mk(&mut lib, Some(&sem), OrganizerKind::Subject, "Biologie", 0x2f9e44, None);
    let chi = mk(&mut lib, Some(&sem), OrganizerKind::Subject, "Chimie", 0x4498f7, Some("⚗️"));
    let his = mk(&mut lib, Some(&sem), OrganizerKind::Subject, "Histoire", 0xe14e41, None);
    let per = mk(&mut lib, None, OrganizerKind::Folder, "Personnel", 0xeda138, None);
    let rec = mk(&mut lib, Some(&per), OrganizerKind::Folder, "Recettes", 0x961dc0, None);
    let notes = [
        ("Cellule et mitose", Some(&bio), 0x2f9e44, 9),
        ("Génétique — chapitre 3", Some(&bio), 0x2f9e44, 6),
        ("Liaisons covalentes", Some(&chi), 0x4498f7, 8),
        ("TD 2 — stœchiométrie", Some(&chi), 0x4498f7, 5),
        ("Révolution française", Some(&his), 0xe14e41, 10),
        ("Tarte aux pommes", Some(&rec), 0x961dc0, 4),
        ("Idées en vrac", None, 0x1d8582, 7),
        ("Réunion du lundi", None, 0xeda138, 5),
    ];
    for (i, (title, folder, accent, lines)) in notes.iter().enumerate() {
        lib.collection = match folder {
            Some(f) => nb_app::library::Collection::Folder((*f).clone()),
            None => nb_app::library::Collection::All,
        };
        let Ok(id) = lib.create_note(Some(title)) else { continue };
        let u = uuid_of(&id).unwrap();
        let note = NoteStore::open_note(store, u, SiteId(100 + i as u16)).unwrap();
        let mut ed = EditorController::new(note, nb_app::toolbox::Toolbox::new(&nb_ink::InkConstants::default()), nb_app::types::PaperKind::Lined, nb_app::types::PageSize::Letter);
        ed.set_title(title);
        fill_note(&mut ed, *lines, Color::from_u24(*accent));
        ed.flush(store);
        lib.note_edited(&id, title, 1);
        if i % 3 == 0 {
            let _ = lib.toggle_favorite(std::slice::from_ref(&id));
        }
    }
    lib.collection = nb_app::library::Collection::All;
    // Une note à la corbeille.
    if let Ok(id) = lib.create_note(Some("Brouillon supprimé")) {
        let _ = lib.trash(&[id]);
    }
    let _ = per;
    LibraryStore::announce_library_changed(store);
}

fn store_clone(_s: &StoreClient) -> StoreClient {
    crate::window::client()
}

fn save(win: &Rc<RefCell<Win>>, dir: &std::path::Path, name: &str) {
    let Some(app) = win.borrow().app.upgrade() else { return };
    // La fenêtre peut être masquée (session verrouillée) : le canevas est rendu ici.
    for _ in 0..40 {
        crate::window::render_panes(&mut win.borrow_mut());
    }
    save_window(app.window(), dir, name);
}

fn save_window(window: &slint::Window, dir: &std::path::Path, name: &str) {
    match window.take_snapshot() {
        Ok(buf) => {
            let path = dir.join(name);
            let file = std::fs::File::create(&path).expect("png");
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), buf.width(), buf.height());
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().expect("en-tête png");
            w.write_image_data(buf.as_bytes()).expect("png");
            println!("capture {}", path.display());
        }
        Err(e) => eprintln!("capture impossible : {e:?}"),
    }
}

fn click(app: &crate::AppWindow, x: f32, y: f32) {
    let p = LogicalPosition::new(x, y);
    let w = app.window();
    w.dispatch_event(WindowEvent::PointerMoved { position: p });
    w.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
}

fn draw(app: &crate::AppWindow, pts: &[(f32, f32)]) {
    let w = app.window();
    w.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(pts[0].0, pts[0].1) });
    w.dispatch_event(WindowEvent::PointerPressed { position: LogicalPosition::new(pts[0].0, pts[0].1), button: PointerEventButton::Left });
    for (x, y) in &pts[1..] {
        w.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(*x, *y) });
    }
    let l = pts[pts.len() - 1];
    w.dispatch_event(WindowEvent::PointerReleased { position: LogicalPosition::new(l.0, l.1), button: PointerEventButton::Left });
}

/// Sélectionne toute l'encre de la note affichée (avant une conversion).
fn select_ink(win: &Rc<RefCell<Win>>) {
    let mut w = win.borrow_mut();
    if let Some(p) = w.pane_mut() {
        p.ed.selection = p.ed.note.state().live_entities().filter(|e| matches!(e.body, nb_model::entities::EntityBody::Ink(_))).map(|e| e.id).collect();
    }
    w.push_editor();
}

fn wave(x0: f32, y0: f32, len: f32, amp: f32) -> Vec<(f32, f32)> {
    (0..90).map(|i| {
        let t = i as f32 / 89.0;
        (x0 + t * len, y0 + (t * 20.0).sin() * amp)
    }).collect()
}

fn type_text(app: &crate::AppWindow, s: &str) {
    for ch in s.chars() {
        let t: slint::SharedString = ch.to_string().into();
        app.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        app.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
}

/// Captures en cours (`--shots`) : pas de réseau ni de notification système.
pub fn active() -> bool {
    std::env::args().any(|a| a == "--shots")
}

/// Parcours scripté : une étape toutes les 800 ms.
pub fn start(win: Rc<RefCell<Win>>, dir: PathBuf) {
    std::fs::create_dir_all(&dir).ok();
    crate::window::SYNTH_CLOCK.with(|c| c.set(Some(1.0e7)));
    let step = Rc::new(Cell::new(0u32));
    let first_note = Rc::new(RefCell::new(String::new()));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(800), move || {
        let n = step.get();
        step.set(n + 1);
        let Some(app) = win.borrow().app.upgrade() else { return };
        let tool = |kind: nb_app::toolbox::ToolKind| {
            let mut w = win.borrow_mut();
            if let Some(p) = w.pane_mut() {
                p.ed.toolbox.activate_kind(kind);
                p.ed.tool_changed();
            }
            w.push_editor();
        };
        // Les 3 premières notes sont ouvertes puis refermées pour produire leurs vignettes.
        let ids: Vec<String> = win.borrow_mut().lib.view().notes.iter().map(|c| c.id.clone()).collect();
        match n {
            0..=11 => {
                let k = (n / 2) as usize;
                if let Some(id) = ids.get(k) {
                    if n.is_multiple_of(2) {
                        win.borrow_mut().open_note(id, 0);
                    } else {
                        win.borrow_mut().back_to_library();
                    }
                }
            }
            12 => save(&win, &dir, "01-bibliotheque.png"),
            13 => {
                let mut w = win.borrow_mut();
                w.lib.set_view(nb_app::prefs::NotesView::List);
                w.lib.set_select_mode(true);
                if ids.len() > 2 {
                    w.lib.toggle_selected(&ids[0]);
                    w.lib.toggle_selected(&ids[2]);
                }
                w.push_library();
            }
            14 => save(&win, &dir, "02-liste-selection.png"),
            15 => {
                let mut w = win.borrow_mut();
                w.lib.set_select_mode(false);
                w.lib.set_view(nb_app::prefs::NotesView::Grid);
                let folder = w.lib.view().rows.iter().find(|r| r.title == "Chimie").map(|r| r.id.clone());
                if let Some(f) = folder {
                    w.lib.select_collection(nb_app::library::Collection::Folder(f.clone()));
                    w.push_library();
                    drop(w);
                    app.global::<crate::Lib>().invoke_edit_folder(f.into());
                }
            }
            16 => save(&win, &dir, "03-modifier-dossier.png"),
            17 => {
                win.borrow_mut().ui.close_modal();
                win.borrow_mut().push_ui();
                app.global::<crate::Lib>().invoke_select_row("trash".into());
            }
            18 => save(&win, &dir, "04-supprimees.png"),
            19 => {
                app.global::<crate::Lib>().invoke_select_row("all".into());
                app.global::<Ui>().invoke_open_settings();
                app.global::<Ui>().set_settings_section("editor".into());
            }
            20 => save(&win, &dir, "05-reglages.png"),
            21 => {
                win.borrow_mut().ui.close_modal();
                win.borrow_mut().push_ui();
                if let Some(id) = ids.first() {
                    *first_note.borrow_mut() = id.clone();
                    win.borrow_mut().open_note(id, 0);
                }
            }
            22 => {
                tool(nb_app::toolbox::ToolKind::Pen);
                draw(&app, &wave(140.0, 560.0, 380.0, 8.0));
                app.global::<Ed>().invoke_set_color(slint::Color::from_rgb_u8(0xe1, 0x4e, 0x41));
                draw(&app, &wave(140.0, 600.0, 260.0, 6.0));
                tool(nb_app::toolbox::ToolKind::Highlighter);
                draw(&app, &[(150.0, 210.0), (330.0, 211.0), (470.0, 212.0)]);
                tool(nb_app::toolbox::ToolKind::Pen);
                // Bloc image (PNG fabriqué ici) à droite de la page.
                let png = demo_png();
                let mut w = win.borrow_mut();
                let Win { panes, lib, .. } = &mut *w;
                if let Some(p) = panes[0].as_mut() {
                    let at = p.ed.viewport.screen_to_doc(1040.0, 300.0);
                    if let Err(e) = nb_app::images::insert_image_at(&mut p.ed, &lib.store, &png, "degrade.png", Some(at), 120.0) {
                        eprintln!("image : {e}");
                    }
                }
                w.after_edit();
            }
            23 => {
                save(&win, &dir, "06-editeur.png");
                // Rognage de l'image : sélection, poignée droite tirée vers la gauche.
                {
                    use nb_app::commands::EditCommand as C;
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        let img = p.ed.note.state().live_entities().find(|e| matches!(&e.body, nb_model::entities::EntityBody::Block(b) if b.state.kind.value == nb_model::values::BlockKind::Image)).map(|e| e.id);
                        if let Some(id) = img {
                            p.ed.apply(C::ActivateTool { kind: "lasso".into() }, mono_ms());
                            p.ed.selection = vec![id];
                            p.ed.apply(C::BeginCrop, mono_ms());
                            if let Some(f) = nb_app::crop::ImageFrame::of(&p.ed, id) {
                                let (x, y) = p.ed.viewport.doc_to_screen(f.m.apply(nb_ink::vec2(f.w, f.h * 0.5)));
                                let d = f.w * 0.35 * p.ed.viewport.zoom;
                                let ev = |ph, x, y, t| C::Pointer { event: PointerEvent::single(ph, PointerSample::mouse(x, y, t)) };
                                p.ed.apply(ev(PointerPhase::Down, x, y, 1.0), 1.0);
                                p.ed.apply(ev(PointerPhase::Move, x - d, y, 9.0), 9.0);
                                p.ed.apply(ev(PointerPhase::Up, x - d, y, 17.0), 17.0);
                            }
                        }
                    }
                    w.push_editor();
                }
                save(&win, &dir, "06b-rognage.png");
                {
                    use nb_app::commands::EditCommand as C;
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.apply(C::CommitCrop, mono_ms());
                    }
                    w.after_edit();
                }
            }
            24 => {
                let id = win.borrow().pane().map(|p| p.ed.toolbox.active).unwrap_or(1);
                app.global::<Ed>().invoke_tool_tapped(id as i32, 300.0, 60.0);
            }
            25 => save(&win, &dir, "07-popover-stylo.png"),
            26 => {
                let id = win.borrow().pane().and_then(|p| p.ed.toolbox.slots.iter().find(|t| t.kind == nb_app::toolbox::ToolKind::Eraser).map(|t| t.id)).unwrap_or(4);
                app.global::<Ed>().invoke_tool_tapped(id as i32, 400.0, 60.0);
                app.global::<Ed>().invoke_tool_tapped(id as i32, 400.0, 60.0);
            }
            27 => save(&win, &dir, "08-popover-gomme.png"),
            28 => {
                app.global::<Ed>().invoke_close_popover();
                let id = win.borrow().pane().and_then(|p| p.ed.toolbox.slots.iter().find(|t| t.kind == nb_app::toolbox::ToolKind::Shapes).map(|t| t.id)).unwrap_or(7);
                app.global::<Ed>().invoke_tool_tapped(id as i32, 520.0, 60.0);
                app.global::<Ed>().invoke_close_popover();
                {
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.toolbox.set_shape(nb_app::toolbox::ShapeKind::Ellipse);
                    }
                }
                draw(&app, &[(600.0, 520.0), (700.0, 590.0), (760.0, 620.0)]);
                {
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.toolbox.set_shape(nb_app::toolbox::ShapeKind::Star);
                    }
                }
                draw(&app, &[(800.0, 500.0), (880.0, 600.0)]);
                app.global::<Ed>().invoke_tool_tapped(id as i32, 520.0, 60.0);
            }
            29 => save(&win, &dir, "09-formes.png"),
            30 => {
                app.global::<Ed>().invoke_close_popover();
                tool(nb_app::toolbox::ToolKind::Lasso);
                draw(&app, &[(110.0, 520.0), (560.0, 520.0), (560.0, 640.0), (110.0, 640.0), (110.0, 520.0)]);
            }
            31 => save(&win, &dir, "10-selection.png"),
            32 => {
                {
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.clear_selection();
                        p.ed.add_page(None, mono_ms());
                        p.ed.add_page(None, mono_ms());
                        p.ed.toggle_bookmark(1);
                        p.ed.set_paper(Some(2), nb_app::types::PaperKind::Grid, nb_app::types::PageSize::A4);
                        p.ed.go_to_page(0, mono_ms());
                    }
                    w.after_edit();
                }
                app.global::<Ed>().invoke_toggle_page_manager();
            }
            33 => save(&win, &dir, "11-gestionnaire-pages.png"),
            34 => {
                app.global::<Ed>().invoke_toggle_page_manager();
                app.global::<Ui>().set_modal("paper".into());
                win.borrow_mut().ui.open_modal(nb_app::ui_state::Modal::PaperPicker);
                win.borrow_mut().push_ui();
            }
            35 => save(&win, &dir, "12-papier.png"),
            36 => {
                win.borrow_mut().ui.close_modal();
                app.global::<Ed>().invoke_customise_begin();
            }
            37 => save(&win, &dir, "13-personnaliser.png"),
            38 => {
                app.global::<Ed>().invoke_customise_done(false);
                app.global::<Ed>().invoke_zoom_set(200.0);
                app.global::<Ed>().invoke_open_popover("zoom".into(), 0.0, 0.0);
            }
            39 => save(&win, &dir, "14-zoom.png"),
            40 => {
                app.global::<Ed>().invoke_close_popover();
                app.global::<Ed>().invoke_zoom_reset();
                tool(nb_app::toolbox::ToolKind::Text);
                click(&app, 160.0, 690.0);
            }
            41 => {
                click(&app, 200.0, 700.0);
                type_text(&app, "Zone de texte : saisie, accents é è à ç, IME");
            }
            42 => {
                // Mise en forme pendant l'édition (texte riche, sélection et curseur dessinés par
                // nb-text dans le canevas).
                let ed_cmd = |c: EditCommand| {
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.apply(c, crate::window::mono_ms());
                    }
                    w.after_edit();
                };
                ed_cmd(EditCommand::TextSetSelection { anchor: 0, focus: 200 });
                app.global::<Ed>().invoke_text_format(7, 20.0, slint::Color::default());
                ed_cmd(EditCommand::TextSetSelection { anchor: 0, focus: 13 });
                app.global::<Ed>().invoke_text_format(0, 0.0, slint::Color::default());
                app.global::<Ed>().invoke_text_format(8, 0.0, slint::Color::from_rgb_u8(0x17, 0x24, 0xcb));
                // Lien sur « accents ».
                ed_cmd(EditCommand::TextSetSelection { anchor: 24, focus: 31 });
                ed_cmd(EditCommand::TextSetLink { url: "https://fr.wikipedia.org/wiki/Diacritique".into(), text: None });
                ed_cmd(EditCommand::TextSetSelection { anchor: 0, focus: 13 });
                save(&win, &dir, "15-texte.png");
                // Curseur au milieu, menu « / » ouvert.
                ed_cmd(EditCommand::TextSetSelection { anchor: 200, focus: 200 });
                type_text(&app, "\n");
                type_text(&app, "/");
            }
            43 => {
                save(&win, &dir, "15a-texte-menu.png");
                type_text(&app, "\u{1b}");
                type_text(&app, "\u{8}");
                // Échap : fin de l'édition ; le texte reste riche.
                type_text(&app, "\u{1b}");
                app.set_focus_request(app.get_focus_request() + 1);
            }
            44 => {
                save(&win, &dir, "15b-texte-riche.png");
                tool(nb_app::toolbox::ToolKind::Pen);
                app.global::<Ui>().invoke_set_theme(true);
                app.global::<Ed>().invoke_toggle_split();
            }
            45 => {
                win.borrow_mut().focused = 1;
                draw(&app, &wave(800.0, 300.0, 300.0, 9.0));
            }
            46 => save(&win, &dir, "16-vue-partagee-sombre.png"),
            47 => {
                app.global::<Ed>().invoke_toggle_split();
                app.global::<Ui>().invoke_set_theme(false);
                {
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.set_layout(nb_app::types::Layout::Whiteboard);
                    }
                    w.after_edit();
                }
                tool(nb_app::toolbox::ToolKind::Pen);
                draw(&app, &wave(200.0, 400.0, 600.0, 30.0));
            }
            48 => save(&win, &dir, "17-tableau-blanc.png"),
            49 => {
                win.borrow_mut().back_to_library();
                app.global::<Ui>().invoke_open_settings();
                app.global::<Ui>().set_settings_section("about".into());
            }
            50 => save(&win, &dir, "18-a-propos.png"),
            51 => {
                win.borrow_mut().ui.close_modal();
                win.borrow_mut().push_ui();
            }
            52 => save(&win, &dir, "19-bibliotheque-vignettes.png"),
            // ---- phase 2
            53 => {
                // Survol d'une carte : le bouton « ⋯ » apparaît après 400 ms.
                app.window().dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(370.0, 180.0) });
            }
            54 => save(&win, &dir, "20-menu-survol.png"),
            55 => {
                app.window().dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(1200.0, 700.0) });
                if ids.len() > 3 {
                    win.borrow_mut().open_note(&ids[0], 0);
                    win.borrow_mut().open_note(&ids[3], 0);
                    win.borrow_mut().open_note(&ids[1], 0);
                }
                app.global::<Ui>().invoke_action("switcher".into());
                app.global::<Ui>().invoke_switcher_filter("i".into());
            }
            56 => save(&win, &dir, "21-onglets-selecteur.png"),
            57 => {
                win.borrow_mut().ui.close_modal();
                win.borrow_mut().push_ui();
                app.global::<Ed>().invoke_action("focus-mode".into());
            }
            58 => save(&win, &dir, "22-concentration.png"),
            59 => {
                app.global::<Ed>().invoke_action("focus-mode".into());
                tool(nb_app::toolbox::ToolKind::Pen);
                let id = win.borrow().pane().map(|p| p.ed.toolbox.active).unwrap_or(1);
                app.global::<Ed>().invoke_tool_tapped(id as i32, 300.0, 60.0);
                app.global::<Ed>().invoke_action("wheel-open".into());
                app.global::<Ed>().invoke_wheel_pick(0.55, -0.35);
            }
            60 => save(&win, &dir, "23-roue-chromatique.png"),
            61 => {
                app.global::<Ed>().invoke_close_popover();
                app.global::<Ed>().invoke_set_dock(2);
            }
            62 => {
                app.global::<Ed>().invoke_open_popover("more-tools".into(), 64.0, 420.0);
            }
            63 => save(&win, &dir, "24-autres-outils.png"),
            64 => {
                app.global::<Ed>().invoke_close_popover();
                app.global::<Ed>().invoke_set_dock(0);
                app.global::<Ui>().invoke_action("template-insert-page".into());
            }
            65 => save(&win, &dir, "25-modeles.png"),
            66 => app.global::<Ui>().invoke_template_pick("cornell".into()),
            67 => save(&win, &dir, "26-page-modele.png"),
            68 => {
                {
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.go_to_page(0, mono_ms());
                    }
                    w.push_editor();
                }
                tool(nb_app::toolbox::ToolKind::Pen);
                draw(&app, &[(300.0, 420.0), (330.0, 380.0), (360.0, 430.0), (390.0, 380.0), (420.0, 430.0)]);
                draw(&app, &[(300.0, 450.0), (420.0, 452.0)]);
                tool(nb_app::toolbox::ToolKind::Lasso);
                draw(&app, &[(280.0, 360.0), (440.0, 360.0), (440.0, 470.0), (280.0, 470.0), (280.0, 360.0)]);
                app.global::<Ed>().invoke_action("save-sticker".into());
                app.global::<Ed>().set_pop_x(500.0);
                app.global::<Ed>().set_pop_y(80.0);
                app.global::<Ed>().invoke_action("stickers".into());
            }
            69 => save(&win, &dir, "27-autocollants.png"),
            70 => {
                app.global::<Ed>().invoke_close_popover();
                {
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.clear_selection();
                        p.ed.scroll_by(0.0, 500.0, mono_ms());
                    }
                    w.push_editor();
                }
                crate::window::image_bytes_to_ink(&win, &ink_demo_png(), None);
            }
            71 => save(&win, &dir, "28-image-en-encre.png"),
            72 => {
                tool(nb_app::toolbox::ToolKind::Laser);
                app.global::<Ed>().invoke_action("present".into());
                draw(&app, &wave(300.0, 300.0, 400.0, 20.0));
            }
            73 => {
                save(&win, &dir, "29-presentation-presentateur.png");
                let pw = win.borrow().presenter.as_ref().map(|p| p.window.as_weak());
                if let Some(pw) = pw.and_then(|w| w.upgrade()) {
                    // Deux rendus : le premier crée la texture de la page.
                    let _ = pw.window().take_snapshot();
                    let _ = pw.window().take_snapshot();
                    save_window(pw.window(), &dir, "30-presentation-ecran.png");
                }
            }
            74 => {
                app.global::<Ed>().invoke_action("present".into());
                tool(nb_app::toolbox::ToolKind::Pen);
                // Note neuve (paginée) pour le texte : zones, recherche, tableau, formule.
                win.borrow_mut().new_note(false);
            }
            75 => {
                crate::window::render_panes(&mut win.borrow_mut());
                let run = |c: EditCommand| {
                    let mut w = win.borrow_mut();
                    let r = w.pane_mut().map(|p| p.ed.apply(c, crate::window::mono_ms()));
                    w.after_edit();
                    r
                };
                tool(nb_app::toolbox::ToolKind::Text);
                for (y, t) in [(130.0, "Le texte d'une note se cherche : chaque texte trouvé est surligné."), (230.0, "Remplacer un Texte, ou tout remplacer d'un coup.")] {
                    run(EditCommand::Pointer { event: PointerEvent::single(PointerPhase::Down, PointerSample::mouse(120.0, y, 0.0)) });
                    run(EditCommand::TextInsert { text: t.into() });
                    run(EditCommand::TextEnd);
                }
                tool(nb_app::toolbox::ToolKind::Pen);
                app.global::<Ed>().set_find_query("texte".into());
                app.global::<Ed>().set_find_open(true);
                app.global::<Ed>().invoke_find("texte".into(), false, false);
                app.global::<Ed>().invoke_find_step(1);
            }
            76 => save(&win, &dir, "31-recherche.png"),
            77 => {
                app.global::<Ed>().invoke_find_close();
                app.global::<Ed>().invoke_insert_table(3, 3);
            }
            78 => {
                for (i, t) in ["Matière", "Date", "Remarques", "Chimie", "Lundi", "TP n° 2"].iter().enumerate() {
                    if i > 0 {
                        type_text(&app, "\t");
                    }
                    type_text(&app, t);
                }
            }
            79 => {
                save(&win, &dir, "32-tableau.png");
                type_text(&app, "\u{1b}");
                let latex = "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}";
                let id = {
                    let mut w = win.borrow_mut();
                    let at = w.pane().map(|p| (p.ed.viewport.size.0 * 0.5, p.ed.viewport.size.1 * 0.82));
                    let r = w.pane_mut().map(|p| p.ed.apply(EditCommand::InsertMath { latex: latex.into(), at }, crate::window::mono_ms()));
                    w.after_edit();
                    match r {
                        Some(nb_app::commands::EditReply::Created { id }) => id,
                        _ => String::new(),
                    }
                };
                let e = app.global::<Ed>();
                e.set_math_id(id.into());
                e.set_math_latex(latex.into());
                e.set_math_open(true);
            }
            80 => save(&win, &dir, "33-formule.png"),
            81 => {
                app.global::<Ed>().invoke_math_close();
                // Disposition sans pages (note neuve) : le corps s'édite en haut de la colonne.
                win.borrow_mut().new_note(false);
                crate::window::render_panes(&mut win.borrow_mut());
                {
                    let mut w = win.borrow_mut();
                    if let Some(p) = w.pane_mut() {
                        p.ed.apply(EditCommand::SetLayout { layout: 1 }, crate::window::mono_ms());
                    }
                    w.after_edit();
                }
                crate::window::render_panes(&mut win.borrow_mut());
                tool(nb_app::toolbox::ToolKind::Text);
                let at = win.borrow().pane().map(|p| p.ed.viewport.doc_to_screen(p.ed.pages[0].rect.min + nb_ink::vec2(90.0, 50.0)));
                if let Some((x, y)) = at {
                    app.global::<Ed>().invoke_canvas_pointer(0, 0, x, y, false, false);
                    app.global::<Ed>().invoke_canvas_pointer(0, 2, x, y, false, false);
                }
            }
            82 => {
                for t in ["#", " ", "Compte rendu"] {
                    type_text(&app, t);
                }
                type_text(&app, "\n");
                type_text(&app, "Le corps de la note s'écrit sur toute la largeur, au-dessus de l'encre.");
                type_text(&app, "\n");
                for t in ["-", " ", "Points clés"] {
                    type_text(&app, t);
                }
            }
            83 => save(&win, &dir, "34-corps-sans-pages.png"),
            84 => {
                type_text(&app, "\u{1b}");
                tool(nb_app::toolbox::ToolKind::Pen);
                win.borrow_mut().back_to_library();
            }
            // --- Recherche plein texte (nb-search) : extraits surlignés dans la bibliothèque.
            85 => {
                app.global::<crate::Lib>().set_query("corps".into());
                app.global::<crate::Lib>().invoke_search("corps".into());
            }
            86 => save(&win, &dir, "35-recherche-extraits.png"),
            // --- Réglages de la synchronisation (désactivée par défaut).
            87 => {
                app.global::<crate::Lib>().set_query("".into());
                app.global::<crate::Lib>().invoke_search_close();
                app.global::<Ui>().invoke_action("settings:sync".into());
            }
            88 => save(&win, &dir, "36-reglages-synchro.png"),
            // --- Cartes d'étude : paquet, cartes, séance de révision.
            89 => {
                {
                    let mut w = win.borrow_mut();
                    w.ui.close_modal();
                    w.push_ui();
                    let id = first_note.borrow().clone();
                    if !id.is_empty() {
                        w.open_note(&id, 0);
                    }
                }
                let g = app.global::<crate::Eng>();
                g.invoke_study_toggle();
                g.invoke_study_new_deck("Biologie cellulaire".into());
                for (f, b) in [("Mitochondrie", "Organite qui produit l'énergie de la cellule (ATP)."), ("Ribosome", "Assemble les protéines."), ("Noyau", "Contient l'ADN.")] {
                    g.invoke_study_add_card(f.into(), b.into());
                }
            }
            90 => save(&win, &dir, "37-cartes-paquet.png"),
            91 => {
                let g = app.global::<crate::Eng>();
                g.invoke_study_start();
                g.invoke_study_reveal();
            }
            92 => save(&win, &dir, "38-revision.png"),
            // --- Export : Markdown, RTF, texte brut (nb-ntb), images de pages (nb-render).
            93 => {
                let g = app.global::<crate::Eng>();
                g.invoke_study_end();
                g.invoke_study_toggle();
                // Images de pages par nb-render (crochet `PageRenderer` de nb-ntb), sur une note
                // paginée de la démonstration.
                {
                    let mut w = win.borrow_mut();
                    if let Some(id) = w.lib.view().notes.iter().find(|n| n.title == "Liaisons covalentes").map(|n| n.id.clone()) {
                        w.open_note(&id, 0);
                    }
                    crate::window::render_panes(&mut w);
                    if let Some(p) = w.pane_mut() {
                        let crate::window::Pane { ed, canvas, .. } = p;
                        if let Some(c) = canvas.as_mut() {
                            let opts = nb_app::formats::PageImageOptions { format: nb_app::formats::ImageFormat::Png, scale: 1.0, paper: true };
                            match nb_app::formats::export_page_images(c, ed, Some(0..1), &opts) {
                                Ok(files) => {
                                    if let Some(f) = files.first() {
                                        let _ = std::fs::write(dir.join("40-export-page-nb-render.png"), &f.bytes);
                                    }
                                }
                                Err(e) => eprintln!("export d'images : {e}"),
                            }
                        }
                    }
                }
                app.invoke_menu("export".into());
                app.global::<Ui>().set_d_text("md".into());
            }
            94 => save(&win, &dir, "39-export-formats.png"),
            95 => {
                let mut w = win.borrow_mut();
                w.ui.close_modal();
                w.push_ui();
                w.back_to_library();
            }
            // --- Audio (nb-audio, micro synthétique) : enregistrement, encre horodatée, liste,
            // frise, relecture synchronisée.
            96 => {
                let id = win.borrow_mut().new_note(false);
                if let Some(id) = id {
                    let mut w = win.borrow_mut();
                    w.lib.rename_note(&id, "Cours enregistré").ok();
                    if let Some(p) = w.pane_mut() {
                        p.ed.set_title("Cours enregistré");
                    }
                    w.push_editor();
                }
                tool(nb_app::toolbox::ToolKind::Pen);
                // Réunion : micro + son de l'ordinateur, sous-titres en direct.
                let au = app.global::<crate::Au>();
                au.invoke_set_sources(2);
                au.invoke_set_live_captions(true);
                au.invoke_record();
            }
            97 => {
                crate::window::audio_advance_clock(2_000);
                draw(&app, &wave(140.0, 220.0, 420.0, 8.0));
                crate::window::audio_advance_clock(1_500);
                draw(&app, &wave(140.0, 300.0, 380.0, 7.0));
            }
            98 => {
                crate::window::audio_advance_clock(1_500);
                app.global::<Ed>().invoke_set_color(slint::Color::from_rgb_u8(0x1d, 0x85, 0x82));
                draw(&app, &wave(140.0, 380.0, 460.0, 9.0));
            }
            99 => {
                save(&win, &dir, "41-audio-enregistrement.png");
                // Panneau pendant la capture : sources, deux vumètres, mixage.
                let au = app.global::<crate::Au>();
                au.invoke_toggle_panel();
                save(&win, &dir, "41b-audio-sources-vumetres.png");
                au.invoke_toggle_panel();
            }
            100 => {
                crate::window::audio_advance_clock(2_500);
                draw(&app, &wave(140.0, 460.0, 300.0, 6.0));
                crate::window::audio_advance_clock(1_500);
                let au = app.global::<crate::Au>();
                au.invoke_stop();
                au.invoke_toggle_panel();
            }
            101 => {
                // Lecture au milieu de l'enregistrement : l'encre écrite plus tard est atténuée.
                let au = app.global::<crate::Au>();
                au.invoke_scrub(0.45);
                au.invoke_scrub_end();
                au.invoke_toggle_play();
            }
            102 => save(&win, &dir, "42-audio-panneau-relecture.png"),
            103 => {
                let au = app.global::<crate::Au>();
                au.invoke_toggle_panel();
                au.invoke_set_replay_hidden(true);
                au.invoke_scrub(0.3);
                au.invoke_scrub_end();
            }
            104 => save(&win, &dir, "43-audio-relecture-masquee.png"),
            105 => {
                // Onglet Transcription (point d'accroche de la fonction `transcribe`).
                let au = app.global::<crate::Au>();
                au.invoke_set_replay_hidden(false);
                au.invoke_toggle_panel();
                au.set_panel_tab(1);
            }
            106 => {
                save(&win, &dir, "44-audio-transcription.png");
                // Dialogue des modèles : taille, un téléchargement en cours (avancement simulé).
                let au = app.global::<crate::Au>();
                let models = au.get_tr_models();
                for i in 0..models.row_count() {
                    if let Some(mut m) = models.row_data(i) {
                        if m.id == "base" {
                            m.state = 2;
                            m.progress = 0.42;
                            models.set_row_data(i, m);
                        }
                    }
                }
                au.set_tr_model_dialog(true);
                save(&win, &dir, "44b-modeles-transcription.png");
                au.set_tr_model_dialog(false);
                // Réglages : sources, permission du son système, langue, modèles.
                app.global::<Ui>().invoke_open_settings();
                app.global::<Ui>().set_settings_section("audio".into());
                save(&win, &dir, "44c-reglages-audio.png");
                let mut w = win.borrow_mut();
                w.ui.close_modal();
                w.push_ui();
            }
            107 => {
                // Menu de la sélection : conversions (texte, LaTeX, graphe).
                let au = app.global::<crate::Au>();
                au.set_panel_tab(0);
                au.invoke_toggle_panel();
                app.global::<Ed>().invoke_select_all();
            }
            108 => save(&win, &dir, "45-selection-conversions.png"),
            109 => {
                let au = app.global::<crate::Au>();
                au.invoke_set_replay_hidden(false);
                au.invoke_toggle_play();
                win.borrow_mut().back_to_library();
            }
            // --- Learn et IA (faux serveur local, `nb_app::learn::mock`).
            110 => {
                let id = first_note.borrow().clone();
                win.borrow_mut().open_note(&id, 0);
                crate::window::learn_start_mock(&win.borrow().lib.store);
                let ai = app.global::<crate::Ai>();
                ai.invoke_toggle_learn();
                ai.invoke_start(0);
                ai.invoke_start(4);
            }
            111 => app.global::<crate::Ai>().invoke_start(3),
            112 => {
                crate::window::learn_pump(&win);
                save(&win, &dir, "46-ia-etude.png");
            }
            113 => {
                crate::window::learn_pump(&win);
                let ai = app.global::<crate::Ai>();
                ai.invoke_quiz_start();
                ai.invoke_quiz_choose(1);
                ai.invoke_quiz_explain();
            }
            114 => {
                crate::window::learn_pump(&win);
                save(&win, &dir, "47-ia-quiz.png");
            }
            115 => {
                let ai = app.global::<crate::Ai>();
                ai.invoke_quiz_close();
                ai.invoke_toggle_chat();
                ai.invoke_chat_send("Que fait la mitochondrie ?".into());
            }
            116 => {}
            117 => {
                crate::window::learn_pump(&win);
                app.global::<crate::Ai>().invoke_chat_send("Ouvre la note sur la cellule".into());
            }
            118 => {}
            119 => {
                crate::window::learn_pump(&win);
                save(&win, &dir, "48-ia-discussion.png");
            }
            120 => {
                let ai = app.global::<crate::Ai>();
                ai.invoke_toggle_chat();
                ai.invoke_mcp_open("dowze-note://mcp-consent?request_id=0190-demo&client=Assistant%20de%20bureau&scope=notes.read%20notes.write".into());
            }
            121 => save(&win, &dir, "49-ia-consentement-mcp.png"),
            122 => {
                let ai = app.global::<crate::Ai>();
                ai.invoke_mcp_close();
                crate::window::learn_with_mock(|st| st.quota_used = 20);
                ai.invoke_toggle_learn();
                ai.invoke_start(6);
            }
            123 => {}
            124 => {
                crate::window::learn_pump(&win);
                save(&win, &dir, "50-ia-quota-epuise.png");
            }
            125 => {
                let ai = app.global::<crate::Ai>();
                ai.invoke_toggle_learn();
                crate::window::learn_with_mock(|st| st.quota_used = 4);
                ai.set_yt_url("https://www.youtube.com/watch?v=cellule".into());
                ai.set_modal("youtube".into());
                ai.invoke_yt_import("https://www.youtube.com/watch?v=cellule".into());
            }
            126 => {}
            127 => {
                crate::window::learn_pump(&win);
                save(&win, &dir, "51-ia-youtube.png");
            }
            128 => {
                app.global::<crate::Ai>().set_modal("".into());
                win.borrow_mut().back_to_library();
            }
            129 => {
                // « Partagées avec moi » : espace d'un autre compte, rempli par la synchronisation.
                use nb_app::store::StoreAccess;
                let ws = nb_app::types::new_uuid();
                let now = nb_app::now_ms();
                let notes = [(nb_app::types::new_uuid(), "Projet de groupe — biologie"), (nb_app::types::new_uuid(), "Compte rendu du club d'échecs")];
                let _ = win.borrow().lib.store.call_store(move |s| {
                    s.put_workspace(&nb_store::Workspace { id: ws, kind: nb_store::WorkspaceKind::SharedWithMe, name: "Partagées avec moi".into(), updated_at: now })?;
                    for (id, t) in notes {
                        s.put_note(&nb_store::NoteSummary::new(id, ws, t, now))?;
                    }
                    Ok::<(), nb_store::StoreError>(())
                });
                let mut w = win.borrow_mut();
                let _ = w.lib.reload();
                w.lib.select_collection(nb_app::library::Collection::from_id("shared"));
                w.push_library();
            }
            130 => save(&win, &dir, "52-partagees-avec-moi.png"),
            131 => {
                // Asset pas encore téléchargé : bloc image dont l'image manque (repère en tirets).
                use nb_app::store::StoreAccess;
                let mut w = win.borrow_mut();
                w.lib.select_collection(nb_app::library::Collection::All);
                w.push_library();
                w.new_note(false);
                if let Some(p) = w.pane_mut() {
                    p.ed.set_title("Photo du tableau (à télécharger)");
                }
                let meta = nb_model::values::AssetMeta { hash: nb_model::ids::AssetHash([7; 8]), file_name: "photo-tableau.jpg".into(), mime_type: "image/jpeg".into(), file_size: 412_000 };
                let mut target = None;
                if let Some(p) = w.pane_mut() {
                    if let Some(page) = p.ed.pages.first().map(|pg| pg.id) {
                        let props = nb_model::entities::BlockProps {
                            kind: nb_model::values::BlockKind::Image,
                            size: nb_model::values::Size::new(300.0, 204.0),
                            image: Some(nb_model::values::ImageAsset { meta: meta.clone(), pixel_size: nb_model::values::Size::new(1600.0, 1090.0) }),
                            ..Default::default()
                        };
                        p.ed.note.create_block(page, nb_model::values::Point::new(90.0, 150.0), props, None);
                        p.ed.refresh_pages();
                        p.missing = vec![meta.clone()];
                        target = Some(p.ed.note_id);
                    }
                }
                if let Some(note) = target {
                    let m = meta.clone();
                    let _ = w.lib.store.call_store(move |s| s.add_asset_refs(note, &[m]));
                }
                w.after_edit();
            }
            132 => {}
            133 => save(&win, &dir, "53-asset-manquant.png"),
            134 => {
                win.borrow_mut().back_to_library();
                app.global::<Ui>().invoke_action("settings:system".into());
            }
            135 => save(&win, &dir, "54-reglages-systeme.png"),
            136 => {
                let mut w = win.borrow_mut();
                w.ui.close_modal();
                w.push_ui();
            }
            // Calendrier (écrans 49, 50, 46 §4.4).
            137 => {
                {
                    let mut w = win.borrow_mut();
                    w.lib.select_collection(nb_app::library::Collection::All);
                    w.push_library();
                }
                crate::window::calendar_shot_seed(&win);
            }
            138 => {
                crate::window::calendar_shot_refresh();
                save(&win, &dir, "55-a-venir.png");
            }
            139 => {
                crate::window::calendar_shot_reminder(|w| {
                    let _ = w.take_snapshot();
                    save_window(w, &dir, "56-carte-rappel.png");
                });
                app.global::<crate::Cal>().set_modal("courses".into());
            }
            140 => save(&win, &dir, "57-cours-examens.png"),
            141 => app.global::<crate::Cal>().set_modal("events".into()),
            142 => save(&win, &dir, "58-mettre-a-jour-evenements.png"),
            143 => {
                app.global::<crate::Cal>().set_modal("".into());
                crate::window::calendar_shot_syllabus(&win);
            }
            144 => save(&win, &dir, "59-syllabus-relecture.png"),
            145 => {
                app.global::<crate::Cal>().invoke_act("syl-close".into(), "".into());
                app.global::<crate::Cal>().set_modal("connect".into());
            }
            146 => save(&win, &dir, "60-connecter-calendrier.png"),
            147 => {
                app.global::<crate::Cal>().set_modal("".into());
                crate::window::calendar_shot_hide_reminder();
            }
            // Abonnement (écran 43) : incitation à la limite de notes, réglages, paiement Stripe.
            148 => {
                crate::window::billing_shot_free(&win, 5);
                let _ = win.borrow_mut().new_note(false);
            }
            149 => save(&win, &dir, "61-incitation-limite-notes.png"),
            150 => {
                app.global::<crate::Bill>().set_modal("".into());
                app.global::<Ui>().invoke_action("settings:subscription".into());
            }
            151 => save(&win, &dir, "62-abonnement-gratuit.png"),
            152 => {
                {
                    let mut w = win.borrow_mut();
                    w.ui.close_modal();
                    w.push_ui();
                }
                crate::window::billing_shot_purchase(&win, 0);
            }
            153 => save(&win, &dir, "63-activation-paiement.png"),
            154 => crate::window::billing_shot_purchase(&win, 1),
            155 => save(&win, &dir, "64-bienvenue-abonnement.png"),
            156 => {
                app.global::<crate::Bill>().invoke_act("dismiss".into(), "".into());
                app.global::<Ui>().invoke_action("settings:subscription".into());
            }
            157 => save(&win, &dir, "65-abonnement-actif.png"),
            158 => {
                let mut w = win.borrow_mut();
                w.ui.close_modal();
                w.push_ui();
                // --- Reconnaissance et graphes (moteurs de démonstration, aucun modèle).
                w.new_note(false);
            }
            159 => {
                tool(nb_app::toolbox::ToolKind::Pen);
                for (x, len) in [(150.0, 90.0), (270.0, 30.0), (330.0, 70.0), (430.0, 16.0), (470.0, 80.0), (580.0, 70.0)] {
                    draw(&app, &wave(x, 260.0, len, 7.0));
                }
                select_ink(&win);
            }
            160 => app.global::<Ed>().invoke_sel_action("convert-text".into()),
            161 => save(&win, &dir, "66-convertir-texte.png"),
            162 => {
                tool(nb_app::toolbox::ToolKind::Pen);
                draw(&app, &[(200.0, 400.0), (240.0, 400.0)]);
                draw(&app, &[(220.0, 385.0), (220.0, 415.0)]);
                draw(&app, &wave(260.0, 400.0, 30.0, 6.0));
                draw(&app, &[(180.0, 430.0), (310.0, 430.0)]);
                draw(&app, &wave(235.0, 460.0, 20.0, 6.0));
                select_ink(&win);
                crate::window::recognize_shot_model_dialog(&win.borrow(), 0.42);
            }
            163 => save(&win, &dir, "67-telechargement-modele-latex.png"),
            164 => {
                crate::window::recognize_shot_close(&win.borrow());
                crate::window::recognize_demo_math();
                app.global::<Ed>().invoke_sel_action("convert-latex".into());
            }
            165 => save(&win, &dir, "68-convertir-latex.png"),
            166 => {
                app.global::<Ed>().invoke_sel_action("graph-new".into());
                let g = app.global::<crate::Rg>();
                g.set_f1("sin x".into());
                g.set_f2("x/2".into());
                g.set_pi_units(true);
                g.invoke_graph_changed();
            }
            167 => save(&win, &dir, "69-editeur-graphe.png"),
            168 => {
                app.global::<crate::Rg>().invoke_graph_place();
                app.global::<Ed>().invoke_sel_action("graph-rotate".into());
                win.borrow_mut().push_editor();
            }
            169 => save(&win, &dir, "70-graphe-pivote.png"),
            170 => {
                app.global::<Ui>().invoke_action("settings:recognition".into());
            }
            171 => save(&win, &dir, "71-reglages-reconnaissance.png"),
            172 => {
                let mut w = win.borrow_mut();
                w.ui.close_modal();
                w.push_ui();
                drop(w);
                // Points remarquables confondus : f(x) = x et g(x) = x² (origine : une ligne,
                // une étiquette).
                app.global::<Ed>().invoke_sel_action("graph-new".into());
                let g = app.global::<crate::Rg>();
                g.set_f1("x".into());
                g.set_f2("x^2".into());
                g.set_pi_units(false);
                g.invoke_graph_changed();
            }
            173 => save(&win, &dir, "69b-graphe-points-confondus.png"),
            174 => {
                app.global::<crate::Rg>().invoke_graph_close();
                // Interface en anglais (Réglages › Apparence › Langue).
                app.global::<Ui>().invoke_set_locale("en".into());
                win.borrow_mut().back_to_library();
            }
            175 => save(&win, &dir, "72-anglais-bibliotheque.png"),
            176 => {
                let id = first_note.borrow().clone();
                win.borrow_mut().open_note(&id, 0);
                app.global::<crate::Ai>().invoke_toggle_learn();
            }
            177 => save(&win, &dir, "73-anglais-editeur-etude.png"),
            178 => {
                app.global::<crate::Ai>().invoke_toggle_learn();
                app.global::<Ui>().invoke_set_locale("fr".into());
            }
            _ => {
                let _ = slint::quit_event_loop();
            }
        }
        let _ = id_of;
    });
    std::mem::forget(timer);
}
