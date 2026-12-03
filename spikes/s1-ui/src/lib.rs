//! Spike S1 — Slint chrome around a custom wgpu canvas.
//!
//! Desktop entry: `src/main.rs`. Web entry: [`wasm_start`]. Android entry: `android_main`.

pub mod canvas;
mod metrics;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod shots;

slint::include_modules!();

use canvas::{CanvasRenderer, Scene, Stroke};
use metrics::Metrics;
use slint::wgpu_30::wgpu;
use slint::{Color, ComponentHandle, Image, Model, ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use web_time::Instant;

/// Run options (desktop command line; defaults elsewhere).
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Run the automated benchmark for this many seconds, print JSON and quit.
    pub bench_secs: Option<f32>,
    /// Number of synthetic strokes added to page A (stress test).
    pub stress: usize,
    /// Start in split view.
    pub split: bool,
    /// Animate the UI (recording indicator) during the benchmark.
    pub ui_anim: bool,
    /// Quit right after the first frame has been rendered (startup measurement).
    pub exit_after_first_frame: bool,
    /// Open the editor directly.
    pub open_editor: bool,
    /// Save scripted snapshots into this directory (desktop only).
    pub shots: Option<std::path::PathBuf>,
}

// ------------------------------------------------------------------ library data

struct SubjectData {
    id: i32,
    name: String,
    emoji: String,
    color: Color,
    divider: bool,
    parent: Option<i32>,
    expanded: bool,
}

struct NoteData {
    id: i32,
    title: String,
    subject: Option<i32>,
    created: u32,  // minutes ago
    modified: u32, // minutes ago
    favorite: bool,
    opened: u32,
    thumb: Image,
}

struct LibraryState {
    subjects: Vec<SubjectData>,
    notes: Vec<NoteData>,
    next_id: i32,
}

fn rgb(hex: u32) -> Color {
    Color::from_rgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Procedural thumbnail (paper + ruling + scribbles). Generated on the CPU once per note.
fn make_thumb(seed: u32, accent: Color) -> Image {
    let (w, h) = (180u32, 220u32);
    let mut buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(w, h);
    let px = buf.make_mut_slice();
    for (i, p) in px.iter_mut().enumerate() {
        let y = (i as u32) / w;
        let x = (i as u32) % w;
        let line = y > 30 && (y - 30).is_multiple_of(14);
        let margin = x == 22;
        *p = if margin {
            slint::Rgba8Pixel { r: 236, g: 160, b: 150, a: 255 }
        } else if line {
            slint::Rgba8Pixel { r: 200, g: 218, b: 236, a: 255 }
        } else {
            slint::Rgba8Pixel { r: 253, g: 252, b: 248, a: 255 }
        };
    }
    let mut s = seed.wrapping_mul(2_654_435_761).max(1);
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s
    };
    let ink = [(30u8, 30u8, 36u8), (accent.red(), accent.green(), accent.blue())];
    for row in 0..10u32 {
        let y0 = 40 + row * 14;
        if y0 >= h - 6 {
            break;
        }
        let len = 40 + rnd() % 110;
        let (r, g, b) = ink[(row % 4 == 0) as usize];
        for x in 28..(28 + len).min(w - 4) {
            let wob = ((x as f32 * 0.45 + row as f32).sin() * 3.0) as i32;
            let y = (y0 as i32 - 4 + wob).clamp(0, h as i32 - 1) as u32;
            for dy in 0..2 {
                let idx = ((y + dy) * w + x) as usize;
                if idx < px.len() {
                    px[idx] = slint::Rgba8Pixel { r, g, b, a: 255 };
                }
            }
        }
    }
    Image::from_rgba8(buf)
}

fn fmt_ago(min: u32) -> String {
    match min {
        0..=1 => "à l'instant".into(),
        2..=59 => format!("il y a {min} min"),
        60..=1439 => format!("il y a {} h", min / 60),
        _ => format!("il y a {} j", min / 1440),
    }
}

impl LibraryState {
    fn demo() -> Self {
        let subjects = vec![
            SubjectData { id: 1, name: "Semestre 1".into(), emoji: String::new(), color: rgb(0x6a6964), divider: true, parent: None, expanded: true },
            SubjectData { id: 2, name: "Biologie".into(), emoji: "🧬".into(), color: rgb(0x2f9e44), divider: false, parent: Some(1), expanded: true },
            SubjectData { id: 3, name: "Chimie".into(), emoji: "⚗️".into(), color: rgb(0x3b6fd8), divider: false, parent: Some(1), expanded: true },
            SubjectData { id: 4, name: "Histoire".into(), emoji: "🏛️".into(), color: rgb(0xd4473f), divider: false, parent: Some(1), expanded: true },
            SubjectData { id: 5, name: "Personnel".into(), emoji: String::new(), color: rgb(0x6a6964), divider: true, parent: None, expanded: true },
            SubjectData { id: 6, name: "Carnet d'idées".into(), emoji: "💡".into(), color: rgb(0xe0a21b), divider: false, parent: Some(5), expanded: true },
            SubjectData { id: 7, name: "Réunions".into(), emoji: "📅".into(), color: rgb(0x8a4fd1), divider: false, parent: Some(5), expanded: true },
        ];
        let titles = [
            ("Biologie — chapitre 3", Some(2)),
            ("Cellule et mitose", Some(2)),
            ("Chimie — TD 2", Some(3)),
            ("Liaisons covalentes", Some(3)),
            ("Révolution française", Some(4)),
            ("Plan de dissertation", Some(4)),
            ("Idées d'appli", Some(6)),
            ("Croquis du week-end", Some(6)),
            ("Réunion d'équipe 12/11", Some(7)),
            ("Liste de courses", None),
            ("Brouillon", None),
            ("Notes de lecture", None),
        ];
        let mut notes = Vec::new();
        for (i, (t, s)) in titles.iter().enumerate() {
            let col = s
                .and_then(|id| subjects.iter().find(|x| x.id == id))
                .map(|x| x.color)
                .unwrap_or(rgb(0x1d8582));
            let i = i as u32;
            notes.push(NoteData {
                id: 100 + i as i32,
                title: (*t).into(),
                subject: *s,
                created: 6000 - i * 431,
                modified: 3 + i * i * 37,
                favorite: i % 5 == 1,
                opened: 20 - i,
                thumb: make_thumb(i + 1, col),
            });
        }
        Self { subjects, notes, next_id: 200 }
    }

    fn count(&self, sid: i32) -> i32 {
        self.notes.iter().filter(|n| n.subject == Some(sid)).count() as i32
    }

    fn subject_name(&self, sid: Option<i32>) -> String {
        sid.and_then(|id| self.subjects.iter().find(|s| s.id == id))
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "Non classée".into())
    }
}

fn refresh_library(app: &AppWindow, st: &LibraryState) {
    let lib = app.global::<Library>();
    // Sidebar rows: dividers, then their subjects (hidden when collapsed).
    let mut rows = Vec::new();
    let mut push = |s: &SubjectData, depth: i32| {
        rows.push(Subject {
            id: s.id,
            name: s.name.as_str().into(),
            emoji: s.emoji.as_str().into(),
            color: s.color,
            is_divider: s.divider,
            depth,
            count: if s.divider { 0 } else { st.count(s.id) },
            expanded: s.expanded,
        });
    };
    for s in st.subjects.iter().filter(|s| s.parent.is_none()) {
        push(s, 0);
        if s.divider && s.expanded {
            for c in st.subjects.iter().filter(|c| c.parent == Some(s.id)) {
                push(c, 1);
            }
        }
    }
    lib.set_subjects(ModelRc::new(VecModel::from(rows)));

    let sel = lib.get_selected_subject();
    let q = lib.get_query().to_lowercase();
    let mut list: Vec<&NoteData> = st
        .notes
        .iter()
        .filter(|n| match sel {
            -1 | -2 => true,
            -3 => n.opened > 10,
            -4 => n.favorite,
            -5 => n.subject.is_none(),
            id => n.subject == Some(id),
        })
        .filter(|n| q.is_empty() || n.title.to_lowercase().contains(&q))
        .collect();
    match lib.get_sort_key() {
        0 => list.sort_by_key(|n| n.title.to_lowercase()),
        1 => list.sort_by_key(|n| std::cmp::Reverse(n.modified)),
        _ => list.sort_by_key(|n| std::cmp::Reverse(n.created)),
    }
    if lib.get_sort_desc() {
        list.reverse();
    }
    let items: Vec<NoteItem> = list
        .iter()
        .map(|n| NoteItem {
            id: n.id,
            title: n.title.as_str().into(),
            subject: st.subject_name(n.subject).into(),
            modified: fmt_ago(n.modified).into(),
            thumb: n.thumb.clone(),
            favorite: n.favorite,
        })
        .collect();
    lib.set_notes(ModelRc::new(VecModel::from(items)));
    let title = match sel {
        -1 => "Toutes les notes".to_string(),
        -2 => "Accueil".into(),
        -3 => "Récentes".into(),
        -4 => "Favoris".into(),
        -5 => "Non classées".into(),
        id => st.subject_name(Some(id)),
    };
    lib.set_selected_title(title.into());
}

// ------------------------------------------------------------------ editor data

const WIDTHS_PT: [f32; 14] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 5.0, 7.5, 10.0, 15.0, 20.0, 30.0];
const WIDTH_LABELS: [&str; 14] = ["1", "1,5", "2", "2,5", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"];

/// Our own 14 × 5 palette: a neutral column then 13 hues, five lightness steps each.
fn palette() -> Vec<Color> {
    fn hsl(h: f32, s: f32, l: f32) -> Color {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let hp = h / 60.0;
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r, g, b) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        let to = |v: f32| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u8;
        Color::from_rgb_u8(to(r), to(g), to(b))
    }
    let hues = [355.0, 14.0, 30.0, 45.0, 75.0, 120.0, 160.0, 178.0, 198.0, 220.0, 250.0, 280.0, 315.0];
    let lights = [0.86, 0.72, 0.56, 0.42, 0.28];
    let greys = [255u8, 190, 128, 64, 0];
    let mut out = Vec::with_capacity(70);
    for (row, l) in lights.iter().enumerate() {
        out.push(Color::from_rgb_u8(greys[row], greys[row], greys[row]));
        for h in hues {
            out.push(hsl(h, 0.72, *l));
        }
    }
    out
}

fn color_f(c: Color, alpha: f32) -> [f32; 4] {
    [c.red() as f32 / 255.0, c.green() as f32 / 255.0, c.blue() as f32 / 255.0, alpha]
}

struct PaneTarget {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    size: (u32, u32),
}

/// Per-window editor state (the main window and every extra note window own one).
pub struct EditorState {
    scenes: [Scene; 2],
    undo: Vec<(usize, Stroke)>,
    redo: Vec<(usize, Stroke)>,
    tools: Vec<Tool>,
    presets: HashMap<i32, Vec<Preset>>,
    next_tool_id: i32,
    text_boxes: Rc<VecModel<TextBox>>,
    renderer: Option<CanvasRenderer>,
    gpu: Option<(wgpu::Device, wgpu::Queue)>,
    targets: [Option<PaneTarget>; 2],
    start: Instant,
    /// Timestamp of the earliest raw input event not yet shown on screen.
    pending_input: Option<Instant>,
    frame_start: Option<Instant>,
    pub metrics: Metrics,
    recording_since: Option<Instant>,
}

impl EditorState {
    fn new(icons: &Icons<'_>) -> Self {
        let mk = |id: i32, kind: &str, label: &str, icon: Image, color: Color, w: i32, hidden: bool| Tool {
            id,
            kind: kind.into(),
            label: label.into(),
            icon,
            hidden,
            color,
            width_index: w,
            style: 0,
        };
        let tools = vec![
            mk(1, "pen", "Stylo", icons.get_pen(), rgb(0x1c1d1f), 4, false),
            mk(2, "pencil", "Crayon", icons.get_pencil(), rgb(0x55565a), 3, false),
            mk(3, "highlighter", "Surligneur", icons.get_highlighter(), rgb(0xf2d43a), 10, false),
            mk(4, "eraser", "Gomme", icons.get_eraser(), rgb(0x999999), 8, false),
            mk(5, "text", "Texte", icons.get_text(), rgb(0x1c1d1f), 4, false),
            mk(6, "lasso", "Lasso", icons.get_lasso(), rgb(0x1c1d1f), 4, false),
            mk(7, "media", "Média", icons.get_media(), rgb(0x1c1d1f), 4, false),
            mk(8, "hand", "Main", icons.get_hand(), rgb(0x1c1d1f), 4, false),
            mk(9, "ruler", "Règle", icons.get_ruler(), rgb(0x1c1d1f), 4, true),
            mk(10, "laser", "Pointeur laser", icons.get_laser(), rgb(0xd4473f), 6, true),
            mk(11, "comment", "Commentaire", icons.get_comment(), rgb(0x1c1d1f), 4, true),
            mk(12, "zoom", "Loupe d'écriture", icons.get_zoom(), rgb(0x1c1d1f), 4, true),
        ];
        let mut presets = HashMap::new();
        let p = |hex: u32, w: i32| Preset { color: rgb(hex), width_index: w };
        presets.insert(1, vec![p(0x1c1d1f, 4), p(0x2b59c3, 5), p(0xc8352e, 5)]);
        presets.insert(2, vec![p(0x55565a, 3), p(0x8a4fd1, 4)]);
        presets.insert(3, vec![p(0xf2d43a, 10), p(0x7fd67a, 10), p(0xf59ac2, 10)]);
        presets.insert(4, vec![p(0x999999, 6), p(0x999999, 11)]);
        Self {
            scenes: [Scene { variant: 0, ..Default::default() }, Scene { variant: 1, ..Default::default() }],
            undo: Vec::new(),
            redo: Vec::new(),
            tools,
            presets,
            next_tool_id: 100,
            text_boxes: Rc::new(VecModel::default()),
            renderer: None,
            gpu: None,
            targets: [None, None],
            start: Instant::now(),
            pending_input: None,
            frame_start: None,
            metrics: Metrics::default(),
            recording_since: None,
        }
    }

    fn visible_count(&self) -> usize {
        self.tools.iter().filter(|t| !t.hidden).count()
    }

    /// Keeps hidden tools at the end of the list (the customise sheet relies on it).
    fn normalise(&mut self) {
        let (mut v, h): (Vec<Tool>, Vec<Tool>) = self.tools.drain(..).partition(|t| !t.hidden);
        v.extend(h);
        self.tools = v;
    }
}

/// Implemented by the two window types that embed an `EditorScreen`.
pub trait EditorHost: ComponentHandle + 'static {
    fn editor(&self) -> Editor<'_>;
    fn icons(&self) -> Icons<'_>;
    fn dark(&self) -> bool;
    fn pane_sizes(&self) -> [(f32, f32); 2];
    fn editor_visible(&self) -> bool;
}

macro_rules! impl_host {
    ($t:ty, $vis:expr) => {
        impl EditorHost for $t {
            fn editor(&self) -> Editor<'_> {
                self.global::<Editor>()
            }
            fn icons(&self) -> Icons<'_> {
                self.global::<Icons>()
            }
            fn dark(&self) -> bool {
                self.global::<Theme>().get_dark()
            }
            fn pane_sizes(&self) -> [(f32, f32); 2] {
                [(self.get_pane_a_w(), self.get_pane_a_h()), (self.get_pane_b_w(), self.get_pane_b_h())]
            }
            fn editor_visible(&self) -> bool {
                #[allow(clippy::redundant_closure_call)]
                ($vis)(self)
            }
        }
    };
}
impl_host!(AppWindow, |w: &AppWindow| w.get_screen() == 1);
impl_host!(NoteWindow, |_w: &NoteWindow| true);

fn push_tools<H: EditorHost>(h: &H, st: &EditorState) {
    let ed = h.editor();
    ed.set_tools(ModelRc::new(VecModel::from(st.tools.clone())));
    ed.set_visible_tool_count(st.visible_count() as i32);
    let active = (ed.get_active_tool().max(0) as usize).min(st.tools.len().saturating_sub(1));
    let tid = st.tools.get(active).map(|t| t.id).unwrap_or(0);
    let pres = st.presets.get(&tid).cloned().unwrap_or_default();
    ed.set_presets(ModelRc::new(VecModel::from(pres)));
    ed.set_can_undo(!st.undo.is_empty());
    ed.set_can_redo(!st.redo.is_empty());
}

fn with_active_tool<H: EditorHost>(h: &H, st: &mut EditorState, f: impl FnOnce(&mut Tool)) {
    let i = h.editor().get_active_tool() as usize;
    if let Some(t) = st.tools.get_mut(i) {
        f(t);
    }
    push_tools(h, st);
}

/// Wires the editor callbacks and the wgpu rendering notifier for one window.
pub fn wire_editor<H: EditorHost>(h: &H, opts: &Options, raw_input: Rc<Cell<Option<Instant>>>) -> Rc<RefCell<EditorState>> {
    let st = Rc::new(RefCell::new(EditorState::new(&h.icons())));
    {
        let mut s = st.borrow_mut();
        if opts.stress > 0 {
            s.scenes[0].add_synthetic(opts.stress, 900.0, 700.0);
        }
    }
    let ed = h.editor();
    ed.set_palette(ModelRc::new(VecModel::from(palette())));
    ed.set_width_labels(ModelRc::new(VecModel::from(
        WIDTH_LABELS.iter().map(|s| SharedString::from(*s)).collect::<Vec<_>>(),
    )));
    ed.set_widths(ModelRc::new(VecModel::from(WIDTHS_PT.to_vec())));
    ed.set_text_boxes(ModelRc::from(st.borrow().text_boxes.clone()));
    ed.set_split(opts.split);
    push_tools(h, &st.borrow());

    let weak = h.as_weak();

    // --- pointer → strokes
    {
        let (st, weak, raw_input) = (st.clone(), weak.clone(), raw_input.clone());
        ed.on_pointer(move |pane, kind, x, y| {
            let Some(h) = weak.upgrade() else { return };
            let now = Instant::now();
            let raw = raw_input.get().filter(|t| now.duration_since(*t).as_secs_f32() < 0.1).unwrap_or(now);
            let mut s = st.borrow_mut();
            s.metrics.dispatch.push(now.duration_since(raw).as_secs_f32() * 1000.0);
            if s.pending_input.is_none() {
                s.pending_input = Some(raw);
            }
            let tool = s.tools.get(h.editor().get_active_tool() as usize).cloned();
            let pane = (pane.clamp(0, 1)) as usize;
            s.scenes[pane].pointer = [x, y];
            let Some(tool) = tool else { return };
            let inking = matches!(tool.kind.as_str(), "pen" | "pencil" | "highlighter" | "laser");
            match kind {
                0 if inking => {
                    let alpha = if tool.kind == "highlighter" { 0.42 } else { 1.0 };
                    let width = WIDTHS_PT[tool.width_index.clamp(0, 13) as usize] * 1.4;
                    s.scenes[pane].current = Some(Stroke { points: vec![[x, y]], width, color: color_f(tool.color, alpha) });
                }
                0 if tool.kind == "eraser" => erase_at(&mut s, pane, x, y),
                1 if tool.kind == "eraser" => erase_at(&mut s, pane, x, y),
                1 => {
                    if let Some(c) = s.scenes[pane].current.as_mut() {
                        c.points.push([x, y]);
                    }
                }
                2 => {
                    if let Some(c) = s.scenes[pane].current.take()
                        && tool.kind != "laser"
                    {
                        s.scenes[pane].strokes.push(c.clone());
                        s.undo.push((pane, c));
                        s.redo.clear();
                    }
                    let (u, r) = (!s.undo.is_empty(), !s.redo.is_empty());
                    h.editor().set_can_undo(u);
                    h.editor().set_can_redo(r);
                }
                _ => {}
            }
            h.window().request_redraw();
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_undo(move || {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            if let Some((p, stroke)) = s.undo.pop() {
                s.scenes[p].strokes.pop();
                s.redo.push((p, stroke));
            }
            push_tools(&h, &s);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_redo(move || {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            if let Some((p, stroke)) = s.redo.pop() {
                s.scenes[p].strokes.push(stroke.clone());
                s.undo.push((p, stroke));
            }
            push_tools(&h, &s);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_clear_page(move |pane| {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            let p = pane.clamp(0, 1) as usize;
            s.scenes[p].strokes.clear();
            s.undo.retain(|(q, _)| *q != p);
            push_tools(&h, &s);
        });
    }
    // --- toolbox & style tray
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_select_tool(move |i| {
            let Some(h) = weak.upgrade() else { return };
            h.editor().set_active_tool(i);
            push_tools(&h, &st.borrow());
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_set_color(move |c| {
            let Some(h) = weak.upgrade() else { return };
            with_active_tool(&h, &mut st.borrow_mut(), |t| t.color = c);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_set_width(move |w| {
            let Some(h) = weak.upgrade() else { return };
            with_active_tool(&h, &mut st.borrow_mut(), |t| t.width_index = w);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_set_style(move |v| {
            let Some(h) = weak.upgrade() else { return };
            with_active_tool(&h, &mut st.borrow_mut(), |t| t.style = v);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_apply_preset(move |i| {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            let a = h.editor().get_active_tool() as usize;
            let Some(tid) = s.tools.get(a).map(|t| t.id) else { return };
            if let Some(p) = s.presets.get(&tid).and_then(|v| v.get(i as usize)).cloned() {
                with_active_tool(&h, &mut s, |t| {
                    t.color = p.color;
                    t.width_index = p.width_index;
                });
            }
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_add_preset(move || {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            let a = h.editor().get_active_tool() as usize;
            let Some(t) = s.tools.get(a).cloned() else { return };
            let v = s.presets.entry(t.id).or_default();
            if v.len() < 8 {
                v.push(Preset { color: t.color, width_index: t.width_index });
            }
            push_tools(&h, &s);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_remove_preset(move |i| {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            let a = h.editor().get_active_tool() as usize;
            let Some(tid) = s.tools.get(a).map(|t| t.id) else { return };
            if let Some(v) = s.presets.get_mut(&tid)
                && (i as usize) < v.len()
            {
                v.remove(i as usize);
            }
            push_tools(&h, &s);
        });
    }
    // --- customise sheet
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_move_tool(move |from, to| {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            let (from, to) = (from as usize, to as usize);
            if from >= s.tools.len() || to >= s.tools.len() {
                return;
            }
            let active_id = s.tools.get(h.editor().get_active_tool() as usize).map(|t| t.id);
            let t = s.tools.remove(from);
            s.tools.insert(to, t);
            if let Some(pos) = active_id.and_then(|id| s.tools.iter().position(|t| t.id == id)) {
                h.editor().set_active_tool(pos as i32);
            }
            push_tools(&h, &s);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_duplicate_tool(move |i| {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            let Some(mut t) = s.tools.get(i as usize).cloned() else { return };
            let old = t.id;
            t.id = s.next_tool_id;
            s.next_tool_id += 1;
            t.label = format!("{} 2", t.label).into();
            let pres = s.presets.get(&old).cloned().unwrap_or_default();
            s.presets.insert(t.id, pres);
            s.tools.insert(i as usize + 1, t);
            push_tools(&h, &s);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_set_tool_hidden(move |i, hidden| {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            let active_id = s.tools.get(h.editor().get_active_tool() as usize).map(|t| t.id);
            if let Some(t) = s.tools.get_mut(i as usize) {
                t.hidden = hidden;
            }
            if s.visible_count() == 0 {
                s.tools[i as usize].hidden = false;
            }
            s.normalise();
            let pos = active_id
                .and_then(|id| s.tools.iter().position(|t| t.id == id && !t.hidden))
                .unwrap_or(0);
            h.editor().set_active_tool(pos as i32);
            push_tools(&h, &s);
        });
    }
    // --- text boxes
    {
        let st = st.clone();
        ed.on_add_text_box(move |pane, x, y| {
            let s = st.borrow();
            s.text_boxes.push(TextBox { pane, x, y: (y - 16.0).max(0.0), w: 280.0, text: SharedString::new() });
        });
    }
    {
        let st = st.clone();
        ed.on_text_edited(move |i, text| {
            let s = st.borrow();
            if let Some(mut tb) = s.text_boxes.row_data(i as usize) {
                tb.text = text;
                s.text_boxes.set_row_data(i as usize, tb);
            }
        });
    }
    // --- recording (UI animation source)
    {
        let (st, weak) = (st.clone(), weak.clone());
        ed.on_toggle_record(move || {
            let Some(h) = weak.upgrade() else { return };
            let mut s = st.borrow_mut();
            let rec = !h.editor().get_recording();
            h.editor().set_recording(rec);
            s.recording_since = rec.then(Instant::now);
        });
    }
    {
        let (st, weak) = (st.clone(), weak.clone());
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(500), move || {
            let Some(h) = weak.upgrade() else { return };
            let s = st.borrow();
            if let Some(t) = s.recording_since {
                let secs = t.elapsed().as_secs();
                h.editor().set_rec_time(format!("{:02}:{:02}", secs / 60, secs % 60).into());
            }
            h.editor().set_stats(s.metrics.overlay(s.scenes[0].segment_count() + s.scenes[1].segment_count()).into());
        });
        std::mem::forget(timer); // lives as long as the window (spike)
    }
    install_renderer(h, st.clone());
    st
}

fn erase_at(s: &mut EditorState, pane: usize, x: f32, y: f32) {
    let r2 = 12.0f32 * 12.0;
    s.scenes[pane]
        .strokes
        .retain(|st| !st.points.iter().any(|p| (p[0] - x).powi(2) + (p[1] - y).powi(2) < r2));
}

fn install_renderer<H: EditorHost>(h: &H, st: Rc<RefCell<EditorState>>) {
    let weak = h.as_weak();
    let res = h.window().set_rendering_notifier(move |state, api| {
        let Some(h) = weak.upgrade() else { return };
        match (state, api) {
            (slint::RenderingState::RenderingSetup, slint::GraphicsAPI::WGPU30 { device, queue, .. }) => {
                let mut s = st.borrow_mut();
                let info = device.adapter_info();
                log_line(&format!("wgpu adapter: {} ({:?}, {:?})", info.name, info.backend, info.device_type));
                s.renderer = Some(CanvasRenderer::new(device, wgpu::TextureFormat::Rgba8Unorm));
                s.gpu = Some((device.clone(), queue.clone()));
            }
            (slint::RenderingState::BeforeRendering, _) => {
                let mut s = st.borrow_mut();
                let t0 = Instant::now();
                s.frame_start = Some(t0);
                if !h.editor_visible() {
                    return;
                }
                let scale = h.window().scale_factor();
                let sizes = h.pane_sizes();
                let dark = h.dark();
                let time = s.start.elapsed().as_secs_f32();
                let Some((device, queue)) = s.gpu.clone() else { return };
                let mut renderer = s.renderer.take();
                for (pane, (w, ht)) in sizes.iter().enumerate() {
                    let px = ((w * scale).round() as u32, (ht * scale).round() as u32);
                    if px.0 < 2 || px.1 < 2 {
                        continue;
                    }
                    let recreate = s.targets[pane].as_ref().is_none_or(|t| t.size != px);
                    if recreate {
                        let texture = CanvasRenderer::create_target(&device, px.0, px.1);
                        let view = texture.create_view(&Default::default());
                        if let Ok(img) = Image::try_from(texture.clone()) {
                            if pane == 0 {
                                h.editor().set_page_a(img);
                            } else {
                                h.editor().set_page_b(img);
                            }
                        }
                        s.targets[pane] = Some(PaneTarget { texture, view, size: px });
                    }
                    if let (Some(r), Some(t)) = (renderer.as_mut(), s.targets[pane].as_ref()) {
                        let _ = &t.texture;
                        r.render(&device, &queue, &t.view, px, scale, time, dark, &s.scenes[pane]);
                    }
                }
                s.renderer = renderer;
                let dt = t0.elapsed().as_secs_f32() * 1000.0;
                s.metrics.canvas.push(dt);
            }
            (slint::RenderingState::AfterRendering, _) => {
                let mut s = st.borrow_mut();
                let now = Instant::now();
                if let Some(t0) = s.frame_start.take() {
                    s.metrics.frame_cpu.push(now.duration_since(t0).as_secs_f32() * 1000.0);
                }
                if s.metrics.frame(now) {
                    after_first_frame();
                }
                if let Some(t) = s.pending_input.take() {
                    s.metrics.latency.push(now.duration_since(t).as_secs_f32() * 1000.0);
                }
                if h.editor_visible() {
                    // Continuous animation of the page (and of the UI when recording).
                    h.window().request_redraw();
                }
            }
            _ => {}
        }
    });
    if let Err(e) = res {
        eprintln!("rendering notifier unavailable: {e:?}");
    }
}

// ------------------------------------------------------------------ app

/// Extra note windows (multi-window test) and their editor states.
type ExtraWindows = Rc<RefCell<Vec<(NoteWindow, Rc<RefCell<EditorState>>)>>>;

struct App {
    main: AppWindow,
    lib: Rc<RefCell<LibraryState>>,
    editor: Rc<RefCell<EditorState>>,
    extra: ExtraWindows,
    raw_input: Rc<Cell<Option<Instant>>>,
}

fn open_note_window(extra: &ExtraWindows, title: &str) {
    let Ok(w) = NoteWindow::new() else { return };
    w.global::<Editor>().set_title_a(title.into());
    let raw = Rc::new(Cell::new(None));
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    hook_raw_input(&w, raw.clone());
    let st = wire_editor(&w, &Options::default(), raw);
    let _ = w.show();
    extra.borrow_mut().push((w, st));
}

#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
fn hook_raw_input<C: ComponentHandle>(c: &C, raw: Rc<Cell<Option<Instant>>>) {
    use slint::winit_030::{EventResult, WinitWindowAccessor, winit};
    c.window().on_winit_window_event(move |_w, ev| {
        if matches!(ev, winit::event::WindowEvent::CursorMoved { .. } | winit::event::WindowEvent::MouseInput { .. } | winit::event::WindowEvent::Touch(_)) {
            raw.set(Some(Instant::now()));
        }
        EventResult::Propagate
    });
}

fn build(opts: &Options) -> Result<App, slint::PlatformError> {
    let main = AppWindow::new()?;
    let lib = Rc::new(RefCell::new(LibraryState::demo()));
    let raw_input = Rc::new(Cell::new(None));
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    hook_raw_input(&main, raw_input.clone());
    let editor = wire_editor(&main, opts, raw_input.clone());
    let extra: ExtraWindows = Rc::default();
    refresh_library(&main, &lib.borrow());

    let l = main.global::<Library>();
    let weak = main.as_weak();
    macro_rules! cb {
        ($method:ident, |$h:ident, $st:ident $(, $arg:ident)*| $body:block) => {{
            let (weak, lib) = (weak.clone(), lib.clone());
            l.$method(move |$($arg),*| {
                let Some($h) = weak.upgrade() else { return };
                #[allow(unused_mut)]
                let mut $st = lib.borrow_mut();
                $body
                refresh_library(&$h, &$st);
            });
        }};
    }
    cb!(on_search_changed, |h, st, _q| {});
    cb!(on_sort_changed, |h, st| {});
    cb!(on_select_subject, |h, st, id| { h.global::<Library>().set_selected_subject(id); });
    cb!(on_toggle_subject, |h, st, id| {
        if let Some(s) = st.subjects.iter_mut().find(|s| s.id == id) {
            s.expanded = !s.expanded;
        }
    });
    cb!(on_note_dropped, |h, st, note, subject| {
        if let Some(n) = st.notes.iter_mut().find(|n| n.id == note) {
            n.subject = Some(subject);
            n.modified = 0;
        }
    });
    cb!(on_delete_note, |h, st, id| { st.notes.retain(|n| n.id != id); });
    cb!(on_favorite_note, |h, st, id| {
        if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
            n.favorite = !n.favorite;
        }
    });
    cb!(on_rename_note, |h, st, id, title| {
        if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
            n.title = title.to_string();
        }
    });
    cb!(on_duplicate_note, |h, st, id| {
        if let Some(i) = st.notes.iter().position(|n| n.id == id) {
            let nid = st.next_id;
            st.next_id += 1;
            let src = &st.notes[i];
            let copy = NoteData {
                id: nid,
                title: format!("{} (copie)", src.title),
                subject: src.subject,
                created: 0,
                modified: 0,
                favorite: false,
                opened: 0,
                thumb: src.thumb.clone(),
            };
            st.notes.insert(i + 1, copy);
        }
    });
    cb!(on_add_subject, |h, st, name, emoji, color, divider| {
        let id = st.next_id;
        st.next_id += 1;
        let parent = if divider { None } else { st.subjects.iter().filter(|s| s.divider).map(|s| s.id).next() };
        st.subjects.push(SubjectData {
            id,
            name: name.to_string(),
            emoji: emoji.to_string(),
            color,
            divider,
            parent,
            expanded: true,
        });
    });
    let open_in_editor = {
        let weak = weak.clone();
        move |title: String| {
            let Some(h) = weak.upgrade() else { return };
            h.global::<Editor>().set_title_a(title.into());
            h.set_screen(1);
            h.window().request_redraw();
        }
    };
    {
        let (lib, open) = (lib.clone(), open_in_editor.clone());
        l.on_open_note(move |id| {
            let title = lib.borrow().notes.iter().find(|n| n.id == id).map(|n| n.title.clone());
            if let Some(t) = title {
                open(t);
            }
        });
    }
    for (record, which) in [(false, 0), (true, 1)] {
        let (lib, weak, open) = (lib.clone(), weak.clone(), open_in_editor.clone());
        let f = move || {
            let Some(h) = weak.upgrade() else { return };
            let title = {
                let mut st = lib.borrow_mut();
                let id = st.next_id;
                st.next_id += 1;
                let sel = h.global::<Library>().get_selected_subject();
                let title = if record { "Enregistrement sans titre".to_string() } else { "Note sans titre".to_string() };
                st.notes.push(NoteData {
                    id,
                    title: title.clone(),
                    subject: (sel >= 0).then_some(sel),
                    created: 0,
                    modified: 0,
                    favorite: false,
                    opened: 0,
                    thumb: make_thumb(id as u32, rgb(0x1d8582)),
                });
                refresh_library(&h, &st);
                title
            };
            open(title);
            if record && !h.global::<Editor>().get_recording() {
                h.global::<Editor>().invoke_toggle_record();
            }
        };
        if which == 0 {
            l.on_new_note(f);
        } else {
            l.on_record_note(f);
        }
    }
    {
        let (lib, extra) = (lib.clone(), extra.clone());
        l.on_open_in_window(move |id| {
            let title = lib.borrow().notes.iter().find(|n| n.id == id).map(|n| n.title.clone()).unwrap_or_default();
            open_note_window(&extra, &title);
        });
    }
    l.on_note_transfer(|id| slint::DataTransfer::from(SharedString::from(format!("dowze-note-note:{id}"))));
    l.on_transfer_note_id(|dt| {
        dt.plain_text()
            .ok()
            .and_then(|t| t.strip_prefix("dowze-note-note:").and_then(|n| n.parse().ok()))
            .unwrap_or(-1)
    });
    {
        let extra = extra.clone();
        let weak = weak.clone();
        main.on_new_window(move || {
            let title = weak.upgrade().map(|h| h.global::<Editor>().get_title_a().to_string()).unwrap_or_default();
            open_note_window(&extra, &title);
        });
    }
    {
        let weak = weak.clone();
        main.global::<Editor>().on_back(move || {
            if let Some(h) = weak.upgrade() {
                h.set_screen(0);
            }
        });
    }
    if opts.open_editor || opts.bench_secs.is_some() {
        main.set_screen(1);
    }
    if opts.ui_anim {
        main.global::<Editor>().invoke_toggle_record();
    }
    Ok(App { main, lib, editor, extra, raw_input })
}

/// Builds and runs the app until the last window closes.
pub fn run(opts: Options) -> Result<(), slint::PlatformError> {
    T_MAIN.with(|t| t.set(Some(Instant::now())));
    EXIT_AFTER_FIRST.with(|e| e.set(opts.exit_after_first_frame));
    // Desktop/web: winit backend, chrome renderer drawing through wgpu 30
    // (`DOWZE_NOTE_RENDERER=skia-wgpu|femtovg-wgpu`). Android: `slint::android::init`
    // already installed the android-activity backend (Skia on wgpu 30).
    #[cfg(not(target_os = "android"))]
    {
        let default = if cfg!(target_arch = "wasm32") { "femtovg-wgpu" } else { "skia-wgpu" };
        let name = std::env::var("DOWZE_NOTE_RENDERER").unwrap_or_else(|_| default.into());
        slint::BackendSelector::new()
            .require_wgpu_30(slint::wgpu_30::WGPUConfiguration::default())
            .backend_name("winit".into())
            .renderer_name(name)
            .select()?;
    }
    let app = build(&opts)?;
    let _keep = (&app.lib, &app.extra);

    if let Some(secs) = opts.bench_secs {
        start_bench(&app, secs);
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    if let Some(dir) = opts.shots.clone() {
        shots::start(&app.main, dir);
    }
    let result = app.main.run();
    // Release GPU resources while the event loop and its thread-locals are still alive
    // (dropping wgpu objects during TLS teardown panics on macOS).
    release_gpu(&app.main, &app.editor);
    for (w, st) in app.extra.borrow().iter() {
        release_gpu(w, st);
    }
    result
}

fn release_gpu<H: EditorHost>(h: &H, st: &Rc<RefCell<EditorState>>) {
    h.editor().set_page_a(Image::default());
    h.editor().set_page_b(Image::default());
    let _ = h.window().hide();
    let mut s = st.borrow_mut();
    s.targets = [None, None];
    s.renderer = None;
    s.gpu = None;
}

thread_local! {
    static T_MAIN: Cell<Option<Instant>> = const { Cell::new(None) };
    static EXIT_AFTER_FIRST: Cell<bool> = const { Cell::new(false) };
}

/// Called after every frame of the main window: reports startup time once.
fn after_first_frame() {
    let ms = T_MAIN.with(|t| t.get()).map(|t| t.elapsed().as_secs_f32() * 1000.0).unwrap_or(-1.0);
    println!("{{\"startup_first_frame_ms\": {ms:.1}}}");
    if EXIT_AFTER_FIRST.with(|e| e.get()) {
        let _ = slint::quit_event_loop();
    }
}

/// Automated benchmark: injects synthetic pointer events through Slint's normal event
/// dispatch (as a winit event would be), draws a spiral, and reports timings as JSON.
fn start_bench(app: &App, secs: f32) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let weak = app.main.as_weak();
    let ed = app.editor.clone();
    let raw = app.raw_input.clone();
    let t0 = Instant::now();
    let step = Cell::new(0u32);
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(4), move || {
        let Some(h) = weak.upgrade() else { return };
        let el = t0.elapsed().as_secs_f32();
        if el < 0.5 {
            return; // let the window settle
        }
        let n = step.get();
        if n == u32::MAX {
            return;
        }
        step.set(n + 1);
        if n == 0 {
            ed.borrow_mut().metrics.reset();
        }
        let (w, hgt) = (h.get_pane_a_w(), h.get_pane_a_h());
        let top = 52.0;
        let a = n as f32 * 0.05;
        let r = 40.0 + (n % 400) as f32 * 0.6;
        let pos = slint::LogicalPosition::new(w * 0.5 + a.cos() * r.min(w * 0.4), top + hgt * 0.55 + a.sin() * r.min(hgt * 0.4));
        raw.set(Some(Instant::now()));
        let win = h.window();
        if n.is_multiple_of(400) {
            if n > 0 {
                win.dispatch_event(WindowEvent::PointerReleased { position: pos, button: PointerEventButton::Left });
            }
            win.dispatch_event(WindowEvent::PointerPressed { position: pos, button: PointerEventButton::Left });
        } else {
            win.dispatch_event(WindowEvent::PointerMoved { position: pos });
        }
        if el > secs + 0.5 && step.get() != u32::MAX {
            step.set(u32::MAX);
            win.dispatch_event(WindowEvent::PointerReleased { position: pos, button: PointerEventButton::Left });
            let s = ed.borrow();
            println!("{}", s.metrics.json(s.scenes[0].segment_count() + s.scenes[1].segment_count(), h.window().scale_factor()));
            let _ = slint::quit_event_loop();
        }
    });
    std::mem::forget(timer);
}

// ------------------------------------------------------------------ platform entry points

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn wasm_start() {
    console_error_panic_hook::set_once();
    let opts = Options::default();
    if let Err(e) = run(opts) {
        log_line(&format!("Dowze Note S1 failed: {e:?}"));
    }
}

fn log_line(msg: &str) {
    #[cfg(target_arch = "wasm32")]
    web_sys_log(msg);
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{msg}");
}

#[cfg(target_arch = "wasm32")]
fn web_sys_log(msg: &str) {
    #[wasm_bindgen::prelude::wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn log(s: &str);
    }
    log(msg);
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Slint Android init failed");
    if let Err(e) = run(Options::default()) {
        eprintln!("Dowze Note S1 failed: {e:?}");
    }
}

/// Builds the main window on whatever Slint platform is active (used by the
/// accessibility test with Slint's testing backend; no wgpu).
#[doc(hidden)]
pub fn build_main_for_tests() -> Result<AppWindow, slint::PlatformError> {
    Ok(build(&Options::default())?.main)
}
