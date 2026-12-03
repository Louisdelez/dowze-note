//! Affichage d'une page et saisie au stylet / doigt / souris.
//!
//! Couches (de bas en haut) : papier → fond importé (PDF) → images et zones
//! de texte (HTML) → encre (SVG) → calque de saisie (événements pointeur).

use crate::platform::{self, now_ms};
use crate::state::{AppState, Selection, Tool};
use dioxus::prelude::*;
use dowze_note_core::eraser::erase_at;
use dowze_note_core::geometry::Rect;
use dowze_note_core::ink::{polyline_to_svg_path, stroke_svg, streamline};
use dowze_note_core::{lasso, shapes, AudioLink, Element as El, InkKind, Point, Stroke, TextBox};
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    /// Cache SVG par trait (clé : id + empreinte rapide), évite de recalculer
    /// les contours de toute la page à chaque trait ajouté.
    static STROKE_CACHE: RefCell<HashMap<String, (u64, String)>> = RefCell::new(HashMap::new());
}

fn stroke_key(s: &Stroke) -> u64 {
    let mut h: u64 = s.points.len() as u64;
    let mix = |h: u64, v: f32| h.wrapping_mul(1_000_003) ^ (v.to_bits() as u64);
    if let (Some(a), Some(b)) = (s.points.first(), s.points.last()) {
        h = mix(mix(mix(mix(h, a.x), a.y), b.x), b.y);
    }
    h = mix(h, s.width);
    h ^ ((s.color.r as u64) << 40 | (s.color.g as u64) << 32 | (s.color.b as u64) << 24 | (s.color.a as u64) << 16)
}

fn cached_svg(s: &Stroke) -> String {
    let k = stroke_key(s);
    STROKE_CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((key, svg)) = c.get(&s.id) {
            if *key == k {
                return svg.clone();
            }
        }
        let svg = stroke_svg(s);
        if c.len() > 50_000 {
            c.clear();
        }
        c.insert(s.id.clone(), (k, svg.clone()));
        svg
    })
}

#[component]
pub fn PageView(index: usize) -> Element {
    let app = use_context::<AppState>();
    let zoom = *app.zoom.read();
    let (w, h) = match app.note.read().as_ref().and_then(|n| n.pages.get(index)) {
        Some(p) => (p.width(), p.height()),
        None => return rsx! {},
    };
    let (pw, ph) = (w * zoom, h * zoom);
    rsx! {
        div { class: "page-wrap", id: "page-{index}",
            div { class: "page", style: "width:{pw}px;height:{ph}px",
                PaperLayer { index }
                ContentLayer { index }
                InkLayer { index }
            }
            div { class: "page-num", "{index + 1}" }
        }
    }
}

#[component]
fn PaperLayer(index: usize) -> Element {
    let app = use_context::<AppState>();
    let note = app.note.read();
    let Some(n) = note.as_ref() else { return rsx! {} };
    let Some(p) = n.pages.get(index) else { return rsx! {} };
    let (w, h) = (p.width(), p.height());
    let bg = p.paper.svg_background(w, h);
    let img = p.background.as_ref().and_then(|b| n.assets.get(&b.asset)).map(|a| a.data_url());
    rsx! {
        svg { class: "layer", view_box: "0 0 {w} {h}", preserve_aspect_ratio: "none",
            g { dangerous_inner_html: "{bg}" }
        }
        if let Some(src) = img {
            img { class: "layer bg-img", src: "{src}", draggable: "false" }
        }
    }
}

#[component]
fn ContentLayer(index: usize) -> Element {
    let mut app = use_context::<AppState>();
    let zoom = *app.zoom.read();
    let tool = app.tools.read().tool;
    let note = app.note.read();
    let Some(n) = note.as_ref() else { return rsx! {} };
    let Some(p) = n.pages.get(index) else { return rsx! {} };
    let images: Vec<(String, Rect, f32, String)> = p
        .elements
        .iter()
        .filter_map(|e| match e {
            El::Image(i) => n.assets.get(&i.asset).map(|a| (i.id.clone(), i.rect, i.rotation, a.data_url())),
            _ => None,
        })
        .collect();
    let texts: Vec<TextBox> = p.elements.iter().filter_map(|e| if let El::Text(t) = e { Some(t.clone()) } else { None }).collect();
    drop(note);
    let text_mode = tool == Tool::Text;
    rsx! {
        div {
            class: if text_mode { "layer content text-mode" } else { "layer content" },
            onclick: move |e| {
                if !text_mode { return; }
                let c = e.element_coordinates();
                let (x, y) = (c.x as f32 / zoom, c.y as f32 / zoom);
                let mut tb = TextBox::new(x, (y - 12.0).max(0.0));
                tb.color = app.tools.peek().pen_color;
                tb.created = now_ms();
                if let Some(rid) = app.recorder.peek().recording_id.clone() {
                    tb.audio = Some(AudioLink { recording: rid, offset_ms: (now_ms() - app.recorder.peek().started).max(0) as u32 });
                }
                let id = tb.id.clone();
                app.current_page.set(index);
                app.edit(move |n| if let Some(p) = n.pages.get_mut(index) { p.elements.push(El::Text(tb)); });
                FOCUS.with(|f| *f.borrow_mut() = Some(id));
            },
            for (id, r, rot, src) in images {
                img {
                    key: "{id}",
                    class: "el-img",
                    src: "{src}",
                    draggable: "false",
                    style: "left:{r.x * zoom}px;top:{r.y * zoom}px;width:{r.w * zoom}px;height:{r.h * zoom}px;transform:rotate({rot}deg)",
                }
            }
            for t in texts {
                TextBoxView { key: "{t.id}", index, tb: t, zoom, editable: text_mode || tool == Tool::Hand }
            }
        }
    }
}

thread_local! {
    static FOCUS: RefCell<Option<String>> = const { RefCell::new(None) };
}

#[component]
fn TextBoxView(index: usize, tb: TextBox, zoom: f32, editable: bool) -> Element {
    let app = use_context::<AppState>();
    let r = tb.rect;
    let fs = tb.font_size * zoom;
    let weight = if tb.bold { "700" } else { "400" };
    let style = if tb.italic { "italic" } else { "normal" };
    let deco = if tb.underline { "underline" } else { "none" };
    let bg = tb.background.map(|c| c.to_hex()).unwrap_or_else(|| "transparent".into());
    let id = tb.id.clone();
    let id_blur = tb.id.clone();
    let id_mount = tb.id.clone();
    let id_fmt = tb.id.clone();
    let lines = tb.text.split('\n').count().max(1) as f32;
    let hpx = (r.h.max(lines * tb.font_size * 1.3 + 10.0)) * zoom;
    rsx! {
        div {
            class: if editable { "el-text editable" } else { "el-text" },
            style: "left:{r.x * zoom}px;top:{r.y * zoom}px;width:{r.w * zoom}px;",
            onclick: move |e| e.stop_propagation(),
            if editable {
                div { class: "text-fmt",
                    button { class: "tiny-fmt", title: "Gras", onclick: { let id = id_fmt.clone(); move |_| fmt(app, index, &id, |t| t.bold = !t.bold) }, b { "B" } }
                    button { class: "tiny-fmt", title: "Italique", onclick: { let id = id_fmt.clone(); move |_| fmt(app, index, &id, |t| t.italic = !t.italic) }, i { "I" } }
                    button { class: "tiny-fmt", title: "Souligné", onclick: { let id = id_fmt.clone(); move |_| fmt(app, index, &id, |t| t.underline = !t.underline) }, u { "U" } }
                    button { class: "tiny-fmt", title: "Plus grand", onclick: { let id = id_fmt.clone(); move |_| fmt(app, index, &id, |t| t.font_size = (t.font_size + 2.0).min(96.0)) }, "A+" }
                    button { class: "tiny-fmt", title: "Plus petit", onclick: { let id = id_fmt.clone(); move |_| fmt(app, index, &id, |t| t.font_size = (t.font_size - 2.0).max(8.0)) }, "A−" }
                    button { class: "tiny-fmt", title: "Surligner le fond", onclick: { let id = id_fmt.clone(); move |_| fmt(app, index, &id, |t| t.background = if t.background.is_some() { None } else { Some(dowze_note_core::Color::rgb(0xff, 0xf3, 0xa0)) }) }, "▆" }
                    button { class: "tiny-fmt", title: "Supprimer", onclick: { let id = id_fmt.clone(); move |_| { let id = id.clone(); app.edit(move |n| if let Some(p) = n.pages.get_mut(index) { p.remove(&[id]); }); } }, "✕" }
                }
            }
            textarea {
                class: "text-area",
                readonly: !editable,
                spellcheck: "true",
                style: "font-size:{fs}px;font-weight:{weight};font-style:{style};text-decoration:{deco};color:{tb.color.to_hex()};background:{bg};height:{hpx}px;font-family:{tb.font}",
                value: "{tb.text}",
                onmounted: move |e| {
                    let want = FOCUS.with(|f| f.borrow().as_deref() == Some(id_mount.as_str()));
                    async move {
                        if want {
                            FOCUS.with(|f| *f.borrow_mut() = None);
                            let _ = e.set_focus(true).await;
                        }
                    }
                },
                onkeydown: move |e| e.stop_propagation(),
                onfocus: move |_| { let mut a = app; a.history.write().checkpoint(&a.note.peek().as_ref().map(|n| n.pages.clone()).unwrap_or_default()); },
                oninput: move |e| {
                    let v = e.value();
                    let id = id.clone();
                    app.edit_silent(move |n| {
                        if let Some(p) = n.pages.get_mut(index) {
                            if let Some(El::Text(t)) = p.find_mut(&id) {
                                let lines = v.split('\n').count().max(1) as f32;
                                t.rect.h = (lines * t.font_size * 1.3 + 10.0).max(32.0);
                                t.text = v;
                            }
                        }
                    });
                },
                onblur: move |_| {
                    let id = id_blur.clone();
                    let empty = app.note.peek().as_ref().and_then(|n| n.pages.get(index)).and_then(|p| p.find(&id)).map(|e| matches!(e, El::Text(t) if t.text.trim().is_empty())).unwrap_or(false);
                    if empty {
                        app.edit_silent(move |n| if let Some(p) = n.pages.get_mut(index) { p.remove(&[id]); });
                    }
                },
            }
        }
    }
}

fn fmt(app: AppState, index: usize, id: &str, f: impl FnOnce(&mut TextBox)) {
    let id = id.to_string();
    app.edit(move |n| {
        if let Some(p) = n.pages.get_mut(index) {
            if let Some(El::Text(t)) = p.find_mut(&id) {
                f(t);
            }
        }
    });
}

/// Calque d'encre + saisie.
#[component]
fn InkLayer(index: usize) -> Element {
    let mut app = use_context::<AppState>();
    let zoom = *app.zoom.read();
    let ts = app.tools.read().clone();
    let pen_only = app.lib.read().settings.pen_only;
    let smoothing = app.lib.read().settings.smoothing;
    let hold_shapes = app.lib.read().settings.shape_hold_detection;
    let player = app.player.read().clone();

    // Encre validée.
    let (w, h, ink_svg) = {
        let note = app.note.read();
        let Some(p) = note.as_ref().and_then(|n| n.pages.get(index)) else { return rsx! {} };
        let mut svg = String::new();
        let replay = player.replay && player.recording.is_some();
        for e in &p.elements {
            if let El::Stroke(s) = e {
                let faded = replay
                    && s.audio.as_ref().map(|a| Some(&a.recording) == player.recording.as_ref() && a.offset_ms as f64 > player.t_ms).unwrap_or(false);
                if faded {
                    svg.push_str("<g opacity=\"0.13\">");
                    svg.push_str(&cached_svg(s));
                    svg.push_str("</g>");
                } else {
                    svg.push_str(&cached_svg(s));
                }
            }
        }
        (p.width(), p.height(), svg)
    };

    // Trait en cours, lasso, sélection, laser.
    let live = app.live.read();
    let live_here = live.page == index && !live.points.is_empty();
    let live_svg = if live_here && matches!(ts.tool, Tool::Pen | Tool::Highlighter | Tool::Shape | Tool::Tape) {
        let mut s = make_stroke(&ts, live.points.clone());
        if ts.tool == Tool::Shape {
            s.kind = ts.ink;
        }
        stroke_svg(&s)
    } else {
        String::new()
    };
    let lasso_d = if live_here && ts.tool == Tool::Lasso && live.drag_from.is_none() { polyline_to_svg_path(&live.points) } else { String::new() };
    let eraser_pos = if live_here && ts.tool == Tool::Eraser { live.points.last().copied() } else { None };
    let laser_paths: Vec<String> = live
        .laser
        .iter()
        .filter(|(p, _, _)| *p == index)
        .map(|(_, pts, _)| polyline_to_svg_path(pts))
        .chain(if live_here && ts.tool == Tool::Laser { Some(polyline_to_svg_path(&live.points)) } else { None })
        .collect();
    drop(live);
    let sel = app.selection.read().clone();
    let sel_rect = if sel.page == index && !sel.ids.is_empty() {
        app.note.read().as_ref().and_then(|n| n.pages.get(index)).and_then(|p| lasso::selection_bounds(p, &sel.ids))
    } else {
        None
    };

    let overlay_active = ts.tool.draws();
    let touch_action = if pen_only || ts.tool == Tool::Hand { "pan-x pan-y" } else { "none" };

    let coords = move |e: &PointerEvent| {
        let c = e.element_coordinates();
        (c.x as f32 / zoom, c.y as f32 / zoom)
    };

    let on_down = move |e: PointerEvent| {
        let pt = e.pointer_type();
        if pen_only && pt == "touch" && app.tools.peek().tool != Tool::Hand {
            return;
        }
        if !e.is_primary() {
            return;
        }
        let (x, y) = coords(&e);
        let pressure = if e.pressure() > 0.0 && pt == "pen" { e.pressure() } else { 0.5 };
        let tool = app.tools.peek().tool;
        app.current_page.set(index);
        let now = now_ms();
        match tool {
            Tool::Hand => {
                if toggle_tape(app, index, x, y) {
                    return;
                }
                // Saut audio : élément écrit pendant un enregistrement.
                let hit = app.note.peek().as_ref().and_then(|n| n.pages.get(index)).and_then(|p| {
                    p.elements.iter().rev().find(|e| e.audio().is_some() && e.bounds().inflate(6.0).contains(x, y)).and_then(|e| e.audio().cloned())
                });
                if let Some(link) = hit {
                    crate::ui::audio::seek_to(app, &link.recording, link.offset_ms as f64);
                }
                return;
            }
            Tool::Text => return,
            Tool::Eraser => {
                let pages = app.note.peek().as_ref().map(|n| n.pages.clone()).unwrap_or_default();
                app.history.write().checkpoint(&pages);
                let (r, m) = { let t = app.tools.peek(); (t.eraser_size, t.eraser_mode) };
                app.edit_silent(move |n| if let Some(p) = n.pages.get_mut(index) { erase_at(p, x, y, r / 2.0, m); });
            }
            Tool::Lasso => {
                let sel = app.selection.peek().clone();
                let inside = sel.page == index
                    && !sel.ids.is_empty()
                    && app.note.peek().as_ref().and_then(|n| n.pages.get(index)).and_then(|p| lasso::selection_bounds(p, &sel.ids)).map(|b| b.inflate(8.0).contains(x, y)).unwrap_or(false);
                if inside {
                    let pages = app.note.peek().as_ref().map(|n| n.pages.clone()).unwrap_or_default();
                    app.history.write().checkpoint(&pages);
                    let mut l = app.live.write();
                    l.page = index;
                    l.points = vec![Point::new(x, y)];
                    l.drag_from = Some((x, y));
                    l.pointer = e.pointer_id();
                    return;
                }
                app.selection.set(Selection::default());
            }
            _ => {}
        }
        let mut l = app.live.write();
        l.page = index;
        l.points = vec![Point { x, y, pressure, t: 0 }];
        l.started = now;
        l.last_move = now;
        l.pointer = e.pointer_id();
        l.drag_from = None;
    };

    let on_move = move |e: PointerEvent| {
        let (active, pid) = { let l = app.live.peek(); (l.page == index && !l.points.is_empty(), l.pointer) };
        if !active || pid != e.pointer_id() {
            return;
        }
        let (x, y) = coords(&e);
        let pt = e.pointer_type();
        let pressure = if e.pressure() > 0.0 && pt == "pen" { e.pressure() } else { 0.5 };
        let tool = app.tools.peek().tool;
        let now = now_ms();
        match tool {
            Tool::Eraser => {
                let prev = app.live.peek().points.last().copied().unwrap_or(Point::new(x, y));
                app.live.write().points = vec![Point::new(x, y)];
                let (r, m) = { let t = app.tools.peek(); (t.eraser_size, t.eraser_mode) };
                // Échantillonne le trajet de la gomme pour ne rien manquer entre deux événements.
                let cur = Point::new(x, y);
                let steps = ((prev.dist(&cur) / (r / 3.0).max(1.0)).ceil() as usize).clamp(1, 400);
                let samples: Vec<(f32, f32)> = (1..=steps).map(|k| { let q = prev.lerp(&cur, k as f32 / steps as f32); (q.x, q.y) }).collect();
                let path = dowze_note_core::Rect::from_points(&[prev, cur]).unwrap_or_default().inflate(r);
                let hit = app.note.peek().as_ref().and_then(|n| n.pages.get(index)).map(|p| p.strokes().any(|s| s.bounds().intersects(&path))).unwrap_or(false);
                if hit {
                    app.edit_silent(move |n| if let Some(p) = n.pages.get_mut(index) {
                        for (sx, sy) in samples { erase_at(p, sx, sy, r / 2.0, m); }
                    });
                }
            }
            Tool::Lasso if app.live.peek().drag_from.is_some() => {
                let (fx, fy) = app.live.peek().drag_from.unwrap();
                let (dx, dy) = (x - fx, y - fy);
                let sel = app.selection.peek().clone();
                app.live.write().drag_from = Some((x, y));
                if let Some(n) = app.note.write().as_mut() {
                    if let Some(p) = n.pages.get_mut(index) {
                        lasso::translate(p, &sel.ids, dx, dy);
                    }
                }
            }
            _ => {
                let mut l = app.live.write();
                let started = l.started;
                let prev = l.points.last().copied();
                let raw = Point { x, y, pressure, t: (now - started).max(0) as u32 };
                if let Some(p) = prev {
                    if p.dist(&raw) < 0.6 {
                        return;
                    }
                }
                let s = if matches!(tool, Tool::Lasso | Tool::Laser) { 0.0 } else { smoothing };
                let p = streamline(prev.as_ref(), raw, s);
                l.points.push(p);
                l.last_move = now;
                drop(l);
                // Détection « maintenir pour une forme ».
                if hold_shapes && tool == Tool::Pen {
                    spawn(async move {
                        let before = app.live.peek().points.len();
                        platform::sleep_ms(650).await;
                        let l = app.live.peek();
                        if l.page == index && l.points.len() == before && before > 6 && now_ms() - l.last_move >= 600 {
                            drop(l);
                            let pts = app.live.peek().points.clone();
                            if let Some(r) = shapes::recognize(&pts) {
                                app.live.write().points = r.points;
                                HOLD_SHAPE.with(|h| *h.borrow_mut() = Some(r.kind));
                            }
                        }
                    });
                }
            }
        }
    };

    let on_up = move |e: PointerEvent| {
        let (active, pid) = { let l = app.live.peek(); (l.page == index && !l.points.is_empty(), l.pointer) };
        if !active || pid != e.pointer_id() {
            return;
        }
        finish(app, index);
    };

    let sel_box = sel_rect.map(|r| (r.x - 6.0, r.y - 6.0, r.w + 12.0, r.h + 12.0));
    rsx! {
        svg { class: "layer ink", view_box: "0 0 {w} {h}", preserve_aspect_ratio: "none",
            g { dangerous_inner_html: "{ink_svg}" }
            if !live_svg.is_empty() {
                g { dangerous_inner_html: "{live_svg}" }
            }
            if !lasso_d.is_empty() {
                path { class: "lasso-path", d: "{lasso_d}" }
            }
            for d in laser_paths {
                path { class: "laser", d: "{d}" }
            }
            if let Some((x, y, bw, bh)) = sel_box {
                rect { class: "sel-rect", x: "{x}", y: "{y}", width: "{bw}", height: "{bh}" }
            }
            if let Some(p) = eraser_pos {
                circle { class: "eraser-cursor", cx: "{p.x}", cy: "{p.y}", r: "{ts.eraser_size / 2.0}" }
            }
        }
        if overlay_active {
            div {
                class: "layer overlay",
                style: "touch-action:{touch_action}",
                onpointerdown: on_down,
                onpointermove: on_move,
                onpointerup: on_up,
                onpointercancel: on_up,
                onpointerleave: on_up,
                oncontextmenu: move |e| e.prevent_default(),
            }
        }
    }
}

thread_local! {
    static HOLD_SHAPE: RefCell<Option<dowze_note_core::ShapeKind>> = const { RefCell::new(None) };
}

fn make_stroke(ts: &crate::state::ToolState, points: Vec<Point>) -> Stroke {
    let mut s = match ts.tool {
        Tool::Highlighter => Stroke::new(InkKind::Highlighter, ts.hl_color, ts.hl_width),
        Tool::Tape => Stroke::new(InkKind::Tape, ts.pen_color, InkKind::Tape.default_width()),
        _ => Stroke::new(ts.ink, ts.pen_color, ts.pen_width),
    };
    s.points = points;
    s.dashed = ts.dashed && !matches!(ts.tool, Tool::Highlighter | Tool::Tape);
    s
}

/// Fin d'un geste : validation du trait, de la sélection, du laser…
fn finish(mut app: AppState, index: usize) {
    let ts = app.tools.peek().clone();
    let (points, started, dragging) = {
        let mut l = app.live.write();
        let pts = std::mem::take(&mut l.points);
        let d = l.drag_from.take().is_some();
        (pts, l.started, d)
    };
    match ts.tool {
        Tool::Pen | Tool::Highlighter | Tool::Shape | Tool::Tape => {
            if points.is_empty() {
                return;
            }
            if ts.tool == Tool::Tape && dowze_note_core::geometry::polyline_length(&points) < 6.0 {
                toggle_tape(app, index, points[0].x, points[0].y);
                return;
            }
            let mut s = make_stroke(&ts, points);
            s.created = started;
            if let Some(kind) = HOLD_SHAPE.with(|h| h.borrow_mut().take()) {
                s.shape = Some(kind);
            } else if ts.tool == Tool::Shape {
                shapes::apply(&mut s);
            }
            let rec = app.recorder.peek().clone();
            if let (true, Some(rid)) = (rec.active, rec.recording_id) {
                s.audio = Some(AudioLink { recording: rid, offset_ms: (started - rec.started).max(0) as u32 });
            }
            app.edit(move |n| if let Some(p) = n.pages.get_mut(index) { p.elements.push(El::Stroke(s)); });
        }
        Tool::Lasso => {
            if dragging {
                app.schedule_save();
                return;
            }
            let ids = app.note.peek().as_ref().and_then(|n| n.pages.get(index)).map(|p| lasso::select(p, &points)).unwrap_or_default();
            app.selection.set(Selection { page: index, ids });
        }
        Tool::Laser => {
            let t = now_ms();
            app.live.write().laser.push((index, points, t));
            spawn(async move {
                platform::sleep_ms(1400).await;
                app.live.write().laser.retain(|(_, _, ts)| *ts != t);
            });
        }
        Tool::Eraser => app.schedule_save(),
        _ => {}
    }
}

/// Bascule le ruban d'étude touché (masqué ↔ révélé). Renvoie vrai si un ruban a été touché.
pub fn toggle_tape(app: AppState, index: usize, x: f32, y: f32) -> bool {
    let hit = app.note.peek().as_ref().and_then(|n| n.pages.get(index)).and_then(|p| {
        p.strokes()
            .filter(|s| s.kind == InkKind::Tape)
            .find(|s| s.points.windows(2).any(|w| dowze_note_core::geometry::dist_to_segment(x, y, &w[0], &w[1]) <= s.width / 2.0 + 4.0))
            .map(|s| s.id.clone())
    });
    match hit {
        Some(id) => {
            app.edit_silent(move |n| {
                if let Some(El::Stroke(s)) = n.pages.get_mut(index).and_then(|p| p.find_mut(&id)) {
                    s.revealed = !s.revealed;
                }
            });
            true
        }
        None => false,
    }
}
