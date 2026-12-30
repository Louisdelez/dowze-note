//! Dowze Note's Android window: links the shared Slint UI (desktop `.slint` screens in a mobile
//! window) to the `nb-app` controllers, renders the page with `nb-render` into a wgpu texture
//! shared with Slint, and feeds raw stylus samples to the editor.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::{Rc, Weak};

use nb_app::canvas::CanvasView;
use nb_app::commands::{EditCommand, EditReply};
use nb_app::library::{Collection, RowKind, SidebarRow};
use nb_app::pdf::PdfService;
use nb_app::prefs::{NotesView, SortBy};
use nb_app::store::{LibraryStore, NoteStore, StoreEvent};
use nb_app::toolbox::{EraserMode, SelectMode, ShapeKind, ToolKind, Toolbox};
use nb_app::types::{uuid_of, Color, Layout, PointerEvent, PointerKind, PointerPhase, PointerSample};
use nb_app::ui_state::{Popover, UiState};
use nb_app::{EditorController, LibraryController};
use nb_ink::touch::TouchRole;
use nb_store::server::{StoreClient, StoreServer};
use slint::wgpu_30::wgpu;
use slint::{ComponentHandle, Image, Model, ModelRc, SharedString, VecModel};

use crate::{Droid, Ed, Icons, LangItem, Lib, MobileWindow, Ui};

thread_local! {
    static SERVER: RefCell<Option<StoreServer>> = const { RefCell::new(None) };
    pub(crate) static APP: RefCell<Option<Rc<RefCell<App>>>> = const { RefCell::new(None) };
    static T0: std::time::Instant = std::time::Instant::now();
}

/// Monotonic ms of the shell.
pub fn mono_ms() -> f64 {
    T0.with(|t| t.elapsed().as_secs_f64() * 1000.0)
}

static MSAA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(4);

/// Sample count of the canvas (1 = no multisampling).
pub fn set_msaa(n: u32) {
    MSAA.store(n.max(1), std::sync::atomic::Ordering::Relaxed);
}

pub fn client() -> StoreClient {
    SERVER.with(|x| x.borrow().as_ref().expect("serveur de stockage").client())
}

pub fn app() -> Option<Rc<RefCell<App>>> {
    APP.with(|a| a.borrow().clone())
}

pub(crate) fn hex_of(c: slint::Color) -> Color {
    Color::rgb(c.red(), c.green(), c.blue())
}

pub(crate) fn slint_color(c: Color) -> slint::Color {
    slint::Color::from_argb_u8(c.a(), c.r(), c.g(), c.b())
}

pub(crate) fn decode_png(bytes: &[u8]) -> Option<Image> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    let mut px = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(info.width, info.height);
    let out = px.make_mut_bytes();
    match info.color_type {
        png::ColorType::Rgba => out.copy_from_slice(&buf[..out.len()]),
        png::ColorType::Rgb => {
            for (o, i) in out.chunks_exact_mut(4).zip(buf.chunks_exact(3)) {
                o.copy_from_slice(&[i[0], i[1], i[2], 255]);
            }
        }
        _ => return None,
    }
    Some(Image::from_rgba8(px))
}

const WIDTH_LABELS: [&str; 14] = ["1", "1,5", "2", "2,5", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"];

fn tool_icon(icons: &Icons, k: ToolKind) -> Image {
    match k {
        ToolKind::Pen | ToolKind::Calligraphy => icons.get_pen(),
        ToolKind::Pencil => icons.get_pencil(),
        ToolKind::Highlighter => icons.get_highlighter(),
        ToolKind::Eraser => icons.get_eraser(),
        ToolKind::Lasso => icons.get_lasso(),
        ToolKind::Shapes => icons.get_shapes(),
        ToolKind::Text => icons.get_text(),
        ToolKind::Insert => icons.get_media(),
        ToolKind::Hand => icons.get_hand(),
        ToolKind::ZoomView => icons.get_zoom(),
        ToolKind::Tape | ToolKind::Ruler => icons.get_ruler(),
        ToolKind::Laser => icons.get_laser(),
        ToolKind::Comment => icons.get_comment(),
        ToolKind::Record => icons.get_mic(),
    }
}

fn kind_str(k: ToolKind) -> &'static str {
    match k {
        ToolKind::Pen => "pen",
        ToolKind::Pencil => "pencil",
        ToolKind::Highlighter => "highlighter",
        ToolKind::Calligraphy => "calligraphy",
        ToolKind::Eraser => "eraser",
        ToolKind::Lasso => "lasso",
        ToolKind::Shapes => "shapes",
        ToolKind::Text => "text",
        ToolKind::Insert => "insert",
        ToolKind::Hand => "hand",
        ToolKind::ZoomView => "zoom",
        ToolKind::Tape => "tape",
        ToolKind::Ruler => "ruler",
        ToolKind::Laser => "laser",
        ToolKind::Comment => "comment",
        ToolKind::Record => "record",
    }
}

fn paper_index(p: nb_app::types::PaperKind) -> i32 {
    nb_app::types::PaperKind::ALL.iter().position(|x| *x == p).unwrap_or(1) as i32
}

#[derive(Default)]
struct ShownModels {
    tools: Option<Vec<crate::ToolItem>>,
    presets: Option<Vec<crate::PresetItem>>,
    pages: Option<Vec<crate::PageItem>>,
    colors: Option<Vec<slint::Color>>,
    custom: Option<(Vec<crate::CustomRow>, Vec<crate::CustomRow>)>,
}

/// Sets a model only when its content differs from the last one shown.
fn set_if_changed<T: Clone + PartialEq + 'static>(last: &mut Option<Vec<T>>, new: Vec<T>, set: impl FnOnce(ModelRc<T>)) {
    if last.as_ref() != Some(&new) {
        set(ModelRc::new(VecModel::from(new.clone())));
        *last = Some(new);
    }
}

/// The open note.
pub struct Pane {
    pub ed: EditorController,
    pub canvas: Option<CanvasView>,
    pub target: Option<(wgpu::Texture, wgpu::TextureView, (u32, u32))>,
}

/// Input → frame latency (ms): event time of the newest input sample to the end of the frame
/// that drew it (`AfterRendering`), on the device clock.
#[derive(Default)]
pub struct Latency {
    pub pending_event_ns: Option<i64>,
    pub samples: Vec<f64>,
}

impl Latency {
    pub fn summary(&self) -> String {
        if self.samples.is_empty() {
            return "Entrée → image : pas encore de mesure (écrire sur une page).".into();
        }
        let mut v = self.samples.clone();
        v.sort_by(f64::total_cmp);
        let p = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
        format!("Entrée → image soumise : p50 {:.1} ms, p95 {:.1} ms ({} images)", p(0.5), p(0.95), v.len())
    }
}

pub struct App {
    pub win: slint::Weak<MobileWindow>,
    pub lib: LibraryController<StoreClient>,
    pub ui: UiState,
    pub pane: Option<Pane>,
    pub pdf: PdfService,
    pub text: Rc<nb_app::text::TextService>,
    pub gpu: Option<(wgpu::Device, wgpu::Queue)>,
    thumbs: HashMap<String, Image>,
    pub toast_until: f64,
    pub temp_eraser: Option<u32>,
    pub latency: Latency,
    pub cache_dir: PathBuf,
    pub data_dir: PathBuf,
    /// Finger scroll in progress (pen-only mode): last position.
    pub nav: Option<(f32, f32)>,
    pub frames: u64,
    /// Text of the hidden soft-keyboard field already applied to the canvas.
    pub ime_prev: String,
    /// Last models pushed to the editor: a model is replaced only when its content changes —
    /// replacing it recreates the repeated elements (toolbox cells…) and a press in progress on
    /// one of them is lost.
    shown: ShownModels,
    ime_field: String,
}

impl App {
    pub fn window(&self) -> Option<MobileWindow> {
        self.win.upgrade()
    }

    fn toolbox(&self) -> Toolbox {
        self.lib.prefs.toolbox.as_deref().and_then(Toolbox::from_json).unwrap_or_else(|| Toolbox::new(&nb_ink::InkConstants::default()))
    }

    pub fn save_toolbox(&mut self) {
        let Some(tb) = self.pane.as_ref().map(|p| p.ed.toolbox.clone()) else { return };
        let json = tb.to_json();
        if self.lib.prefs.toolbox.as_deref() != Some(json.as_str()) {
            self.lib.prefs.toolbox = Some(json);
            self.lib.save_prefs();
        }
    }

    pub fn toast(&mut self, msg: &str) {
        self.toast_until = mono_ms() + 2800.0;
        if let Some(a) = self.window() {
            a.global::<Ui>().set_toast(msg.into());
        }
    }

    pub fn error(&mut self, title: &str, msg: &str) {
        if let Some(a) = self.window() {
            let d = a.global::<Droid>();
            d.set_sheet_title(title.into());
            d.set_sheet_text(msg.into());
            d.set_sheet("error".into());
        }
        self.sync_back();
    }

    pub fn request_redraw(&self) {
        if let Some(a) = self.window() {
            a.window().request_redraw();
        }
    }

    // ---------------------------------------------------------------- notes

    pub fn open_note(&mut self, id: &str) {
        let Some(u) = uuid_of(id) else { return };
        if let Some(m) = crate::audio::change_blocked() {
            self.toast(&m);
            return;
        }
        if let Some(old) = self.pane.take() {
            self.close_pane(old);
        }
        let site = NoteStore::allocate_site(&self.lib.store);
        let note = match NoteStore::open_note(&self.lib.store, u, site) {
            Ok(n) => n,
            Err(e) => return self.error("Ouverture impossible", &e.to_string()),
        };
        let p = &self.lib.prefs;
        let mut ed = EditorController::new(note, self.toolbox(), p.default_paper, p.default_page_size);
        ed.shape_detection = p.shape_detection;
        ed.prediction = p.prediction;
        ed.draw_with_mouse = true;
        let summary_title = self.lib.view().notes.iter().find(|c| c.id == id).map(|c| c.title.clone());
        if ed.title().is_empty() {
            if let Some(t) = summary_title {
                ed.set_title(&t);
            }
        }
        ed.flush(&self.lib.store);
        self.pdf.load_note_assets(ed.note.state(), &self.lib.store);
        ed.text_service = Some(self.text.clone());
        ed.text_keys_apple = false;
        self.pane = Some(Pane { ed, canvas: None, target: None });
        self.lib.touch_opened(id);
        if let Some(a) = self.window() {
            a.global::<Ui>().set_screen(1);
            a.global::<Ed>().set_split(false);
        }
        self.sync_back();
        self.push_editor();
        self.request_redraw();
    }

    fn close_pane(&mut self, mut p: Pane) {
        p.ed.flush(&self.lib.store);
        let id = nb_app::types::id_of(p.ed.note_id);
        if let Some(c) = p.canvas.as_mut() {
            if let Some(png) = c.thumbnail_png(&p.ed) {
                let _ = self.lib.store.put_thumbnail(p.ed.note_id, png, p.ed.note.site(), 0);
                self.thumbs.remove(&id);
            }
        }
        let _ = NoteStore::compact(&self.lib.store, p.ed.note_id, &p.ed.note, nb_app::now_ms());
        self.lib.note_edited(&id, &p.ed.title(), p.ed.pages.len() as u32);
    }

    pub fn back_to_library(&mut self) {
        if let Some(m) = crate::audio::change_blocked() {
            self.toast(&m);
            return;
        }
        if let Some(p) = self.pane.take() {
            self.close_pane(p);
        }
        self.ui.close_popovers();
        if let Some(a) = self.window() {
            a.global::<Ui>().set_screen(0);
        }
        self.push_all();
    }

    pub fn new_note(&mut self, whiteboard: bool) -> Option<String> {
        match self.lib.create_note(None) {
            Ok(id) => {
                self.open_note(&id);
                if whiteboard {
                    if let Some(p) = self.pane.as_mut() {
                        p.ed.set_layout(Layout::Whiteboard);
                    }
                    self.after_edit();
                }
                Some(id)
            }
            Err(e) => {
                self.error("Création impossible", &e.to_string());
                None
            }
        }
    }

    /// After a content change: journal, thumbnail, views.
    pub fn after_edit(&mut self) {
        let store = &self.lib.store;
        if let Some(p) = self.pane.as_mut() {
            p.ed.flush(store);
            if p.ed.thumbnail_due() {
                if let Some(png) = p.canvas.as_mut().and_then(|c| c.thumbnail_png(&p.ed)) {
                    let _ = store.put_thumbnail(p.ed.note_id, png, p.ed.note.site(), 0);
                    self.thumbs.remove(&nb_app::types::id_of(p.ed.note_id));
                    p.ed.thumbnail_saved();
                }
            }
        }
        self.push_editor();
        self.request_redraw();
    }

    /// Applies an edit command to the open note (same path as `AppCore::dispatch(Edit)`).
    pub fn edit(&mut self, cmd: EditCommand) -> EditReply {
        let pdf = self.pdf.clone();
        let r = match self.pane.as_mut() {
            Some(p) => {
                crate::audio::stamp(&mut p.ed);
                pdf.load_note_assets(p.ed.note.state(), &self.lib.store);
                p.ed.apply_services(cmd, mono_ms(), &self.lib.store, &pdf)
            }
            None => return EditReply::Error { message: "aucune note ouverte".into() },
        };
        if let EditReply::Error { message } = &r {
            let m = message.clone();
            self.toast(&m);
        }
        self.after_edit();
        r
    }

    /// Style change: toolbox persisted, colour added to the recent ones.
    pub fn style(&mut self, cmd: EditCommand, record_color: Option<Color>) {
        self.edit(cmd);
        if let Some(c) = record_color {
            self.lib.prefs.push_recent_color(c);
        }
        self.save_toolbox();
        self.push_editor();
    }

    // ---------------------------------------------------------------- views

    pub fn push_all(&mut self) {
        self.push_library();
        self.push_editor();
        self.push_ui();
        self.push_droid();
    }

    fn row(r: &SidebarRow) -> crate::SideRow {
        crate::SideRow {
            id: r.id.as_str().into(),
            kind: match r.kind {
                RowKind::Collection => 0,
                RowKind::Header => 1,
                RowKind::Folder => 2,
                RowKind::Subject => 3,
                RowKind::Divider => 4,
            },
            title: r.title.as_str().into(),
            emoji: r.emoji.as_str().into(),
            color: r.color.map(slint_color).unwrap_or_default(),
            has_color: r.color.is_some(),
            depth: r.depth as i32,
            count: r.count as i32,
            expanded: r.expanded,
            has_children: r.has_children,
            selected: r.selected,
            renaming: r.renaming,
        }
    }

    pub fn push_library(&mut self) {
        let Some(a) = self.window() else { return };
        let v = self.lib.view();
        let l = a.global::<Lib>();
        l.set_rows(ModelRc::new(VecModel::from(v.rows.iter().map(Self::row).collect::<Vec<_>>())));
        let mut cards = Vec::with_capacity(v.notes.len());
        for n in &v.notes {
            let thumb = match self.thumbs.get(&n.id) {
                Some(i) => Some(i.clone()),
                None => {
                    let img = uuid_of(&n.id).and_then(|u| self.lib.store.thumbnail(u).ok().flatten()).and_then(|b| decode_png(&b));
                    if let Some(i) = &img {
                        self.thumbs.insert(n.id.clone(), i.clone());
                    }
                    img
                }
            };
            let (snippet, source) = snippet_parts(&n.snippets);
            cards.push(crate::NoteCard {
                id: n.id.as_str().into(),
                title: n.title.as_str().into(),
                folder: n.folder.as_str().into(),
                folder_color: n.folder_color.map(slint_color).unwrap_or_default(),
                has_folder_color: n.folder_color.is_some(),
                date: n.date_label.as_str().into(),
                favorite: n.favorite,
                selected: n.selected,
                pages: n.page_count as i32,
                has_thumb: thumb.is_some(),
                thumb: thumb.unwrap_or_default(),
                days_left: n.days_left.map(|d| d as i32).unwrap_or(-1),
                tags_label: n.tags.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(" ").into(),
                snippet,
                snippet_source: source,
            });
        }
        l.set_cards(ModelRc::new(VecModel::from(cards)));
        l.set_title(v.title.as_str().into());
        l.set_grid(v.view == NotesView::Grid);
        l.set_sort_key(match v.sort_by {
            SortBy::Name => 0,
            SortBy::Modified => 1,
            SortBy::Created => 2,
        });
        l.set_sort_asc(v.ascending);
        l.set_searching(v.query.is_some());
        l.set_recent_searches(ModelRc::new(VecModel::from(v.recent_searches.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>())));
        l.set_folder_results(ModelRc::new(VecModel::from(v.folder_results.iter().map(Self::row).collect::<Vec<_>>())));
        l.set_select_mode(v.select_mode);
        l.set_selected_count(v.selected_count as i32);
        l.set_empty_text(v.empty.map(|e| e.message()).unwrap_or_default().into());
        l.set_is_trash(v.collection == Collection::Trash);
        l.set_trash_count(v.trash_count as i32);
        let u = a.global::<Ui>();
        let p = &self.lib.prefs;
        u.set_dark(p.theme == nb_app::types::Theme::Dark);
        u.set_s_shape_detection(p.shape_detection);
        u.set_s_prediction(p.prediction);
        a.invoke_sync_palette();
    }

    /// Predictive back follows the state immediately (a Back pressed right after opening a note
    /// must not leave the app).
    pub fn sync_back(&self) {
        #[cfg(target_os = "android")]
        crate::droid::back::set_wanted(self.back_wanted());
    }

    pub fn push_ui(&mut self) {
        self.sync_back();
        let Some(a) = self.window() else { return };
        let e = a.global::<Ed>();
        let pop = match &self.ui.popover {
            Some(Popover::ToolStyle { tool }) => match self.pane.as_ref().and_then(|p| p.ed.toolbox.get(*tool)).map(|t| t.kind) {
                Some(ToolKind::Eraser) => "eraser",
                Some(ToolKind::Lasso) => "select",
                Some(ToolKind::Shapes) => "shapes",
                Some(ToolKind::Insert) => "insert",
                Some(k) if k.is_ink() => "style",
                _ => "",
            },
            Some(Popover::Zoom) => "zoom",
            Some(Popover::NoteOptions) => "options",
            Some(Popover::MoreTools) => "more-tools",
            _ => "",
        };
        e.set_popover(pop.into());
        a.global::<Ui>().set_focus_mode(self.ui.focus_mode);
    }

    pub fn push_droid(&mut self) {
        let Some(a) = self.window() else { return };
        let d = a.global::<Droid>();
        let langs: Vec<LangItem> = nb_i18n_locales().into_iter().map(|(code, name)| LangItem { code: code.into(), name: name.into() }).collect();
        d.set_languages(ModelRc::new(VecModel::from(langs)));
        d.set_language(nb_app::i18n::locale().into());
        d.set_finger_draws(crate::input::finger_draws());
        d.set_pen_seen(crate::input::pen_seen());
        d.set_latency(self.latency.summary().into());
        let (touch, services) = crate::a11y_state();
        let (nodes, updates) = crate::a11y::status();
        d.set_a11y_status(
            format!(
                "Lecteur d'écran (exploration tactile) : {}. Services : {}. Arbre exposé : {nodes} nœuds, {updates} mises à jour (Slint → AccessKit → TalkBack).",
                if touch { "actif" } else { "inactif" },
                if services.is_empty() { "aucun".to_string() } else { services }
            )
            .into(),
        );
    }

    pub fn push_editor(&mut self) {
        let Some(a) = self.window() else { return };
        let e = a.global::<Ed>();
        let icons = a.global::<Icons>();
        let now = mono_ms();
        e.set_split(false);
        e.set_focused_pane(0);
        self.push_text(&a);
        let Some(p) = self.pane.as_ref() else { return };
        let ed = &p.ed;
        e.set_title_a(ed.title().into());
        if e.get_title().as_str() != ed.title() {
            e.set_title(ed.title().into());
        }
        e.set_can_undo(ed.can_undo());
        e.set_can_redo(ed.can_redo());
        e.set_can_paste(ed.can_paste());
        e.set_layout(match ed.layout {
            Layout::Paged => 0,
            Layout::Pageless => 1,
            Layout::Whiteboard => 2,
        });
        let tb = &ed.toolbox;
        let tools: Vec<crate::ToolItem> = tb
            .slots
            .iter()
            .map(|t| crate::ToolItem {
                id: t.id as i32,
                kind: kind_str(t.kind).into(),
                label: t.label.as_str().into(),
                icon: tool_icon(&icons, t.kind),
                color: slint_color(t.style.color),
                inks: t.kind.is_ink(),
                toggled: (t.kind == ToolKind::Ruler && ed.ruler.is_some()) || (t.kind == ToolKind::ZoomView && ed.zoom_view.is_some()),
            })
            .collect();
        set_if_changed(&mut self.shown.tools, tools, |m| e.set_tools(m));
        e.set_active_tool(tb.active as i32);
        e.set_active_kind(kind_str(tb.active_kind()).into());
        e.set_dock(match tb.dock {
            nb_app::toolbox::Dock::Top | nb_app::toolbox::Dock::Floating { .. } => 0,
            nb_app::toolbox::Dock::Bottom => 1,
            nb_app::toolbox::Dock::Left => 2,
            nb_app::toolbox::Dock::Right => 3,
        });
        let target = tb.ink_target().and_then(|id| tb.get(id)).cloned();
        if let Some(t) = &target {
            e.set_style_label(t.label.as_str().into());
            e.set_style_color(slint_color(t.style.color));
            e.set_hex(t.style.color.to_hex().trim_start_matches('#').into());
            e.set_style_width(nb_ink::constants::nearest_width_step(t.style.width) as i32);
            e.set_style_stroke(t.style.stroke as i32);
            e.set_style_stabilization(nb_app::toolbox::STABILIZATION.iter().position(|s| (*s - t.style.stabilization).abs() < 0.01).unwrap_or(1) as i32);
            e.set_style_has_stroke(matches!(t.kind, ToolKind::Pen | ToolKind::Highlighter));
            set_if_changed(&mut self.shown.presets, t.presets.iter().map(|p| crate::PresetItem { color: slint_color(p.color), width: p.width }).collect::<Vec<_>>(), |m| e.set_presets(m));
        } else {
            set_if_changed(&mut self.shown.presets, Vec::new(), |m| e.set_presets(m));
        }
        let active = tb.active();
        if active.kind == ToolKind::Shapes {
            e.set_shape(ShapeKind::TRAY.iter().position(|s| *s == active.style.shape).unwrap_or(1) as i32);
            e.set_polygon_sides(active.style.polygon_sides as i32);
            e.set_shape_fill(active.style.fill.is_some());
        }
        if let Some(er) = tb.slots.iter().chain(tb.hidden.iter()).find(|t| if tb.active_kind() == ToolKind::Eraser { t.id == tb.active } else { t.kind == ToolKind::Eraser }) {
            e.set_eraser_mode(if er.style.eraser == EraserMode::Partial { 1 } else { 0 });
            e.set_eraser_size(nb_ink::constants::ERASER_SIZES.iter().position(|s| *s >= er.style.width - 0.01).unwrap_or(6) as i32);
        }
        if let Some(l) = tb.slots.iter().find(|t| t.kind == ToolKind::Lasso) {
            e.set_select_mode(if l.style.select == SelectMode::Rectangle { 1 } else { 0 });
        }
        set_if_changed(&mut self.shown.colors, self.lib.prefs.recent_colors().into_iter().map(slint_color).collect::<Vec<_>>(), |m| e.set_recent_colors(m));
        let cur = ed.current_page();
        let pages = ed.pages.iter().map(|pg| crate::PageItem { index: pg.index as i32, paper: paper_index(pg.paper), size: format!("{:?}", pg.size).into(), bookmarked: pg.bookmarked, current: pg.index == cur, has_thumb: false, thumb: Image::default(), loading: false }).collect::<Vec<_>>();
        set_if_changed(&mut self.shown.pages, pages, |m| e.set_pages(m));
        e.set_current_page(cur as i32);
        e.set_navigator_visible(ed.navigator_visible(now, false));
        let pct = ed.zoom_percent();
        e.set_zoom_label(format!("{} %", pct.round() as i32).into());
        e.set_can_zoom_in(nb_app::zoom::can_step(pct, 1));
        e.set_can_zoom_out(nb_app::zoom::can_step(pct, -1));
        e.set_page_manager(self.ui.page_manager_open);
        e.set_sel_image(ed.selected_image().is_some());
        #[cfg(feature = "recognize")]
        e.set_sel_graph(ed.selected_graph_any());
        e.set_cropping(ed.crop.is_some());
        match ed.selection_bounds() {
            Some(b) if !ed.is_drawing() => {
                let (x, y) = ed.viewport.doc_to_screen(b.min);
                let (x2, _) = ed.viewport.doc_to_screen(b.max);
                e.set_selection_menu(true);
                e.set_sel_x((x + x2) * 0.5 - 170.0);
                e.set_sel_y(y - 56.0);
            }
            _ => e.set_selection_menu(false),
        }
        e.set_banner(ed.banner.as_ref().filter(|b| b.until_ms > now).map(|b| b.text.clone()).unwrap_or_default().into());
        if let Some((v, h)) = tb.customise_lists() {
            let row = |i: usize, t: &nb_app::toolbox::ToolInstance, hidden: bool| crate::CustomRow { index: i as i32, label: t.label.as_str().into(), icon: tool_icon(&icons, t.kind), color: slint_color(t.style.color), can_duplicate: t.kind.can_duplicate(), hidden };
            let lists = (v.iter().enumerate().map(|(i, t)| row(i, t, false)).collect::<Vec<_>>(), h.iter().enumerate().map(|(i, t)| row(i, t, true)).collect::<Vec<_>>());
            if self.shown.custom.as_ref() != Some(&lists) {
                e.set_custom_visible(ModelRc::new(VecModel::from(lists.0.clone())));
                e.set_custom_hidden(ModelRc::new(VecModel::from(lists.1.clone())));
                self.shown.custom = Some(lists);
            }
        }
    }

    // ---------------------------------------------------------------- canvas

    pub fn render(&mut self) {
        let Some(a) = self.window() else { return };
        if a.global::<Ui>().get_screen() != 1 {
            return;
        }
        let Some((device, queue)) = self.gpu.clone() else { return };
        let scale = a.window().scale_factor();
        let (w, h) = (a.get_pane_a_w(), a.get_pane_a_h());
        if w < 2.0 || h < 2.0 {
            return;
        }
        let now = mono_ms();
        let dark = a.global::<Ui>().get_dark();
        let pdf = self.pdf.clone();
        let text = self.text.clone();
        let mut animate = false;
        let mut view_changed = false;
        {
            let Some(p) = self.pane.as_mut() else { return };
            let vr = p.ed.view_revision;
            p.ed.resize(w, h);
            view_changed |= p.ed.view_revision != vr;
            let px = ((w * scale).round() as u32, (h * scale).round() as u32);
            let canvas = p.canvas.get_or_insert_with(|| {
                let mut c = CanvasView::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm, MSAA.load(std::sync::atomic::Ordering::Relaxed));
                c.pdf = Some(pdf.clone());
                c.text = Some(text.clone());
                let store = client();
                c.set_asset_source(Box::new(move |h| LibraryStore::asset(&store, h).ok().flatten()));
                c
            });
            canvas.set_desk(if dark { [0.12, 0.13, 0.15, 1.0] } else { [0.90, 0.89, 0.86, 1.0] });
            if p.target.as_ref().is_none_or(|t| t.2 != px) {
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("dowze-note-page"),
                    size: wgpu::Extent3d { width: px.0.max(1), height: px.1.max(1), depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                });
                let view = tex.create_view(&Default::default());
                match Image::try_from(tex.clone()) {
                    Ok(img) => a.global::<Ed>().set_page_a(img),
                    Err(e) => log::error!("texture du canevas refusée par Slint : {e:?}"),
                }
                p.target = Some((tex, view, px));
            }
            animate |= p.ed.tick(now);
            animate |= crate::audio::replay(&p.ed, canvas);
            let (_, view, _) = p.target.as_ref().unwrap();
            let st = canvas.render(view, px, scale, &p.ed, now);
            animate |= canvas.pending(&p.ed, px, scale) || st.tiles_pending > 0;
        }
        if view_changed {
            self.push_editor();
        }
        if animate {
            a.window().request_redraw();
        }
    }

    /// Canvas pointer from Slint's TouchArea (`phase` 0 down, 1 move, 2 up), with the raw
    /// samples stashed by the input hook (pressure, tilt, coalesced points).
    pub fn pointer(&mut self, phase: i32, x: f32, y: f32) {
        if self.pane.is_none() {
            return;
        }
        let (raw, role, eraser, scale, offset) = crate::input::take();
        // Latency: the newest event's time, closed at the end of the next frame.
        if let Some(last) = raw.last() {
            if phase != 2 {
                self.latency.pending_event_ns = Some(last.time_ns);
            }
        }
        // Pinch (two fingers): zoom around the centre, no ink.
        if let Some((k, cx, cy)) = crate::input::take_pinch() {
            if let Some(p) = self.pane.as_mut() {
                let (lx, ly) = ((cx - offset.0 as f32) / scale, (cy - offset.1 as f32) / scale);
                p.ed.zoom_by(k, (lx, ly));
                p.ed.apply(EditCommand::Pointer { event: PointerEvent::single(PointerPhase::Cancel, PointerSample::mouse(x, y, mono_ms())) }, mono_ms());
            }
            self.nav = None;
            self.push_editor();
            self.request_redraw();
            return;
        }
        let ph = match phase {
            0 => PointerPhase::Down,
            1 => PointerPhase::Move,
            _ => PointerPhase::Up,
        };
        // Finger in pen-only mode: scroll the page — only with a tool that writes or erases;
        // text, selection, insertion and the others take the finger as a pointer.
        let writes = self.pane.as_ref().is_some_and(|p| {
            let k = p.ed.toolbox.active_kind();
            k.is_ink() || k == ToolKind::Eraser
        });
        if role == Some(TouchRole::Navigate) && (writes || self.nav.is_some()) {
            match ph {
                PointerPhase::Down if raw.last().is_some() => {
                    let last = raw.last().unwrap();
                    let (lx, ly) = ((last.x - offset.0 as f32) / scale, (last.y - offset.1 as f32) / scale);
                    crate::input::set_canvas_gesture(Some((x - lx, y - ly)));
                }
                PointerPhase::Up | PointerPhase::Cancel => crate::input::set_canvas_gesture(None),
                _ => {}
            }
            match ph {
                PointerPhase::Down => self.nav = Some((x, y)),
                PointerPhase::Move => {
                    if let (Some((x0, y0)), Some(p)) = (self.nav, self.pane.as_mut()) {
                        p.ed.scroll_by(x0 - x, y0 - y, mono_ms());
                        self.nav = Some((x, y));
                    }
                }
                _ => self.nav = None,
            }
            self.push_editor();
            self.request_redraw();
            return;
        }
        if ph == PointerPhase::Down {
            self.ui.close_popovers();
            if eraser {
                if let Some(p) = self.pane.as_mut() {
                    if p.ed.toolbox.active_kind() != ToolKind::Eraser {
                        let prev = p.ed.toolbox.active;
                        p.ed.apply(EditCommand::ActivateTool { kind: "eraser".into() }, mono_ms());
                        self.temp_eraser = Some(prev);
                    }
                }
            }
        }
        if let Some(a) = self.window() {
            let (w, h) = (a.get_pane_a_w(), a.get_pane_a_h());
            if let Some(p) = self.pane.as_mut() {
                p.ed.resize(w, h);
            }
        }
        // Moves of this gesture come from the input hook (see `input::PenFrame::canvas`).
        match ph {
            PointerPhase::Down => {
                if let Some(last) = raw.last() {
                    let (lx, ly) = ((last.x - offset.0 as f32) / scale, (last.y - offset.1 as f32) / scale);
                    crate::input::set_canvas_gesture(Some((x - lx, y - ly)));
                }
            }
            PointerPhase::Up | PointerPhase::Cancel => crate::input::set_canvas_gesture(None),
            _ => {}
        }
        // Raw samples → pane coordinates: the callback's position matches the newest sample.
        let t_now = mono_ms();
        let samples: Vec<PointerSample> = match raw.last() {
            Some(last) => {
                let lx = (last.x - offset.0 as f32) / scale;
                let ly = (last.y - offset.1 as f32) / scale;
                let (dx, dy) = (x - lx, y - ly);
                let base_ns = last.time_ns;
                raw.iter()
                    .filter(|s| ph == PointerPhase::Move || !s.historical)
                    .map(|s| {
                        let rt = dowze_note_android_core::input::to_raw_touch(s, scale, (offset.0 as f32, offset.1 as f32));
                        let pen = s.is_pen();
                        PointerSample {
                            x: rt.x as f32 + dx,
                            y: rt.y as f32 + dy,
                            t: t_now - (base_ns - s.time_ns) as f64 / 1e6,
                            pressure: if pen { s.pressure.clamp(0.0, 1.0) } else { 1.0 },
                            altitude: pen.then_some(rt.altitude as f32),
                            azimuth: pen.then_some(rt.azimuth as f32),
                            kind: match s.tool {
                                dowze_note_android_core::input::Tool::Stylus | dowze_note_android_core::input::Tool::Eraser => PointerKind::Pen,
                                dowze_note_android_core::input::Tool::Mouse => PointerKind::Mouse,
                                _ => PointerKind::Touch,
                            },
                            ..Default::default()
                        }
                    })
                    .collect()
            }
            None => vec![PointerSample { x, y, t: t_now, pressure: 1.0, kind: PointerKind::Touch, ..Default::default() }],
        };
        let samples = if samples.is_empty() { vec![PointerSample { x, y, t: t_now, pressure: 1.0, kind: PointerKind::Touch, ..Default::default() }] } else { samples };
        {
            log::debug!("pointeur {ph:?} ({x:.0}, {y:.0}) : {} échantillon(s), outil {:?}", samples.len(), samples.first().map(|s| s.kind));
        }
        let ev = PointerEvent { phase: ph, samples, predicted: Vec::new(), shift: false, command: false };
        let fx = {
            let p = self.pane.as_mut().unwrap();
            crate::audio::stamp(&mut p.ed);
            match p.ed.apply(EditCommand::Pointer { event: ev }, t_now) {
                EditReply::Effect(fx) => fx,
                _ => Default::default(),
            }
        };
        if ph == PointerPhase::Up {
            if let (Some(prev), Some(p)) = (self.temp_eraser.take(), self.pane.as_mut()) {
                p.ed.apply(EditCommand::TapTool { id: prev }, mono_ms());
            }
        }
        if ph == PointerPhase::Down && fx.text_editing {
            self.focus_text();
        }
        if let Some(url) = &fx.open_link {
            let _ = crate::droid_open_url(url);
        }
        if ph != PointerPhase::Move || fx.content_changed {
            self.after_edit();
            self.push_ui();
        } else {
            self.request_redraw();
        }
    }

    pub fn tool_tapped(&mut self, id: u32, x: f32, y: f32) {
        log::debug!("outil touché : {id}");
        let Some(p) = self.pane.as_mut() else { return };
        let kind = p.ed.toolbox.get(id).map(|t| t.kind);
        let res = match p.ed.apply(EditCommand::TapTool { id }, mono_ms()) {
            EditReply::Effect(fx) => fx.tap.unwrap_or(3),
            _ => 3,
        };
        let mut record_toggle = false;
        match res {
            0 => {
                self.ui.on_tool_changed();
                if kind == Some(ToolKind::Insert) {
                    self.ui.toggle_popover(Popover::ToolStyle { tool: id });
                }
            }
            1 => self.ui.toggle_popover(Popover::ToolStyle { tool: id }),
            2 => match kind {
                Some(ToolKind::Insert) => self.ui.toggle_popover(Popover::ToolStyle { tool: id }),
                Some(ToolKind::Record) => record_toggle = true,
                _ => {}
            },
            _ => {}
        }
        if let Some(a) = self.window() {
            let e = a.global::<Ed>();
            let maxx = a.get_pane_a_w() - 320.0;
            e.set_pop_x((x - 150.0).clamp(8.0, maxx.max(8.0)));
            e.set_pop_y(y + 4.0);
        }
        self.save_toolbox();
        self.push_editor();
        self.push_ui();
        self.request_redraw();
        if record_toggle {
            crate::audio::toggle_record_later();
        }
    }

    // ---------------------------------------------------------------- Back

    /// Whether Back has something to do inside Dowze Note (otherwise the system leaves the app).
    pub fn back_wanted(&self) -> bool {
        let Some(a) = self.window() else { return false };
        !a.global::<Droid>().get_sheet().is_empty()
            || a.global::<crate::Rg>().get_graph_open()
            || self.ui.popover.is_some()
            || self.ui.page_manager_open
            || a.global::<Ed>().get_find_open()
            || a.global::<Ui>().get_screen() == 1
    }

    /// System Back: closes the topmost surface (sheet or dialog, popover, page manager, find
    /// bar, text editing), else returns from the editor to the library. `false` from the library.
    pub fn back(&mut self) -> bool {
        let Some(a) = self.window() else { return false };
        let d = a.global::<Droid>();
        if !d.get_sheet().is_empty() {
            d.set_sheet("".into());
            return true;
        }
        #[cfg(feature = "recognize")]
        if crate::graph::is_open(self) {
            crate::graph::close(self);
            return true;
        }
        if self.ui.popover.is_some() {
            self.ui.close_popovers();
            self.push_ui();
            return true;
        }
        if self.ui.page_manager_open {
            self.ui.page_manager_open = false;
            self.push_editor();
            return true;
        }
        let e = a.global::<Ed>();
        if e.get_find_open() {
            self.edit(EditCommand::FindClose);
            e.set_find_open(false);
            return true;
        }
        if self.pane.as_ref().is_some_and(|p| p.ed.text_session.is_some()) {
            self.edit(EditCommand::TextEnd);
            return true;
        }
        if a.global::<Ui>().get_screen() == 1 {
            self.back_to_library();
            return true;
        }
        false
    }

    /// Text field being edited in the canvas: caret position for the hidden IME source,
    /// formatting state, slash menu.
    fn push_text(&self, a: &MobileWindow) {
        let e = a.global::<Ed>();
        match self.pane.as_ref().and_then(|p| p.ed.text_ui()) {
            Some(u) => {
                if e.get_text_editing().as_str() != u.field {
                    e.set_text_editing(u.field.clone().into());
                }
                e.set_text_pane(0);
                e.set_caret_x(u.caret.x);
                e.set_caret_y(u.caret.y);
                e.set_caret_h(u.caret.h.max(8.0));
                e.set_tbar_x(u.frame.x);
                e.set_tbar_y(u.frame.y.max(56.0));
                e.set_text_bold(u.bold);
                e.set_text_italic(u.italic);
                e.set_text_underline(u.underline);
                e.set_text_strike(u.strikethrough);
                e.set_text_cell(u.cell);
                e.set_text_body(u.body);
                e.set_text_link(u.link.unwrap_or_default().into());
                match u.slash.or(u.emoji) {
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
                if !e.get_text_editing().is_empty() {
                    e.set_text_editing("".into());
                }
                e.set_slash_open(false);
                e.set_link_open(false);
            }
        }
    }

    /// New field in editing: the hidden text input takes the focus (soft keyboard, IME).
    pub fn focus_text(&mut self) {
        if let Some(a) = self.window() {
            self.push_text(&a);
            // Android: our own hidden field (mobile.slint), which keeps its text for the IME.
            let d = a.global::<Droid>();
            self.ime_prev.clear();
            d.set_ime_text("".into());
            d.set_ime_focus_request(d.get_ime_focus_request() + 1);
        }
    }

    /// Soft keyboard changed the hidden field: replay the difference on the canvas text.
    pub fn ime_edited(&mut self, text: &str) {
        let (deleted, inserted) = dowze_note_android_core::ime::diff(&self.ime_prev, text);
        for _ in 0..deleted {
            self.edit(EditCommand::TextKey { key: "backspace".into(), shift: false, alt: false, ctrl: false, meta: false });
        }
        for (i, part) in inserted.split('\n').enumerate() {
            if i > 0 {
                self.edit(EditCommand::TextKey { key: "enter".into(), shift: false, alt: false, ctrl: false, meta: false });
            }
            if !part.is_empty() {
                self.edit(EditCommand::TextInsert { text: part.to_string() });
            }
        }
        self.ui.on_text_typing();
        self.ime_prev = text.to_string();
        // Long field: emptied at a word break (the keyboard then starts a new word anyway).
        if text.chars().count() > dowze_note_android_core::ime::MAX_FIELD && text.ends_with(' ') {
            self.ime_prev.clear();
            if let Some(a) = self.window() {
                a.global::<Droid>().set_ime_text("".into());
            }
            #[cfg(target_os = "android")]
            crate::droid::restart_ime();
        }
        let _ = &self.ime_field;
    }

    // ---------------------------------------------------------------- clock

    pub fn poll(&mut self) {
        let events = self.lib.store.poll_events();
        let mut lib_changed = false;
        for ev in events {
            match ev {
                StoreEvent::LibraryChanged | StoreEvent::ThumbnailUpdated(_) => lib_changed = true,
                StoreEvent::OpsAppended { note, ops } => {
                    let store = &self.lib.store as *const StoreClient;
                    if let Some(p) = self.pane.as_mut().filter(|p| p.ed.note_id == note) {
                        // SAFETY: `store` is a field of `self`, distinct from the pane.
                        p.ed.receive_remote(unsafe { &*store }, ops);
                    }
                    self.request_redraw();
                }
            }
        }
        if lib_changed {
            self.thumbs.clear();
            let _ = self.lib.reload();
            self.push_library();
        }
        let now = mono_ms();
        if self.toast_until > 0.0 && now > self.toast_until {
            self.toast_until = 0.0;
            if let Some(a) = self.window() {
                a.global::<Ui>().set_toast("".into());
            }
        }
        if let (Some(a), Some(p)) = (self.window(), self.pane.as_ref()) {
            let nv = p.ed.navigator_visible(now, false);
            let e = a.global::<Ed>();
            if e.get_navigator_visible() != nv {
                e.set_navigator_visible(nv);
            }
            let banner = p.ed.banner.as_ref().is_some_and(|b| b.until_ms > now);
            if !banner && !e.get_banner().is_empty() {
                e.set_banner("".into());
            }
        }
        let _ = self.lib.search_idle(nb_app::now_ms());
        self.update_insets();
        #[cfg(target_os = "android")]
        crate::droid::back::set_wanted(self.back_wanted());
    }

    /// System bars (edge-to-edge is enforced from target SDK 35): margins of the window.
    pub fn update_insets(&mut self) {
        #[cfg(target_os = "android")]
        {
            let Some(a) = self.window() else { return };
            let Some((l, t, r, b)) = crate::droid::system_insets() else { return };
            let s = a.window().scale_factor().max(0.5);
            let v = (l as f32 / s, t as f32 / s, r as f32 / s, b as f32 / s);
            if (a.get_safe_left(), a.get_safe_top(), a.get_safe_right(), a.get_safe_bottom()) != v {
                a.set_safe_left(v.0);
                a.set_safe_top(v.1);
                a.set_safe_right(v.2);
                a.set_safe_bottom(v.3);
                self.request_redraw();
            }
        }
    }
}

/// Search snippet: highlighted parts around the first hit, and its source label.
fn snippet_parts(snips: &[nb_app::search::SnippetView]) -> (ModelRc<crate::SnipPart>, SharedString) {
    let Some(s) = snips.iter().find(|s| s.source != nb_app::search::SnippetSource::Title).or(snips.first()) else {
        return (ModelRc::default(), SharedString::default());
    };
    let chars: Vec<char> = s.text.chars().collect();
    let first = s.highlights.first().map(|h| h.0 as usize).unwrap_or(0);
    let start = first.saturating_sub(18);
    let end = (start + 70).min(chars.len());
    let mut parts = Vec::new();
    let mut at = start;
    let push = |parts: &mut Vec<crate::SnipPart>, a: usize, b: usize, hl: bool| {
        if b > a {
            let mut t: String = chars[a..b].iter().map(|c| if c.is_whitespace() { ' ' } else { *c }).collect();
            if a == start && start > 0 && !hl {
                t = format!("…{}", t.trim_start());
            }
            parts.push(crate::SnipPart { text: t.into(), hl });
        }
    };
    for &(a, b) in &s.highlights {
        let (a, b) = ((a as usize).clamp(start, end), (b as usize).clamp(start, end));
        push(&mut parts, at, a, false);
        push(&mut parts, a, b, true);
        at = b;
    }
    push(&mut parts, at, end, false);
    (ModelRc::new(VecModel::from(parts)), s.source.label().into())
}

/// System Back (predictive-back callback or Back key). `true` when handled inside Dowze Note.
pub fn system_back() -> bool {
    let Some(a) = app() else { return false };
    let Ok(mut a) = a.try_borrow_mut() else { return true };
    let handled = a.back();
    #[cfg(target_os = "android")]
    crate::droid::back::set_wanted(a.back_wanted());
    log::info!("retour : {}", if handled { "traité par Dowze Note" } else { "laissé au système" });
    handled
}

/// Move of a canvas gesture, from the input hook.
pub fn canvas_move(x: f32, y: f32) {
    if let Some(a) = app() {
        match a.try_borrow_mut() {
            Ok(mut a) => a.pointer(1, x, y),
            Err(_) => log::warn!("mouvement du canevas perdu : application occupée"),
        }
    }
}

/// Languages of `nb-i18n`, with their own names.
pub fn nb_i18n_locales() -> Vec<(&'static str, &'static str)> {
    const NAMES: &[(&str, &str)] = &[
        ("fr", "Français"),
        ("en", "English"),
        ("de", "Deutsch"),
        ("es", "Español"),
        ("it", "Italiano"),
        ("pt", "Português"),
        ("pt-BR", "Português (Brasil)"),
        ("nl", "Nederlands"),
        ("sv", "Svenska"),
        ("da", "Dansk"),
        ("nb", "Norsk bokmål"),
        ("fi", "Suomi"),
        ("pl", "Polski"),
        ("cs", "Čeština"),
        ("tr", "Türkçe"),
        ("ru", "Русский"),
        ("uk", "Українська"),
        ("ar", "العربية"),
        ("he", "עברית"),
        ("ja", "日本語"),
        ("ko", "한국어"),
        ("zh-Hans", "简体中文"),
        ("zh-Hant", "繁體中文"),
    ];
    nb_app::i18n::LOCALES.iter().map(|c| (*c, NAMES.iter().find(|(k, _)| k == c).map(|(_, n)| *n).unwrap_or(*c))).collect()
}

/// Starts the app in `window`: storage, controllers, renderer, callbacks, timers.
pub fn start(window: &MobileWindow, data_dir: PathBuf, cache_dir: PathBuf) -> Result<Rc<RefCell<App>>, String> {
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let db = data_dir.join("dowze-note.sqlite");
    let server = match nb_app::store::sqlite_server(&db) {
        Ok(s) => s,
        Err(e) => {
            log::error!("base {} inutilisable ({e}) : stockage en mémoire", db.display());
            nb_app::store::memory_server()
        }
    };
    SERVER.with(|s| *s.borrow_mut() = Some(server));
    let lib = LibraryController::new(client()).map_err(|e| e.to_string())?;
    let app = Rc::new(RefCell::new(App {
        win: window.as_weak(),
        lib,
        ui: UiState::default(),
        pane: None,
        pdf: PdfService::new(),
        text: Rc::new(nb_app::text::TextService::new()),
        gpu: None,
        thumbs: HashMap::new(),
        toast_until: 0.0,
        temp_eraser: None,
        latency: Latency::default(),
        cache_dir,
        data_dir,
        nav: None,
        frames: 0,
        ime_prev: String::new(),
        ime_field: String::new(),
        shown: ShownModels::default(),
    }));
    APP.with(|a| *a.borrow_mut() = Some(app.clone()));
    init_static(window);
    crate::wire::wire(window, &app);
    crate::study::wire(window, &app);
    #[cfg(feature = "recognize")]
    crate::graph::wire(window, &app);
    #[cfg(feature = "transcribe")]
    crate::transcribe::wire(window, &app);
    install_renderer(window, &app);
    app.borrow_mut().push_all();
    let weak: Weak<RefCell<App>> = Rc::downgrade(&app);
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(150), move || {
        let Some(rc) = weak.upgrade() else { return };
        let busy = rc.try_borrow_mut().map(|mut a| a.poll()).is_err();
        let _ = busy;
    });
    std::mem::forget(timer);
    Ok(app)
}

fn init_static(app: &MobileWindow) {
    let e = app.global::<Ed>();
    let pal: Vec<slint::Color> = (0..5).flat_map(|shade| (0..14).map(move |hue| (hue, shade))).map(|(h, s)| slint_color(Color::from_ink(nb_ink::color::palette_color(h, s)))).collect();
    e.set_palette(ModelRc::new(VecModel::from(pal)));
    e.set_compact_palette(ModelRc::new(VecModel::from(nb_ink::constants::COMPACT_PALETTE.iter().map(|c| slint_color(Color::from_u24(*c))).collect::<Vec<_>>())));
    e.set_width_labels(ModelRc::new(VecModel::from(WIDTH_LABELS.iter().map(|s| SharedString::from(*s)).collect::<Vec<_>>())));
    e.set_widths(ModelRc::new(VecModel::from(nb_ink::WIDTH_STEPS.iter().map(|w| w.1).collect::<Vec<_>>())));
    e.set_eraser_sizes(ModelRc::new(VecModel::from(nb_ink::constants::ERASER_SIZES.iter().map(|s| SharedString::from(format!("{s}"))).collect::<Vec<_>>())));
    let u = app.global::<Ui>();
    u.set_version(env!("CARGO_PKG_VERSION").into());
    u.set_feat_transcribe(nb_app::features::TRANSCRIBE);
    u.set_feat_recognize(nb_app::features::RECOGNIZE);
    e.set_slash_items(ModelRc::new(VecModel::from(nb_app::text::slash_commands().iter().map(|(_, l)| SharedString::from(*l)).collect::<Vec<_>>())));
    let d = app.global::<Droid>();
    d.set_build_info(
        format!(
            "Slint 1.18.1 (Skia sur wgpu 30), canevas nb-render, AccessKit {} → TalkBack, ABI {}, classes Android générées en Rust (dexgen).",
            "0.25",
            if cfg!(target_arch = "aarch64") { "arm64-v8a" } else if cfg!(target_arch = "x86_64") { "x86_64" } else { std::env::consts::ARCH }
        )
        .into(),
    );
}

fn install_renderer(window: &MobileWindow, app: &Rc<RefCell<App>>) {
    let weak = Rc::downgrade(app);
    let res = window.window().set_rendering_notifier(move |state, api| {
        let Some(w) = weak.upgrade() else { return };
        let Ok(mut a) = w.try_borrow_mut() else { return };
        match (state, api) {
            (slint::RenderingState::RenderingSetup, slint::GraphicsAPI::WGPU30 { device, queue, .. }) => {
                log::info!("rendu wgpu prêt ({:?})", device.adapter_info().backend);
                a.gpu = Some((device.clone(), queue.clone()));
            }
            (slint::RenderingState::BeforeRendering, _) => a.render(),
            (slint::RenderingState::AfterRendering, _) => {
                a.frames += 1;
                if let Some(t) = a.latency.pending_event_ns.take() {
                    let ms = (crate::input::now_ns() - t) as f64 / 1e6;
                    if (0.0..500.0).contains(&ms) {
                        a.latency.samples.push(ms);
                        if a.latency.samples.len() > 2000 {
                            a.latency.samples.drain(..1000);
                        }
                        if a.latency.samples.len() % 120 == 0 {
                            log::info!("latence {}", a.latency.summary());
                        }
                    }
                }
                if a.frames == 1 {
                    log::info!("première image");
                }
            }
            (slint::RenderingState::RenderingTeardown, _) => {
                // Surface lost (app in the background): GPU objects are recreated on resume.
                if let Some(p) = a.pane.as_mut() {
                    p.canvas = None;
                    p.target = None;
                }
                a.gpu = None;
            }
            _ => {}
        }
    });
    if let Err(e) = res {
        log::error!("rendu wgpu indisponible : {e:?}");
    }
}

/// Incoming intents (files opened with Dowze Note, links): handled on the Slint loop.
pub fn on_incoming() {
    #[cfg(target_os = "android")]
    for (action, data, mime) in crate::droid::take_incoming() {
        log::info!("intention reçue : {action} {data} {mime}");
        if data.starts_with("dowze-note://") {
            if let Some(a) = app() {
                a.borrow_mut().toast(&format!("Lien {data}"));
            }
            continue;
        }
        if data.starts_with("content://") || data.starts_with("file://") {
            crate::files::import_uris(vec![data]);
        }
    }
}

#[allow(dead_code)]
fn _models(m: &ModelRc<SharedString>) -> usize {
    m.row_count()
}
