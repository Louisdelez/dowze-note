//! `--shots <dir>`: scripted walk through the UI that saves window snapshots (PNG).
//! Used to check the desktop rendering without screen-recording permission.

use crate::{AppWindow, Dialogs, DialogKind, Editor, Library, Theme};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

fn save(app: &AppWindow, dir: &std::path::Path, name: &str) {
    match app.window().take_snapshot() {
        Ok(buf) => {
            let path = dir.join(name);
            let file = std::fs::File::create(&path).expect("create png");
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), buf.width(), buf.height());
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().expect("png header");
            w.write_image_data(buf.as_bytes()).expect("png data");
            println!("saved {}", path.display());
        }
        Err(e) => eprintln!("snapshot failed: {e:?}"),
    }
}

fn click(app: &AppWindow, x: f32, y: f32) {
    let p = LogicalPosition::new(x, y);
    let w = app.window();
    w.dispatch_event(WindowEvent::PointerMoved { position: p });
    w.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
}

fn stroke(app: &AppWindow, pts: &[(f32, f32)]) {
    let w = app.window();
    let p0 = LogicalPosition::new(pts[0].0, pts[0].1);
    w.dispatch_event(WindowEvent::PointerMoved { position: p0 });
    w.dispatch_event(WindowEvent::PointerPressed { position: p0, button: PointerEventButton::Left });
    for &(x, y) in &pts[1..] {
        w.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(x, y) });
    }
    let pn = pts[pts.len() - 1];
    w.dispatch_event(WindowEvent::PointerReleased { position: LogicalPosition::new(pn.0, pn.1), button: PointerEventButton::Left });
}

fn type_text(app: &AppWindow, s: &str) {
    for ch in s.chars() {
        let t: slint::SharedString = ch.to_string().into();
        app.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        app.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
}

fn wave(x0: f32, y0: f32, len: f32) -> Vec<(f32, f32)> {
    (0..80).map(|i| {
        let t = i as f32 / 79.0;
        (x0 + t * len, y0 + (t * 18.0).sin() * 9.0)
    }).collect()
}

pub fn start(app: &AppWindow, dir: PathBuf) {
    std::fs::create_dir_all(&dir).ok();
    let weak = app.as_weak();
    let step = Rc::new(Cell::new(0u32));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(900), move || {
        let Some(app) = weak.upgrade() else { return };
        let n = step.get();
        step.set(n + 1);
        match n {
            0 => {}
            1 => save(&app, &dir, "01-library-light.png"),
            2 => {
                // Drag the first note card onto the "Carnet d'idées" subject (DragArea → DropArea).
                let w = app.window();
                let (x0, y0, x1, y1) = (368.0f32, 176.0f32, 106.0f32, 475.0f32);
                w.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(x0, y0) });
                w.dispatch_event(WindowEvent::PointerPressed { position: LogicalPosition::new(x0, y0), button: PointerEventButton::Left });
                for i in 1..=20 {
                    let t = i as f32 / 20.0;
                    w.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t) });
                }
                w.dispatch_event(WindowEvent::PointerReleased { position: LogicalPosition::new(x1, y1), button: PointerEventButton::Left });
            }
            3 => save(&app, &dir, "01b-after-drag.png"),
            4 => {
                app.global::<Library>().set_grid_view(false);
                app.global::<Library>().invoke_sort_changed();
            }
            5 => {
                save(&app, &dir, "02-library-list.png");
                app.global::<Library>().set_grid_view(true);
                app.global::<Dialogs>().set_open(DialogKind::NewSubject);
            }
            6 => {
                type_text(&app, "Géométrie");
            }
            7 => {
                save(&app, &dir, "03-dialog-new-subject.png");
                app.global::<Dialogs>().set_open(DialogKind::None);
                app.global::<Library>().invoke_open_note(100);
            }
            8 => {
                stroke(&app, &wave(120.0, 200.0, 420.0));
                stroke(&app, &wave(120.0, 260.0, 300.0));
                app.global::<Editor>().set_active_tool(2);
                app.global::<Editor>().invoke_select_tool(2);
                stroke(&app, &[(118.0, 205.0), (330.0, 205.0), (540.0, 206.0)]);
                app.global::<Editor>().invoke_select_tool(0);
            }
            9 => save(&app, &dir, "04-editor.png"),
            10 => {
                // Pen is active: clicking it again opens the pen popover.
                click(&app, 262.0, 84.0);
            }
            11 => save(&app, &dir, "05-pen-popover.png"),
            12 => {
                app.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Escape.into() });
                click(&app, 900.0, 700.0);
                app.global::<Editor>().invoke_select_tool(4);
                app.global::<Editor>().set_active_tool(4);
            }
            13 => {
                click(&app, 160.0, 380.0);
            }
            14 => {
                click(&app, 250.0, 382.0);
                type_text(&app, "Zone de texte éditable — IME ok ?");
            }
            15 => save(&app, &dir, "06-text-box.png"),
            16 => {
                app.global::<Theme>().set_dark(true);
                app.invoke_sync_palette();
                app.global::<Editor>().set_split(true);
                app.global::<Editor>().invoke_select_tool(0);
                app.global::<Editor>().set_active_tool(0);
            }
            17 => {
                stroke(&app, &wave(820.0, 220.0, 300.0));
            }
            18 => save(&app, &dir, "07-dark-split.png"),
            19 => {
                app.global::<Editor>().set_split(false);
                app.global::<Dialogs>().set_open(DialogKind::Customise);
            }
            20 => save(&app, &dir, "08-customise.png"),
            21 => {
                app.global::<Dialogs>().set_open(DialogKind::None);
                app.set_screen(0);
            }
            22 => save(&app, &dir, "09-library-dark.png"),
            23 => {
                app.global::<Dialogs>().set_open(DialogKind::About);
            }
            24 => save(&app, &dir, "10-about.png"),
            _ => {
                let _ = slint::quit_event_loop();
            }
        }
    });
    std::mem::forget(timer);
}
