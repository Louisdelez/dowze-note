//! Graph editor (nb-app `plot`): Convert → Graph (`GraphFromSelection`), Insert → Graph, edit
//! (`GraphOf` / `UpdateGraph`), rotate (`RotateGraph`), live preview (`PreviewGraph`) — same
//! `Rg` global as the desktop (`apps/dowze-note-desktop/ui/recognize.slint`), shown in a sheet laid
//! out for phones and tablets (`ui/mobile.slint`, `GraphSheet`).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use nb_app::commands::{EditCommand, EditReply};
use nb_app::graph::nb_plot::GraphSpec;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::app::{app, App};
use crate::{MobileWindow, Rg, RgKey, RgLabel, RgPath};

thread_local! {
    /// Place proposed for a graph converted from handwriting: page, top-left corner (pt).
    static PLACE: Cell<Option<(u32, f32, f32)>> = const { Cell::new(None) };
}

fn fmt(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Opens the editor on a graph record (new, converted or existing).
pub fn open(win: &App, rec: &nb_app::graph::GraphRecord) {
    let Some(a) = win.window() else { return };
    let g = a.global::<Rg>();
    let s = &rec.spec;
    g.set_graph_id(rec.id.clone().into());
    g.set_f1(s.functions.first().map(|f| f.source.clone()).unwrap_or_default().into());
    g.set_f2(s.functions.get(1).map(|f| f.source.clone()).unwrap_or_default().into());
    g.set_x_auto(s.x_range.is_none());
    if let Some((a0, b0)) = s.x_range {
        g.set_x_min(fmt(a0).into());
        g.set_x_max(fmt(b0).into());
    }
    g.set_y_auto(s.y_range.is_none());
    if let Some((a0, b0)) = s.y_range {
        g.set_y_min(fmt(a0).into());
        g.set_y_max(fmt(b0).into());
    }
    g.set_x_label(s.x_label.clone().into());
    g.set_y_label(s.y_label.clone().into());
    g.set_pi_units(s.pi_units);
    g.set_grid(s.grid);
    g.set_key_points(s.key_points);
    g.set_graph_only(s.graph_only);
    PLACE.with(|c| c.set(rec.place));
    show(&g, rec);
    g.set_graph_open(true);
}

/// Parameters read from the editor.
pub fn spec_from(g: &Rg) -> GraphSpec {
    let mut f: Vec<String> = vec![g.get_f1().to_string()];
    if !g.get_f2().trim().is_empty() {
        f.push(g.get_f2().to_string());
    }
    let refs: Vec<&str> = f.iter().map(|s| s.as_str()).collect();
    let mut s = GraphSpec::of(&refs);
    let num = |t: slint::SharedString| t.trim().replace(',', ".").parse::<f64>().ok();
    if !g.get_x_auto() {
        if let (Some(a), Some(b)) = (num(g.get_x_min()), num(g.get_x_max())) {
            s.x_range = Some((a, b));
        }
    }
    if !g.get_y_auto() {
        if let (Some(a), Some(b)) = (num(g.get_y_min()), num(g.get_y_max())) {
            s.y_range = Some((a, b));
        }
    }
    s.x_label = g.get_x_label().to_string();
    s.y_label = g.get_y_label().to_string();
    s.pi_units = g.get_pi_units();
    s.grid = g.get_grid();
    s.key_points = g.get_key_points();
    s.graph_only = g.get_graph_only();
    s
}

fn show(g: &Rg, rec: &nb_app::graph::GraphRecord) {
    g.set_graph_w(rec.spec.width);
    g.set_graph_h(rec.spec.height);
    g.set_graph_error(if rec.spec.functions.iter().all(|f| f.source.trim().is_empty()) { String::new() } else { rec.error.clone() }.into());
    let col = |c: u32| slint::Color::from_argb_u8((c & 0xFF) as u8, (c >> 24) as u8, (c >> 16) as u8, (c >> 8) as u8);
    g.set_preview(ModelRc::new(VecModel::from(rec.preview.iter().map(|p| RgPath { commands: p.commands.clone().into(), color: col(p.color), width: p.width }).collect::<Vec<_>>())));
    g.set_labels(ModelRc::new(VecModel::from(rec.labels.iter().map(|l| RgLabel { text: l.text.clone().into(), x: l.x, y: l.y, anchor: l.anchor as i32 }).collect::<Vec<_>>())));
    g.set_keys(ModelRc::new(VecModel::from(rec.key_points.iter().take(8).map(|k| RgKey { label: k.label.clone().into(), coords: k.coords.clone().into(), color: col(k.color) }).collect::<Vec<_>>())));
}

/// Preview of the current parameters (`PreviewGraph`).
fn refresh(w: &Rc<RefCell<App>>) {
    let Some(a) = w.borrow().window() else { return };
    let g = a.global::<Rg>();
    let spec = spec_from(&g);
    if spec.functions.iter().all(|f| f.source.trim().is_empty()) {
        show(&g, &nb_app::graph::GraphRecord { spec, ..Default::default() });
        return;
    }
    let r = w.borrow_mut().pane.as_mut().map(|p| p.ed.apply(EditCommand::PreviewGraph { spec: spec.clone() }, crate::app::mono_ms()));
    match r {
        Some(EditReply::Graph(mut rec)) => {
            rec.id = g.get_graph_id().to_string();
            show(&g, &rec);
        }
        _ => show(&g, &nb_app::graph::record_of(g.get_graph_id().to_string(), &spec)),
    }
}

/// Places a new graph (`InsertGraph`) or updates the edited one (`UpdateGraph`).
fn place(w: &Rc<RefCell<App>>) {
    let Some(a) = w.borrow().window() else { return };
    let g = a.global::<Rg>();
    let spec = spec_from(&g);
    let id = g.get_graph_id().to_string();
    let r = if id.is_empty() {
        let place = PLACE.with(|c| c.take());
        w.borrow_mut().edit(EditCommand::InsertGraph { spec, page: place.map(|p| p.0), origin: place.map(|p| (p.1, p.2)) })
    } else {
        w.borrow_mut().edit(EditCommand::UpdateGraph { id, spec })
    };
    if !matches!(r, EditReply::Error { .. }) {
        g.set_graph_open(false);
        w.borrow_mut().toast("Graphe placé");
        w.borrow().sync_back();
    }
}

/// Selection-menu and Insert actions of graphs. `false` if the action is not about graphs.
pub fn action(a: &str) -> bool {
    let Some(w) = app() else { return false };
    match a {
        "convert-graph" => {
            let r = w.borrow_mut().edit(EditCommand::GraphFromSelection);
            if let EditReply::Graph(g) = r {
                open(&w.borrow(), &g);
            }
        }
        "graph-new" | "insert-graph" => {
            let mut rec = nb_app::graph::record_of(String::new(), &GraphSpec::of(&["x^2"]));
            rec.spec.functions[0].source = String::new();
            open(&w.borrow(), &rec);
        }
        "graph-edit" => {
            let r = w.borrow_mut().edit(EditCommand::GraphOf { id: None });
            if let EditReply::Graph(g) = r {
                open(&w.borrow(), &g);
            }
        }
        "graph-rotate" => {
            w.borrow_mut().edit(EditCommand::RotateGraph { clockwise: true });
        }
        _ => return false,
    }
    w.borrow().sync_back();
    true
}

/// Whether the graph sheet is open (system Back closes it).
pub fn is_open(win: &App) -> bool {
    win.window().is_some_and(|a| a.global::<Rg>().get_graph_open())
}

pub fn close(win: &App) {
    PLACE.with(|c| c.set(None));
    if let Some(a) = win.window() {
        a.global::<Rg>().set_graph_open(false);
    }
}

pub fn wire(window: &MobileWindow, win: &Rc<RefCell<App>>) {
    let g = window.global::<Rg>();
    let weak: Weak<RefCell<App>> = Rc::downgrade(win);
    g.on_graph_changed({
        let weak = weak.clone();
        move || {
            if let Some(w) = weak.upgrade() {
                refresh(&w);
            }
        }
    });
    g.on_graph_place({
        let weak = weak.clone();
        move || {
            if let Some(w) = weak.upgrade() {
                place(&w);
            }
        }
    });
    g.on_graph_close(move || {
        if let Some(w) = weak.upgrade() {
            close(&w.borrow());
            w.borrow().sync_back();
        }
    });
}
