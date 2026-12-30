//! Une fenêtre de Dowze Note : relie l'interface Slint aux contrôleurs de `nb-app`.
//!
//! * bibliothèque : `LibraryController` sur le client de stockage de la fenêtre ;
//! * éditeur : un ou deux panneaux (vue partagée), chacun avec son `EditorController` et son
//!   `CanvasView` (nb-render) qui dessine dans une texture wgpu importée par Slint ;
//! * exclusivités : `UiState` (une modale, un popover, un panneau) ;
//! * synchronisation entre fenêtres : diffusions du serveur de stockage (un seul écrivain).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

use nb_app::canvas::CanvasView;
use nb_app::library::{Collection, RowKind, SidebarRow};
use nb_app::pdf::PdfService;
use nb_app::prefs::{NotesView, SortBy};
use nb_app::store::{LibraryStore, NoteStore, StoreEvent};
use nb_app::commands::{EditCommand, EditReply};
use nb_app::toolbox::{EraserMode, SelectMode, ShapeKind, ToolKind, Toolbox};
use nb_app::types::{uuid_of, Color, Layout, PageSize, PaperKind, PointerEvent, PointerKind, PointerPhase, PointerSample};
use nb_app::ui_state::{Modal, Popover, SettingsSection, UiState};
use nb_app::{EditorController, LibraryController};
use nb_store::server::{StoreClient, StoreServer};
use nb_store::OrganizerKind;
use slint::wgpu_30::wgpu;
use slint::{ComponentHandle, Image, Model, ModelRc, SharedString, VecModel};

use crate::{AppWindow, Ed, Icons, Lib, Options, Ui};

// ------------------------------------------------------------------ serveur et fenêtres

thread_local! {
    /// Horloge virtuelle des entrées scriptées (captures) : pas fixe entre événements.
    pub static SYNTH_CLOCK: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
    static SERVER: RefCell<Option<StoreServer>> = const { RefCell::new(None) };
    static WINDOWS: RefCell<Vec<Rc<RefCell<Win>>>> = const { RefCell::new(Vec::new()) };
    /// Section de réglages propre à la coquille (« audio », « system ») : portée par
    /// `Appearance` dans `nb-app`, rétablie à chaque `push_ui`.
    static SHELL_SECTION: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    static T0: std::time::Instant = std::time::Instant::now();
}

pub fn set_server(s: StoreServer) {
    SERVER.with(|x| *x.borrow_mut() = Some(s));
}

pub fn client() -> StoreClient {
    SERVER.with(|x| x.borrow().as_ref().expect("serveur de stockage").client())
}

/// Canevas d'un panneau : fonds PDF, couche texte, images lues dans le stockage.
fn new_canvas(device: &wgpu::Device, queue: &wgpu::Queue, pdf: &nb_app::pdf::PdfService, text: &Rc<nb_app::text::TextService>) -> CanvasView {
    let mut c = CanvasView::new(device, queue, wgpu::TextureFormat::Rgba8Unorm, 4);
    c.pdf = Some(pdf.clone());
    c.text = Some(text.clone());
    let store = client();
    c.set_asset_source(Box::new(move |h| LibraryStore::asset(&store, h).ok().flatten()));
    c
}

/// Met à jour un modèle Slint **sans le recréer** : rien si le contenu est identique, lignes
/// changées remplacées en place, lignes ajoutées ou retirées en fin. Recréer le modèle à chaque
/// rafraîchissement recrée les boutons du `for` et perd un appui en cours (écran tactile ~100 ms,
/// technologies d'assistance). Le modèle n'est remplacé (`set`) que s'il n'est pas un `VecModel`.
pub(crate) fn sync_model<T: Clone + PartialEq + 'static>(cur: ModelRc<T>, new: Vec<T>, set: impl FnOnce(ModelRc<T>)) {
    let Some(vm) = cur.as_any().downcast_ref::<VecModel<T>>() else {
        set(ModelRc::new(VecModel::from(new)));
        return;
    };
    let n = vm.row_count();
    while vm.row_count() > new.len() {
        vm.remove(vm.row_count() - 1);
    }
    for (i, v) in new.into_iter().enumerate() {
        if i < n.min(vm.row_count()) {
            if vm.row_data(i).as_ref() != Some(&v) {
                vm.set_row_data(i, v);
            }
        } else {
            vm.push(v);
        }
    }
}

/// Image Slint à partir de pixels RGBA.
fn rgba_image(w: u32, h: u32, rgba: &[u8]) -> Image {
    let mut px = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(w, h);
    px.make_mut_bytes().copy_from_slice(&rgba[..(w * h * 4) as usize]);
    Image::from_rgba8(px)
}

pub fn shutdown() {
    WINDOWS.with(|w| {
        for win in w.borrow_mut().drain(..) {
            win.borrow_mut().release();
        }
    });
    SERVER.with(|x| x.borrow_mut().take());
}

/// Horloge monotone (ms) des entrées.
pub fn mono_ms() -> f64 {
    T0.with(|t| t.elapsed().as_secs_f64() * 1000.0)
}

type Store = StoreClient;

/// Panneau d'édition (une note).
pub struct Pane {
    pub ed: EditorController,
    pub canvas: Option<CanvasView>,
    pub target: Option<(wgpu::Texture, wgpu::TextureView, (u32, u32))>,
    pub title_dirty: bool,
    /// Assets de la note pas encore téléchargés (synchronisation).
    pub missing: Vec<nb_model::values::AssetMeta>,
}

/// État d'une fenêtre.
pub struct Win {
    pub app: slint::Weak<AppWindow>,
    pub lib: LibraryController<Store>,
    pub ui: UiState,
    pub panes: [Option<Pane>; 2],
    pub focused: usize,
    pub pdf: PdfService,
    pub text: Rc<nb_app::text::TextService>,
    /// Modèle des blocs de texte, mis à jour en place (recréer les champs leur ôterait le focus).
    text_model: Rc<VecModel<crate::TextBoxItem>>,
    pub gpu: Option<(wgpu::Device, wgpu::Queue)>,
    thumbs: HashMap<String, Image>,
    /// Vignettes du gestionnaire de pages (rendu réel) : index → image, clé (note, journal).
    page_thumbs: HashMap<usize, Image>,
    page_thumbs_pending: HashSet<usize>,
    page_thumbs_key: Option<(nb_model::ids::Uuid, usize, usize)>,
    page_thumbs_at: f64,
    pub toast_until: f64,
    pub frames: u64,
    pub exit_after_first_frame: bool,
    last_frame: f64,
    frame_ms: f32,
    /// Onglets des notes ouvertes dans la fenêtre (panneau de gauche).
    pub tabs: nb_app::tabs::NoteTabs,
    /// Autocollants personnels (partagés par les fenêtres, relus à l'ouverture du sélecteur).
    pub stickers: nb_app::stickers::StickerBook,
    /// Fenêtre de présentation (écran externe).
    pub presenter: Option<Presenter>,
    /// Fichiers déposés sur la fenêtre (importés au prochain tour de la boucle).
    pub drops: Rc<RefCell<Vec<std::path::PathBuf>>>,
    /// Outil actif avant le bout gomme du stylet (rétabli au relâchement).
    pub temp_eraser: Option<u32>,
    /// Geste consommé par la pipette : les mouvements jusqu'au relâchement sont ignorés.
    pub swallow: bool,
}

fn hex_of(c: slint::Color) -> Color {
    Color::rgb(c.red(), c.green(), c.blue())
}

fn slint_color(c: Color) -> slint::Color {
    slint::Color::from_argb_u8(c.a(), c.r(), c.g(), c.b())
}

fn decode_png(bytes: &[u8]) -> Option<Image> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    let mut px = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(info.width, info.height);
    let out = px.make_mut_bytes();
    match info.color_type {
        png::ColorType::Rgba => out.copy_from_slice(&buf[..out.len()]),
        png::ColorType::Rgb => {
            let (dst, _) = out.as_chunks_mut::<4>();
            let (src, _) = buf.as_chunks::<3>();
            for (o, i) in dst.iter_mut().zip(src) {
                *o = [i[0], i[1], i[2], 255];
            }
        }
        _ => return None,
    }
    Some(Image::from_rgba8(px))
}

const WIDTH_LABELS: [&str; 14] = ["1", "1,5", "2", "2,5", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"];

fn tool_icon(icons: &Icons, k: ToolKind) -> Image {
    match k {
        ToolKind::Pen => icons.get_pen(),
        ToolKind::Pencil => icons.get_pencil(),
        ToolKind::Highlighter => icons.get_highlighter(),
        ToolKind::Calligraphy => icons.get_pen(),
        ToolKind::Eraser => icons.get_eraser(),
        ToolKind::Lasso => icons.get_lasso(),
        ToolKind::Shapes => icons.get_shapes(),
        ToolKind::Text => icons.get_text(),
        ToolKind::Insert => icons.get_media(),
        ToolKind::Hand => icons.get_hand(),
        ToolKind::ZoomView => icons.get_zoom(),
        ToolKind::Tape => icons.get_ruler(),
        ToolKind::Ruler => icons.get_ruler(),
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

fn paper_index(p: PaperKind) -> i32 {
    PaperKind::ALL.iter().position(|x| *x == p).unwrap_or(1) as i32
}

impl Win {
    fn app(&self) -> Option<AppWindow> {
        self.app.upgrade()
    }

    pub fn pane(&self) -> Option<&Pane> {
        self.panes[self.focused].as_ref().or(self.panes[0].as_ref())
    }

    pub fn pane_mut(&mut self) -> Option<&mut Pane> {
        let i = if self.panes[self.focused].is_some() { self.focused } else { 0 };
        self.panes[i].as_mut()
    }

    fn toolbox(&self) -> Toolbox {
        self.lib.prefs.toolbox.as_deref().and_then(Toolbox::from_json).unwrap_or_else(|| Toolbox::new(&nb_ink::InkConstants::default()))
    }

    /// Enregistre la boîte à outils (partagée par toutes les notes) dans les préférences.
    fn save_toolbox(&mut self) {
        let Some(tb) = self.pane().map(|p| p.ed.toolbox.clone()) else { return };
        let json = tb.to_json();
        if self.lib.prefs.toolbox.as_deref() != Some(json.as_str()) {
            self.lib.prefs.toolbox = Some(json);
            self.lib.save_prefs();
        }
        for p in self.panes.iter_mut().flatten() {
            p.ed.toolbox = tb.clone();
        }
    }

    pub fn toast(&mut self, msg: &str) {
        self.toast_until = mono_ms() + 2500.0;
        if let Some(a) = self.app() {
            a.global::<Ui>().set_toast(msg.into());
        }
    }

    fn error(&mut self, title: &str, msg: &str) {
        self.ui.open_modal(Modal::Error { title: title.into(), message: msg.into() });
        self.push_ui();
    }

    // ---------------------------------------------------------------- notes

    /// Ouvre une note dans le panneau `pane`.
    pub fn open_note(&mut self, id: &str, pane: usize) {
        let Some(u) = uuid_of(id) else { return };
        // Audio en cours d'écriture : changer de note attend la fin.
        if let Some(m) = audio_ui::change_blocked() {
            self.toast(&m);
            return;
        }
        if let Some(old) = self.panes[pane].take() {
            self.close_pane(old);
        }
        // Une note déjà ouverte ailleurs sur cet appareil (autre panneau, autre fenêtre) garde un
        // seul site : une réplique par appareil, comme l'attend le serveur.
        let site = self.shared_site(u).or_else(|| engines_ui::known_replica(&self.lib.store, u)).unwrap_or_else(|| NoteStore::allocate_site(&self.lib.store));
        let note = match NoteStore::open_note(&self.lib.store, u, site) {
            Ok(n) => n,
            Err(e) => {
                self.error(&tr("web-core-ouverture-impossible"), &e.to_string());
                return;
            }
        };
        let p = &self.lib.prefs;
        let mut ed = EditorController::new(note, self.toolbox(), p.default_paper, p.default_page_size);
        ed.shape_detection = p.shape_detection;
        ed.prediction = p.prediction;
        ed.draw_with_mouse = p.draw_with_mouse;
        let summary_title = self.lib.view().notes.iter().find(|c| c.id == id).map(|c| c.title.clone());
        if ed.title().is_empty() {
            if let Some(t) = summary_title {
                ed.set_title(&t);
            }
        }
        ed.flush(&self.lib.store);
        self.pdf.load_note_assets(ed.note.state(), &self.lib.store);
        let mut ed = ed;
        ed.text_service = Some(self.text.clone());
        ed.text_keys_apple = cfg!(target_os = "macos");
        self.panes[pane] = Some(Pane { ed, canvas: None, target: None, title_dirty: true, missing: Vec::new() });
        self.focused = pane;
        engines_ui::note_opened(self, pane);
        if pane == 0 {
            self.tabs.open(id);
        }
        self.lib.touch_opened(id);
        if let Some(a) = self.app() {
            a.global::<Ui>().set_screen(1);
            a.global::<Ed>().set_split(self.panes[1].is_some());
        }
        self.push_editor();
        self.request_redraw();
    }

    /// Ferme un panneau : vignette, résumé (titre, pages, date), journal.
    fn close_pane(&mut self, mut p: Pane) {
        p.ed.flush(&self.lib.store);
        engines_ui::note_closing(self, &mut p);
        let id = nb_app::types::id_of(p.ed.note_id);
        if p.canvas.is_none() {
            if let Some((d, q)) = self.gpu.clone() {
                p.canvas = Some(new_canvas(&d, &q, &self.pdf, &self.text));
            }
        }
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
        if let Some(m) = audio_ui::change_blocked() {
            self.toast(&m);
            return;
        }
        for i in 0..2 {
            if let Some(p) = self.panes[i].take() {
                self.close_pane(p);
            }
        }
        self.ui.close_popovers();
        if let Some(a) = self.app() {
            a.global::<Ui>().set_screen(0);
            a.global::<Ed>().set_split(false);
            request_keys_focus(&a, "1");
        }
        self.push_all();
    }

    /// Site d'une note déjà ouverte sur cet appareil (journal écrit d'abord).
    fn shared_site(&mut self, u: nb_model::ids::Uuid) -> Option<nb_model::ids::SiteId> {
        let Win { panes, lib, .. } = self;
        for p in panes.iter_mut().flatten() {
            if p.ed.note_id == u {
                p.ed.flush(&lib.store);
                return Some(p.ed.note.site());
            }
        }
        WINDOWS.with(|ws| {
            for w in ws.borrow().iter() {
                let Ok(mut w) = w.try_borrow_mut() else { continue };
                let Win { panes, lib, .. } = &mut *w;
                for p in panes.iter_mut().flatten() {
                    if p.ed.note_id == u {
                        p.ed.flush(&lib.store);
                        return Some(p.ed.note.site());
                    }
                }
            }
            None
        })
    }

    /// Vues d'une même note (panneaux, fenêtres) : elles partagent un site et se remettent
    /// leurs nouvelles ops aussitôt, avant toute autre op locale (rangs du site contigus).
    pub(crate) fn fan_out_views(&mut self) {
        let batches: Vec<(usize, nb_model::ids::Uuid, Vec<nb_model::op::Op>)> =
            self.panes.iter_mut().enumerate().filter_map(|(i, p)| p.as_mut().map(|p| (i, p.ed.note_id, p.ed.take_view_ops()))).filter(|(_, _, o)| !o.is_empty()).collect();
        for (from, note, ops) in batches {
            let Win { panes, lib, .. } = &mut *self;
            for (i, p) in panes.iter_mut().enumerate() {
                if let Some(p) = p.as_mut().filter(|p| i != from && p.ed.note_id == note) {
                    p.ed.receive_from_view(&lib.store, ops.clone());
                }
            }
            WINDOWS.with(|ws| {
                for w in ws.borrow().iter() {
                    let Ok(mut w) = w.try_borrow_mut() else { continue };
                    let mut touched = false;
                    {
                        let Win { panes, lib, .. } = &mut *w;
                        for p in panes.iter_mut().flatten().filter(|p| p.ed.note_id == note) {
                            p.ed.receive_from_view(&lib.store, ops.clone());
                            touched = true;
                        }
                    }
                    if touched {
                        w.push_editor();
                        w.request_redraw();
                    }
                }
            });
        }
    }

    pub(crate) fn new_note(&mut self, whiteboard: bool) -> Option<String> {
        // Porte de l'offre (limite de notes ; sans compte, rien n'est limité).
        if !billing_ui::allow(self, nb_app::billing::Gate::CreateNotes { count: 1, owned: 0 }) {
            return None;
        }
        match self.lib.create_note(None) {
            Ok(id) => {
                self.open_note(&id, self.focused.min(if self.panes[1].is_some() { 1 } else { 0 }));
                if whiteboard {
                    if let Some(p) = self.pane_mut() {
                        p.ed.set_layout(Layout::Whiteboard);
                    }
                    self.after_edit();
                }
                Some(id)
            }
            Err(e) => {
                self.error(&tr("web-core-creation-impossible"), &e.to_string());
                None
            }
        }
    }

    /// Après une modification de contenu : journal, vues.
    pub fn after_edit(&mut self) {
        let store = &self.lib.store;
        let mut flushed = 0;
        for p in self.panes.iter_mut().flatten() {
            let n = p.ed.flush(store);
            if n > 0 {
                p.title_dirty = true;
                flushed += n;
            }
            // Vignette de la note rafraîchie toutes les THUMBNAIL_EVERY_OPS ops (et à la fermeture).
            if p.ed.thumbnail_due() {
                if let Some(png) = p.canvas.as_mut().and_then(|c| c.thumbnail_png(&p.ed)) {
                    let _ = store.put_thumbnail(p.ed.note_id, png, p.ed.note.site(), 0);
                    self.thumbs.remove(&nb_app::types::id_of(p.ed.note_id));
                    p.ed.thumbnail_saved();
                }
            }
        }
        self.fan_out_views();
        engines_ui::after_edit(self, flushed);
        self.push_editor();
        self.request_redraw();
    }

    pub fn request_redraw(&self) {
        if let Some(a) = self.app() {
            a.window().request_redraw();
        }
    }

    // ---------------------------------------------------------------- vues

    pub fn push_all(&mut self) {
        self.push_library();
        self.push_editor();
        self.push_ui();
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
        let Some(a) = self.app() else { return };
        let v = self.lib.view();
        let l = a.global::<Lib>();
        if v.query.is_none() && !l.get_query().is_empty() {
            l.set_query(SharedString::default());
        }
        sync_model(l.get_rows(), v.rows.iter().map(Self::row).collect::<Vec<_>>(), |m| l.set_rows(m));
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
            let snippet = engines_ui::snippet_parts(&n.snippets);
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
                snippet: snippet.0,
                snippet_source: snippet.1,
            });
        }
        sync_model(l.get_cards(), cards, |m| l.set_cards(m));
        l.set_title(v.title.as_str().into());
        l.set_grid(v.view == NotesView::Grid);
        l.set_sort_key(match v.sort_by {
            SortBy::Name => 0,
            SortBy::Modified => 1,
            SortBy::Created => 2,
        });
        l.set_sort_asc(v.ascending);
        l.set_searching(v.query.is_some());
        sync_model(l.get_recent_searches(), v.recent_searches.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>(), |m| l.set_recent_searches(m));
        sync_model(l.get_folder_results(), v.folder_results.iter().map(Self::row).collect::<Vec<_>>(), |m| l.set_folder_results(m));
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
        u.set_s_draw_with_mouse(p.draw_with_mouse);
        u.set_s_dated_titles(p.dated_titles);
        u.set_show_library_in_editor(p.show_library_in_editor);
        u.set_library_sidebar_width(p.library_sidebar_width.clamp(180.0, 420.0));
        u.set_library_sidebar_collapsed(p.library_sidebar_collapsed);
        u.set_s_stabilization(nb_app::toolbox::STABILIZATION.iter().position(|s| (*s - p.stabilization).abs() < 0.01).unwrap_or(1) as i32);
        if u.get_modal().is_empty() {
            u.set_s_paper(paper_index(p.default_paper));
            u.set_s_size(PageSize::ALL.iter().position(|s| *s == p.default_page_size).unwrap_or(0) as i32);
        }
        a.invoke_sync_palette();
    }

    pub fn push_ui(&mut self) {
        let Some(a) = self.app() else { return };
        let u = a.global::<Ui>();
        let (name, title, text) = match &self.ui.modal {
            None => ("", String::new(), String::new()),
            Some(Modal::Settings(s)) => {
                u.set_settings_section(
                    match s {
                        SettingsSection::Appearance | SettingsSection::Account => SHELL_SECTION.with(|c| c.get()).unwrap_or("appearance"),
                        SettingsSection::NoteEditor | SettingsSection::Handwriting => "editor",
                        SettingsSection::Library => "library",
                        SettingsSection::RecentlyDeleted => "deleted",
                        SettingsSection::About => "about",
                        SettingsSection::Sync => learn_ui::settings_section_override().unwrap_or("sync"),
                    }
                    .into(),
                );
                ("settings", String::new(), String::new())
            }
            Some(Modal::About) => {
                u.set_settings_section("about".into());
                ("settings", String::new(), String::new())
            }
            Some(Modal::EditFolder { .. }) => ("edit-folder", u.get_d_title().to_string(), String::new()),
            Some(Modal::RenameNote { .. }) => ("rename-note", u.get_d_title().to_string(), String::new()),
            Some(Modal::EditTags { .. }) => ("tags", String::new(), String::new()),
            Some(Modal::DeleteNotes { ids }) => {
                if self.lib.collection == Collection::Trash {
                    ("purge", if ids.len() == 1 { tr("web-dialogs-supprimer-definitivement-note") } else { tr1("desktop-app-supprimer-definitivement-notes", ids.len()) }, tr("ios-library-cette-action-est-irreversible"))
                } else {
                    ("delete-notes", if ids.len() == 1 { tr("desktop-app-supprimer-note") } else { tr1("desktop-app-supprimer-notes", ids.len()) }, tr("desktop-app-notes-restent-30-jours-supprimees"))
                }
            }
            Some(Modal::DeleteFolder { id }) => {
                let n = self.lib.folder_delete_count(id);
                let t = self.lib.organizer(id).map(|o| o.title.clone()).unwrap_or_default();
                ("delete-folder", tr1("desktop-app-supprimer", &t), tr1("desktop-app-dossier-ses-sous-dossiers-note", n))
            }
            Some(Modal::MoveNotes { ids }) => ("move-notes", if ids.len() == 1 { tr("desktop-app-deplacer-note-vers") } else { tr1("desktop-app-deplacer-notes-vers", ids.len()) }, String::new()),
            Some(Modal::EmptyTrash) => ("empty-trash", tr("ios-library-vider-corbeille"), tr("desktop-app-toutes-notes-supprimees-seront-effacees")),
            Some(Modal::PaperPicker) => ("paper", String::new(), String::new()),
            Some(Modal::LayoutSwitch { to }) => (
                match to {
                    Layout::Paged => "layout-paged",
                    Layout::Pageless => "layout-pageless",
                    Layout::Whiteboard => "layout-whiteboard",
                },
                String::new(),
                String::new(),
            ),
            Some(Modal::CustomiseToolbox) => ("customise", String::new(), String::new()),
            Some(Modal::Export { .. }) => ("export", u.get_d_title().to_string(), u.get_d_text().to_string()),
            Some(Modal::Error { title, message }) => ("error", title.clone(), message.clone()),
            Some(Modal::NewFolder { parent, kind }) => {
                let label = match kind {
                    OrganizerKind::Subject => "ios-library-nouveau-sujet",
                    OrganizerKind::Divider => "ios-library-nouveau-separateur",
                    OrganizerKind::Folder if parent.is_some() => "web-library-nouveau-sous-dossier",
                    OrganizerKind::Folder => "ios-library-nouveau-dossier",
                };
                let parent = parent.as_deref().and_then(|id| self.lib.organizer(id)).map(|o| o.title.as_str());
                u.set_d_target(parent.unwrap_or_default().into());
                ("new-folder", tr(label), String::new())
            }
            Some(Modal::NoteSwitcher) => ("switcher", String::new(), String::new()),
            Some(Modal::Templates { .. }) => ("templates", String::new(), String::new()),
        };
        u.set_modal(name.into());
        if !title.is_empty() || name == "error" {
            u.set_d_title(title.into());
        }
        if !text.is_empty() || name == "error" || name.starts_with("delete") || name == "purge" || name == "empty-trash" {
            u.set_d_text(text.into());
        }
        let e = a.global::<Ed>();
        let pop = match &self.ui.popover {
            Some(Popover::ToolStyle { tool }) => match self.pane().and_then(|p| p.ed.toolbox.get(*tool)).map(|t| t.kind) {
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
            Some(Popover::Stickers) => "stickers",
            _ => "",
        };
        e.set_popover(pop.into());
        u.set_focus_mode(self.ui.focus_mode);
        e.set_presenting(self.ui.presenting.is_some());
        e.set_present_mode(match self.ui.presenting {
            Some(nb_app::ui_state::PresentMode::Right) => 1,
            _ => 0,
        });
        phase2::sync_presenter(self);
    }

    pub fn push_editor(&mut self) {
        let Some(a) = self.app() else { return };
        let e = a.global::<Ed>();
        let icons = a.global::<Icons>();
        let now = mono_ms();
        let split = self.panes[1].is_some();
        e.set_split(split);
        e.set_focused_pane(self.focused as i32);
        if let Some(p) = self.panes[0].as_ref() {
            e.set_title_a(p.ed.title().into());
        }
        if let Some(p) = self.panes[1].as_ref() {
            e.set_title_b(p.ed.title().into());
        }
        phase2::push_tabs(self, &e);
        // Assets en cours de téléchargement : repères sur les pages et dans le panneau audio.
        let mut missing = Vec::new();
        let mut audio_missing = false;
        for (i, p) in self.panes.iter().enumerate() {
            if let Some(p) = p {
                let (m, au) = engines_ui::missing_items(p, i);
                missing.extend(m);
                audio_missing |= au && i == self.focused;
            }
        }
        sync_model(e.get_missing_items(), missing, |m| e.set_missing_items(m));
        e.set_audio_missing(audio_missing);
        // Texte en cours d'édition (curseur, barre de mise en forme, menus).
        text_ui::push_text(self, &a);

        let Some(p) = self.pane() else { return };
        let ed = &p.ed;
        if e.get_title().as_str() != ed.title() {
            e.set_title(ed.title().into());
        }
        e.set_can_undo(ed.can_undo());
        e.set_can_redo(ed.can_redo());
        e.set_can_paste(ed.can_paste());
        e.set_favorite(self.lib.is_favorite(&nb_app::types::id_of(ed.note_id)));
        e.set_layout(match ed.layout {
            Layout::Paged => 0,
            Layout::Pageless => 1,
            Layout::Whiteboard => 2,
        });
        // Boîte à outils.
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
        sync_model(e.get_tools(), tools, |m| e.set_tools(m));
        e.set_active_tool(tb.active as i32);
        e.set_active_kind(kind_str(tb.active_kind()).into());
        e.set_dock(match tb.dock {
            nb_app::toolbox::Dock::Top | nb_app::toolbox::Dock::Floating { .. } => 0,
            nb_app::toolbox::Dock::Bottom => 1,
            nb_app::toolbox::Dock::Left => 2,
            nb_app::toolbox::Dock::Right => 3,
        });
        // Style de l'outil visé (actif s'il trace, sinon surligneur).
        let target = tb.ink_target().and_then(|id| tb.get(id)).cloned();
        if let Some(t) = &target {
            e.set_style_label(t.label.as_str().into());
            e.set_style_color(slint_color(t.style.color));
            e.set_hex(t.style.color.to_hex().trim_start_matches('#').into());
            e.set_style_width(nb_ink::constants::nearest_width_step(t.style.width) as i32);
            e.set_style_stroke(t.style.stroke as i32);
            e.set_style_stabilization(nb_app::toolbox::STABILIZATION.iter().position(|s| (*s - t.style.stabilization).abs() < 0.01).unwrap_or(1) as i32);
            e.set_style_has_stroke(matches!(t.kind, ToolKind::Pen | ToolKind::Highlighter));
            sync_model(e.get_presets(), t.presets.iter().map(|p| crate::PresetItem { color: slint_color(p.color), width: p.width }).collect::<Vec<_>>(), |m| e.set_presets(m));
        } else {
            sync_model(e.get_presets(), Vec::<crate::PresetItem>::new(), |m| e.set_presets(m));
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
        sync_model(e.get_recent_colors(), self.lib.prefs.recent_colors().into_iter().map(slint_color).collect::<Vec<_>>(), |m| e.set_recent_colors(m));
        // Pages, zoom, navigateur.
        let cur = ed.current_page();
        let pages: Vec<crate::PageItem> = ed.pages
                .iter()
                .map(|pg| {
                    let thumb = self.page_thumbs.get(&pg.index).cloned();
                    crate::PageItem { index: pg.index as i32, paper: paper_index(pg.paper), size: format!("{:?}", pg.size).into(), bookmarked: pg.bookmarked, current: pg.index == cur, has_thumb: thumb.is_some(), thumb: thumb.unwrap_or_default(), loading: self.page_thumbs_pending.contains(&pg.index) }
                })
                .collect::<Vec<_>>();
        sync_model(e.get_pages(), pages, |m| e.set_pages(m));
        e.set_current_page(cur as i32);
        e.set_navigator_visible(ed.navigator_visible(now, false));
        let pct = ed.zoom_percent();
        e.set_zoom_label(format!("{} %", pct.round() as i32).into());
        e.set_can_zoom_in(nb_app::zoom::can_step(pct, 1));
        e.set_can_zoom_out(nb_app::zoom::can_step(pct, -1));
        e.set_page_manager(self.ui.page_manager_open);
        // Sélection (pendant un rognage : au-dessus de l'image entière).
        e.set_sel_image(ed.selected_image().is_some());
        e.set_sel_graph(ed.selected_graph_any());
        e.set_cropping(ed.crop.is_some());
        let crop_box = ed.overlay().crop.map(|c| {
            let mut r = nb_ink::Rect::EMPTY;
            for q in c.full {
                r.include(q);
            }
            r
        });
        match crop_box.or_else(|| ed.selection_bounds()) {
            Some(b) if !ed.is_drawing() => {
                let (x, y) = ed.viewport.doc_to_screen(b.min);
                let (x2, _) = ed.viewport.doc_to_screen(b.max);
                let pane_x = if self.focused == 1 { a.get_pane_a_w() + 8.0 } else { 0.0 };
                e.set_selection_menu(true);
                e.set_sel_x(pane_x + (x + x2) * 0.5 - 170.0);
                e.set_sel_y(y - 56.0);
            }
            _ => e.set_selection_menu(false),
        }
        e.set_banner(ed.banner.as_ref().filter(|b| b.until_ms > now).map(|b| b.text.clone()).unwrap_or_default().into());
        // Personnalisation.
        if let Some((v, h)) = tb.customise_lists() {
            let row = |i: usize, t: &nb_app::toolbox::ToolInstance, hidden: bool| crate::CustomRow { index: i as i32, label: t.label.as_str().into(), icon: tool_icon(&icons, t.kind), color: slint_color(t.style.color), can_duplicate: t.kind.can_duplicate(), hidden };
            sync_model(e.get_custom_visible(), v.iter().enumerate().map(|(i, t)| row(i, t, false)).collect::<Vec<_>>(), |m| e.set_custom_visible(m));
            sync_model(e.get_custom_hidden(), h.iter().enumerate().map(|(i, t)| row(i, t, true)).collect::<Vec<_>>(), |m| e.set_custom_hidden(m));
        }
    }

    fn release(&mut self) {
        for i in 0..2 {
            if let Some(p) = self.panes[i].take() {
                self.close_pane(p);
            }
        }
        if let Some(a) = self.app() {
            a.global::<Ed>().set_page_a(Image::default());
            a.global::<Ed>().set_page_b(Image::default());
        }
        self.gpu = None;
    }
}

// ------------------------------------------------------------------ ouverture d'une fenêtre

/// Branche les textes de l'interface (`Tr.t`) sur nb_app::i18n.
/// Valeur d'un message : les entiers passent en nombres (pluriels Fluent), le reste en texte
/// (numéros de version, chemins, titres).
fn tr_arg(s: &str) -> nb_app::i18n::Arg {
    match s.trim().parse::<i64>() {
        Ok(n) => nb_app::i18n::Arg::Num(n as f64),
        Err(_) => nb_app::i18n::Arg::Str(s.to_string()),
    }
}

/// Texte localisé de la coquille (catalogue nb-i18n : clés `desktop-…` et clés communes).
pub(crate) fn tr(key: &str) -> String {
    nb_app::i18n::t(key)
}

/// Message avec une valeur `{ $a }`.
pub(crate) fn tr1(key: &str, a: impl std::fmt::Display) -> String {
    nb_app::i18n::t_args(key, &[("a", tr_arg(&a.to_string()))])
}

/// Message avec deux valeurs `{ $a }`, `{ $b }`.
pub(crate) fn tr2(key: &str, a: impl std::fmt::Display, b: impl std::fmt::Display) -> String {
    nb_app::i18n::t_args(key, &[("a", tr_arg(&a.to_string())), ("b", tr_arg(&b.to_string()))])
}

pub fn install_tr(g: &crate::Tr) {
    g.on_lookup(|key| nb_app::i18n::t(&key).into());
    g.on_lookup_args(|key, a, b, c| nb_app::i18n::t_args(&key, &[("a", tr_arg(&a)), ("b", tr_arg(&b)), ("c", tr_arg(&c))]).into());
    g.set_rev(g.get_rev().max(0));
}

/// Langue enregistrée (« dowzeNote.locale »), appliquée au lancement ; français par défaut.
fn apply_saved_locale(lib: &LibraryController<Store>) {
    let tag = lib.store.setting("dowzeNote.locale").ok().flatten().and_then(|b| String::from_utf8(b).ok()).unwrap_or_else(|| "fr".into());
    nb_app::i18n::set_locale(&tag);
}

/// Change la langue de toutes les fenêtres : catalogues, textes Slint (`Tr.rev`), vues de nb-app.
fn change_locale(tag: &str) {
    let got = nb_app::i18n::set_locale(tag);
    WINDOWS.with(|ws| {
        for w in ws.borrow().iter() {
            let mut win = w.borrow_mut();
            let _ = win.lib.store.set_setting("dowzeNote.locale", got.as_bytes());
            if let Some(a) = win.app() {
                let tr = a.global::<crate::Tr>();
                tr.set_rev(tr.get_rev() + 1);
                a.global::<Ui>().set_locale(got.into());
            }
            win.push_all();
            recognize_ui::push(&win);
            sys_ui::push_settings(&win);
            engines_ui::push_sync(&win);
            win.request_redraw();
        }
    });
    // Vues des autres panneaux (textes produits par Rust) reconstruites dans la nouvelle langue.
    let all: Vec<Rc<RefCell<Win>>> = WINDOWS.with(|ws| ws.borrow().clone());
    for w in &all {
        learn_ui::push(w, true);
        billing_ui::push_all(w);
    }
    calendar_ui::push_all();
}

fn build_window(opts: &Options) -> Result<(AppWindow, Rc<RefCell<Win>>), slint::PlatformError> {
    let app = AppWindow::new()?;
    install_tr(&app.global::<crate::Tr>());
    let lib = LibraryController::new(client()).map_err(|e| slint::PlatformError::Other(e.to_string()))?;
    apply_saved_locale(&lib);
    app.global::<Ui>().set_locale(nb_app::i18n::locale().into());
    let pdf = PdfService::new();
    let win = Rc::new(RefCell::new(Win {
        app: app.as_weak(),
        lib,
        ui: UiState::default(),
        panes: [None, None],
        focused: 0,
        pdf,
        text: Rc::new(nb_app::text::TextService::new()),
        text_model: Rc::new(VecModel::default()),
        gpu: None,
        thumbs: HashMap::new(),
        page_thumbs: HashMap::new(),
        page_thumbs_pending: HashSet::new(),
        page_thumbs_key: None,
        page_thumbs_at: -1.0e9,
        toast_until: 0.0,
        frames: 0,
        exit_after_first_frame: opts.exit_after_first_frame,
        last_frame: 0.0,
        frame_ms: 0.0,
        tabs: Default::default(),
        stickers: Default::default(),
        presenter: None,
        drops: Rc::new(RefCell::new(Vec::new())),
        temp_eraser: None,
        swallow: false,
    }));
    init_static(&app);
    app.global::<Ed>().set_text_boxes(ModelRc::from(win.borrow().text_model.clone()));
    wire(&app, &win);
    audio_ui::wire(&app, &win);
    transcribe_ui::wire(&app, &win);
    Ok((app, win))
}

pub fn open_window(note: Option<String>, opts: &Options) -> Result<Rc<RefCell<Win>>, slint::PlatformError> {
    let (app, win) = build_window(opts)?;
    crate::input::install();
    crate::input::install_for_window(app.window());
    phase2::install_drop(&app, &win);
    install_renderer(&app, &win);
    win.borrow_mut().push_all();
    if let Some(id) = note {
        win.borrow_mut().open_note(&id, 0);
    }
    app.show()?;
    WINDOWS.with(|w| w.borrow_mut().push(win.clone()));
    // Diffusions du stockage (autres fenêtres) et toasts.
    let weak = Rc::downgrade(&win);
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(150), move || {
        let Some(w) = weak.upgrade() else { return };
        poll(&w);
    });
    std::mem::forget(timer);
    {
        let weak = Rc::downgrade(&win);
        app.window().on_close_requested(move || {
            // Dernière fenêtre pendant une capture : confirmation (ou refus pendant l'écriture).
            if let Some(w) = weak.upgrade() {
                if !audio_ui::may_close(&mut w.borrow_mut()) {
                    return slint::CloseRequestResponse::KeepWindowShown;
                }
            }
            if let Some(w) = weak.upgrade() {
                w.borrow_mut().release();
                WINDOWS.with(|ws| ws.borrow_mut().retain(|x| !Rc::ptr_eq(x, &w)));
            }
            // Avec l'icône de la barre des menus, l'app continue sans fenêtre (spec 46 §4.1).
            if WINDOWS.with(|ws| ws.borrow().is_empty()) && !sys_ui::tray_active() {
                let _ = slint::quit_event_loop();
            }
            slint::CloseRequestResponse::HideWindow
        });
    }
    Ok(win)
}

fn poll(w: &Rc<RefCell<Win>>) {
    let dropped: Vec<std::path::PathBuf> = std::mem::take(&mut *w.borrow().drops.borrow_mut());
    if !dropped.is_empty() {
        phase2::import_dropped(w, dropped);
    }
    let mut win = w.borrow_mut();
    // Ops émises hors d'une action (horloges : audio, synchronisation) : remises aux autres vues.
    win.fan_out_views();
    let events = win.lib.store.poll_events();
    let mut lib_changed = false;
    for ev in events {
        match ev {
            StoreEvent::LibraryChanged | StoreEvent::ThumbnailUpdated(_) => lib_changed = true,
            StoreEvent::OpsAppended { note, ops } => {
                let store = &win.lib.store as *const StoreClient;
                for p in win.panes.iter_mut().flatten() {
                    if p.ed.note_id == note {
                        // SAFETY : `store` est un champ de `win`, distinct des panneaux empruntés.
                        p.ed.receive_remote(unsafe { &*store }, ops.clone());
                    }
                }
                win.request_redraw();
            }
        }
    }
    if lib_changed {
        win.thumbs.clear();
        let _ = win.lib.reload();
        win.push_library();
    }
    let now = mono_ms();
    if win.toast_until > 0.0 && now > win.toast_until {
        win.toast_until = 0.0;
        if let Some(a) = win.app() {
            a.global::<Ui>().set_toast("".into());
        }
    }
    // Navigateur de pages et bandeau : masquage temporisé.
    if let Some(a) = win.app() {
        if let Some(p) = win.pane() {
            let nv = p.ed.navigator_visible(now, false);
            let banner = p.ed.banner.as_ref().is_some_and(|b| b.until_ms > now);
            let e = a.global::<Ed>();
            if e.get_navigator_visible() != nv {
                e.set_navigator_visible(nv);
            }
            if !banner && !e.get_banner().is_empty() {
                e.set_banner("".into());
            }
        }
    }
    drop(win);
    engines_ui::tick(w);
    learn_ui::tick(w);
    calendar_ui::tick(w);
    billing_ui::tick(w);
    recognize_ui::tick(w);
}

fn init_static(app: &AppWindow) {
    let e = app.global::<Ed>();
    let pal: Vec<slint::Color> = (0..5).flat_map(|shade| (0..14).map(move |hue| (hue, shade))).map(|(h, s)| slint_color(Color::from_ink(nb_ink::color::palette_color(h, s)))).collect();
    e.set_palette(ModelRc::new(VecModel::from(pal)));
    e.set_compact_palette(ModelRc::new(VecModel::from(nb_ink::constants::COMPACT_PALETTE.iter().map(|c| slint_color(Color::from_u24(*c))).collect::<Vec<_>>())));
    e.set_width_labels(ModelRc::new(VecModel::from(WIDTH_LABELS.iter().map(|s| SharedString::from(*s)).collect::<Vec<_>>())));
    e.set_widths(ModelRc::new(VecModel::from(nb_ink::WIDTH_STEPS.iter().map(|w| w.1).collect::<Vec<_>>())));
    e.set_eraser_sizes(ModelRc::new(VecModel::from(nb_ink::constants::ERASER_SIZES.iter().map(|s| SharedString::from(format!("{s}"))).collect::<Vec<_>>())));
    app.global::<Ui>().set_version(env!("CARGO_PKG_VERSION").into());
    app.global::<Ui>().set_feat_transcribe(nb_app::features::TRANSCRIBE);
    app.global::<Ui>().set_feat_recognize(nb_app::features::RECOGNIZE);
    e.set_slash_items(ModelRc::new(VecModel::from(nb_app::text::slash_commands().iter().map(|(_, l)| SharedString::from(*l)).collect::<Vec<_>>())));
}

// ------------------------------------------------------------------ rendu wgpu

fn install_renderer(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let weak = Rc::downgrade(win);
    let res = app.window().set_rendering_notifier(move |state, api| {
        if std::env::var_os("DOWZE_NOTE_DEBUG").is_some() {
            eprintln!("notifier {state:?} {api:?}");
        }
        let Some(w) = weak.upgrade() else { return };
        let Ok(mut win) = w.try_borrow_mut() else {
            if std::env::var_os("DOWZE_NOTE_DEBUG").is_some() {
                eprintln!("fenêtre occupée");
            }
            return;
        };
        match (state, api) {
            (slint::RenderingState::RenderingSetup, slint::GraphicsAPI::WGPU30 { device, queue, .. }) => {
                win.gpu = Some((device.clone(), queue.clone()));
            }
            (slint::RenderingState::BeforeRendering, _) => render_panes(&mut win),
            (slint::RenderingState::AfterRendering, _) => {
                win.frames += 1;
                let now = mono_ms();
                if win.last_frame > 0.0 {
                    win.frame_ms = win.frame_ms * 0.9 + (now - win.last_frame) as f32 * 0.1;
                }
                win.last_frame = now;
                if win.frames == 1 && win.exit_after_first_frame {
                    println!("{{\"first_frame_ms\": {:.1}}}", now);
                    let _ = slint::quit_event_loop();
                }
            }
            _ => {}
        }
    });
    if let Err(e) = res {
        eprintln!("rendu wgpu indisponible : {e:?}");
    }
}

pub fn render_panes(win: &mut Win) {
    let Some(a) = win.app() else { return };
    // La présentation recopie chaque image du présentateur.
    if let Some(p) = &win.presenter {
        p.window.window().request_redraw();
    }
    if a.global::<Ui>().get_screen() != 1 {
        return;
    }
    let Some((device, queue)) = win.gpu.clone() else {
        if std::env::var_os("DOWZE_NOTE_DEBUG").is_some() {
            eprintln!("rendu : pas de périphérique wgpu");
        }
        return;
    };
    let scale = a.window().scale_factor();
    if std::env::var_os("DOWZE_NOTE_DEBUG").is_some() {
        eprintln!("rendu : panneaux {:?} échelle {scale}", (a.get_pane_a_w(), a.get_pane_a_h()));
    }
    let sizes = [(a.get_pane_a_w(), a.get_pane_a_h()), (a.get_pane_b_w(), a.get_pane_b_h())];
    let now = mono_ms();
    let dark = a.global::<Ui>().get_dark();
    let mut animate = false;
    let mut view_changed = false;
    let mut stats = String::new();
    let fm = win.frame_ms;
    let pdf = win.pdf.clone();
    let text = win.text.clone();
    for (i, slot) in win.panes.iter_mut().enumerate() {
        let Some(p) = slot.as_mut() else { continue };
        let (w, h) = sizes[i];
        if w < 2.0 || h < 2.0 {
            continue;
        }
        let vr = p.ed.view_revision;
        p.ed.resize(w, h);
        view_changed |= p.ed.view_revision != vr;
        let px = ((w * scale).round() as u32, (h * scale).round() as u32);
        let canvas = p.canvas.get_or_insert_with(|| new_canvas(&device, &queue, &pdf, &text));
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
            if let Ok(img) = Image::try_from(tex.clone()) {
                if i == 0 {
                    a.global::<Ed>().set_page_a(img);
                } else {
                    a.global::<Ed>().set_page_b(img);
                }
            }
            p.target = Some((tex, view, px));
        }
        animate |= p.ed.tick(now);
        let t0 = std::time::Instant::now();
        // Relecture synchronisée de l'audio (note affichée) : encre future atténuée, trait en
        // cours révélé progressivement.
        animate |= audio_ui::replay(&p.ed, canvas);
        let (_, view, _) = p.target.as_ref().unwrap();
        let st = canvas.render(view, px, scale, &p.ed, now);
        animate |= canvas.pending(&p.ed, px, scale) || st.tiles_pending > 0;
        if i == 0 {
            stats = format!(
                "{:4.1} i/s · rendu {:4.2} ms · tuiles {}/{} · zoom {:.0} %",
                if fm > 0.0 { 1000.0 / fm } else { 0.0 },
                t0.elapsed().as_secs_f32() * 1000.0,
                st.tiles_rendered,
                st.tiles_visible,
                p.ed.zoom_percent()
            );
        }
    }
    a.global::<Ed>().set_stats(stats.into());
    // Gestionnaire de pages ouvert : vignettes rendues du contenu, refaites au plus toutes les
    // 800 ms quand la note change.
    if win.ui.page_manager_open {
        let f = win.focused;
        let at = win.page_thumbs_at;
        let mut fresh: Option<(HashMap<usize, Image>, HashSet<usize>)> = None;
        let mut key = None;
        if let Some(p) = win.panes[f].as_mut() {
            let k = (p.ed.note_id, p.ed.note.log().len(), p.ed.pages.len());
            if (win.page_thumbs_key != Some(k) || !win.page_thumbs_pending.is_empty()) && now - at > 800.0 {
                if let Some(c) = p.canvas.as_mut() {
                    let mut m = HashMap::new();
                    let mut pending = HashSet::new();
                    for i in 0..p.ed.pages.len().min(60) {
                        match c.begin_thumbnail(&p.ed, nb_app::canvas::ThumbnailArea::Page(i), 200, false) {
                            Some(rb) => {
                                let (w, h) = rb.size();
                                if let Some(rgba) = rb.wait(&device) {
                                    m.insert(i, rgba_image(w, h, &rgba));
                                } else {
                                    pending.insert(i);
                                }
                            }
                            None => {
                                pending.insert(i);
                            }
                        }
                    }
                    fresh = Some((m, pending));
                    key = Some(k);
                }
            }
        }
        if let Some((m, pending)) = fresh {
            win.page_thumbs = m;
            win.page_thumbs_key = pending.is_empty().then_some(key).flatten();
            win.page_thumbs_pending = pending;
            win.page_thumbs_at = now;
            view_changed = true;
        }
    }
    if view_changed {
        // Blocs de texte, sélection et zoom suivent la nouvelle vue.
        win.push_editor();
    }
    if let Some(p) = win.pane() {
        let pct = p.ed.zoom_percent();
        let e = a.global::<Ed>();
        let label: SharedString = format!("{} %", pct.round() as i32).into();
        if e.get_zoom_label() != label {
            e.set_zoom_label(label);
            e.set_can_zoom_in(nb_app::zoom::can_step(pct, 1));
            e.set_can_zoom_out(nb_app::zoom::can_step(pct, -1));
        }
    }
    if animate {
        a.window().request_redraw();
    }
}

/// Rend le clavier aux raccourcis de la fenêtre.
fn request_keys_focus(a: &AppWindow, why: &str) {
    if std::env::var_os("DOWZE_NOTE_DEBUG").is_some() {
        eprintln!("clavier → raccourcis ({why})");
    }
    a.set_focus_request(a.get_focus_request() + 1);
}

// ------------------------------------------------------------------ actions

fn pointer(w: &Rc<RefCell<Win>>, pane: usize, phase: i32, x: f32, y: f32, shift: bool, cmd: bool) {
    let mut win = w.borrow_mut();
    if win.panes[pane].is_none() {
        return;
    }
    if phase == 0 {
        drop(win);
        phase2::set_active(w);
        win = w.borrow_mut();
    }
    // Pipette : le clic prend la couleur au lieu d'écrire.
    if phase == 0 && win.app().is_some_and(|a| a.global::<Ed>().get_eyedropper()) {
        win.swallow = true;
        drop(win);
        phase2::eyedrop(w, pane, x, y);
        return;
    }
    if win.swallow {
        if phase == 2 {
            win.swallow = false;
        }
        return;
    }
    win.focused = pane;
    // Bout gomme du stylet (ou bouton du corps) : gomme le temps d'un trait.
    if phase == 0 && crate::input::eraser_active() {
        if let Some(p) = win.panes[pane].as_mut() {
            if p.ed.toolbox.active_kind() != ToolKind::Eraser {
                let prev = p.ed.toolbox.active;
                p.ed.apply(EditCommand::ActivateTool { kind: "eraser".into() }, mono_ms());
                win.temp_eraser = Some(prev);
            }
        }
    }
    let pen = crate::input::pen_state();
    let (alt, az) = if pen.is_pen { crate::input::tilt_to_angles(pen.tilt) } else { (std::f32::consts::FRAC_PI_2, 0.0) };
    let t = SYNTH_CLOCK.with(|c| match c.get() {
        Some(v) => {
            c.set(Some(v + 8.0));
            v + 8.0
        }
        None => mono_ms(),
    });
    let s = PointerSample {
        x,
        y,
        t,
        pressure: if pen.is_pen { pen.pressure } else { 1.0 },
        altitude: pen.is_pen.then_some(alt),
        azimuth: pen.is_pen.then_some(az),
        kind: if pen.is_pen { PointerKind::Pen } else { PointerKind::Mouse },
        ..Default::default()
    };
    let ph = match phase {
        0 => PointerPhase::Down,
        1 => PointerPhase::Move,
        _ => PointerPhase::Up,
    };
    if ph == PointerPhase::Down {
        win.ui.close_popovers();
    }
    // La taille du panneau est connue de la mise en page même si aucune image n'a été rendue.
    if let Some(a) = win.app() {
        let (w, h) = if pane == 0 { (a.get_pane_a_w(), a.get_pane_a_h()) } else { (a.get_pane_b_w(), a.get_pane_b_h()) };
        if let Some(p) = win.panes[pane].as_mut() {
            p.ed.resize(w, h);
        }
    }
    if ph == PointerPhase::Down && text_ui::math_click(&mut win, pane, x, y) {
        win.push_editor();
        return;
    }
    let was_editing = text_ui::editing(&win);
    let mut ev = PointerEvent::single(ph, s);
    ev.shift = shift;
    ev.command = cmd;
    audio_ui::stamp(&mut win.panes[pane].as_mut().unwrap().ed);
    if win.panes[pane].as_ref().is_some_and(|p| p.ed.toolbox.active_kind() == ToolKind::Hand) {
        audio_ui::hand_pointer(&mut win, pane, phase, x, y);
    }
    let fx = match win.panes[pane].as_mut().unwrap().ed.apply(EditCommand::Pointer { event: ev }, s.t) {
        EditReply::Effect(fx) => fx,
        _ => Default::default(),
    };
    if ph == PointerPhase::Up {
        if let (Some(prev), Some(p)) = (win.temp_eraser.take(), win.panes[pane].as_mut()) {
            p.ed.apply(EditCommand::TapTool { id: prev }, mono_ms());
        }
    }
    if let Some(id) = &fx.new_text_box {
        if std::env::var_os("DOWZE_NOTE_DEBUG").is_some() {
            eprintln!("texte : nouveau bloc {id}");
        }
    }
    if ph == PointerPhase::Down && fx.text_editing {
        win.focused = pane;
        text_ui::focus_text(&win);
    } else if was_editing && !text_ui::editing(&win) {
        if let Some(a) = win.app() {
            request_keys_focus(&a, "fin du texte");
        }
    }
    if let Some(url) = &fx.open_link {
        if let Err(e) = crate::platform::open_url(url) {
            win.toast(&e);
        }
    }
    if ph != PointerPhase::Move || fx.content_changed {
        win.after_edit();
        win.push_ui();
    } else {
        win.request_redraw();
        // Vue (défilement à la main) : navigateur et zoom.
        if win.panes[pane].as_ref().is_some_and(|p| p.ed.toolbox.active_kind() == ToolKind::Hand) {
            win.push_editor();
        }
    }
}

fn tool_tapped(w: &Rc<RefCell<Win>>, id: u32, x: f32, y: f32) {
    let mut win = w.borrow_mut();
    let Some(p) = win.pane_mut() else { return };
    let kind = p.ed.toolbox.get(id).map(|t| t.kind);
    // Même chemin que `AppCore` : 0 activé, 1 plateau, 2 bascule (règle et loupe appliquées).
    let res = match p.ed.apply(EditCommand::TapTool { id }, mono_ms()) {
        EditReply::Effect(fx) => fx.tap.unwrap_or(3),
        _ => 3,
    };
    // Outil Micro de la boîte à outils : enregistrer / arrêter.
    let mut record_toggle = false;
    match res {
        0 => {
            win.ui.on_tool_changed();
            if kind == Some(ToolKind::Insert) {
                win.ui.toggle_popover(Popover::ToolStyle { tool: id });
            }
        }
        1 => win.ui.toggle_popover(Popover::ToolStyle { tool: id }),
        2 => match kind {
            Some(ToolKind::Insert) => win.ui.toggle_popover(Popover::ToolStyle { tool: id }),
            Some(ToolKind::Record) => record_toggle = true,
            _ => {}
        },
        _ => {}
    }
    if let Some(a) = win.app() {
        let e = a.global::<Ed>();
        let off = if a.global::<Ed>().get_page_manager() { 260.0 } else { 0.0 };
        e.set_pop_x(x - 150.0 - off);
        e.set_pop_y(y - 52.0 + 50.0);
    }
    win.save_toolbox();
    win.push_editor();
    win.push_ui();
    win.request_redraw();
    drop(win);
    if record_toggle {
        audio_ui::toggle_record(w);
    }
}

/// Applique une commande d'édition au panneau actif — le même chemin que
/// `AppCore::dispatch(Command::Edit { .. })` pour les autres coquilles. Les erreurs deviennent
/// des toasts.
pub(crate) fn edit(w: &Rc<RefCell<Win>>, cmd: EditCommand) -> EditReply {
    let mut win = w.borrow_mut();
    let r = {
        let pdf = win.pdf.clone();
        let Win { panes, focused, lib, .. } = &mut *win;
        let i = if panes[*focused].is_some() { *focused } else { 0 };
        match panes[i].as_mut() {
            Some(p) => {
                audio_ui::stamp(&mut p.ed);
                // Même chemin que `AppCore::dispatch(Command::Edit)` : stockage et service PDF.
                pdf.load_note_assets(p.ed.note.state(), &lib.store);
                p.ed.apply_services(cmd, mono_ms(), &lib.store, &pdf)
            }
            None => return EditReply::Error { message: tr("web-io-aucune-note-ouverte") },
        }
    };
    if let EditReply::Error { message } = &r {
        let mut c = message.chars();
        let m = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
        win.toast(&m);
    }
    win.after_edit();
    r
}

/// Réglage de style (boîte à outils persistée ; couleur ajoutée aux récentes).
fn style(w: &Rc<RefCell<Win>>, cmd: EditCommand, record_color: Option<Color>) {
    edit(w, cmd);
    let mut win = w.borrow_mut();
    if let Some(c) = record_color {
        win.lib.prefs.push_recent_color(c);
    }
    win.save_toolbox();
    win.push_editor();
}

/// Insère des images (PNG, JPEG, GIF, WebP) dans la note du panneau actif.
fn insert_images(w: &Rc<RefCell<Win>>) {
    let Some(paths) = rfd::FileDialog::new().set_title(tr("desktop-app-inserer-image")).add_filter(tr("desktop-learn-images"), &["png", "jpg", "jpeg", "gif", "webp"]).pick_files() else { return };
    let mut win = w.borrow_mut();
    for path in paths {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("image").to_string();
        let res = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|bytes| {
            let Win { panes, focused, lib, .. } = &mut *win;
            let i = if panes[*focused].is_some() { *focused } else { 0 };
            match panes[i].as_mut() {
                Some(p) => nb_app::images::insert_image(&mut p.ed, &lib.store, &bytes, &name).map(|_| ()),
                None => Err(tr("desktop-app-aucune-note-ouverte")),
            }
        });
        if let Err(e) = res {
            win.error(&tr1("desktop-app-insertion-impossible", &name), &e);
        }
    }
    win.after_edit();
}

fn import_files(w: &Rc<RefCell<Win>>, into_note: bool) {
    let mut dlg = rfd::FileDialog::new().set_title(tr("desktop-app-importer-encre")).add_filter(tr("desktop-app-documents-images"), &["pdf", "ntb", "note", "docx", "doc", "pptx", "ppt", "odt", "odp", "rtf", "xlsx", "png", "jpg", "jpeg", "gif", "webp"]);
    if into_note {
        dlg = rfd::FileDialog::new().set_title(tr("desktop-app-inserer-pdf-images-pages")).add_filter(tr("desktop-app-pdf-images"), &["pdf", "png", "jpg", "jpeg", "gif", "webp"]);
    }
    let Some(paths) = dlg.pick_files() else { return };
    // Images : une page par image (nb-ntb `images`).
    let (images, paths): (Vec<_>, Vec<_>) = paths.into_iter().partition(|p| matches!(p.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(), Some("png" | "jpg" | "jpeg" | "gif" | "webp")));
    let images: Vec<(String, Vec<u8>)> = images.iter().filter_map(|p| Some((p.file_name()?.to_str()?.to_string(), std::fs::read(p).ok()?))).collect();
    engines_ui::import_images(w, images, into_note);
    if paths.is_empty() {
        return;
    }
    let mut win = w.borrow_mut();
    if !into_note && !billing_ui::allow(&mut win, nb_app::billing::Gate::CreateNotes { count: paths.len() as i64, owned: 0 }) {
        return;
    }
    let mut last = None;
    for path in paths {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("document").to_string();
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                win.error(&tr("ios-app-import-impossible"), &e.to_string());
                continue;
            }
        };
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let res = if into_note {
            let pdf = win.pdf.clone();
            let Win { panes, focused, lib, .. } = &mut *win;
            let i = if panes[*focused].is_some() { *focused } else { 0 };
            match panes[i].as_mut() {
                Some(p) => pdf.insert_into(&mut p.ed, &lib.store, bytes, &name).map(|n| tr1("desktop-app-page-s", n)),
                None => Err(tr("desktop-app-aucune-note-ouverte")),
            }
        } else {
            match ext.as_str() {
                "pdf" => {
                    let pdf = win.pdf.clone();
                    pdf.import_as_note(&mut win.lib, bytes, &name)
                }
                "ntb" => nb_app::ntb::read_ntb(&bytes, &name).and_then(|imp| nb_app::ntb::store_imported(&mut win.lib, imp)),
                "note" => Err(tr("desktop-app-import-note-compiler-avec-fonction")),
                _ => Err(tr("desktop-app-conversion-office-compiler-avec-fonction")),
            }
        };
        match res {
            Ok(id) => last = Some(id),
            Err(e) => win.error(&tr1("desktop-phase2-import-impossible", &name), &e),
        }
    }
    if into_note {
        win.after_edit();
    } else {
        win.push_library();
        if let Some(id) = last.filter(|s| s.len() == 32) {
            win.toast(&tr("desktop-app-note-importee"));
            let _ = id;
        }
    }
}

fn export_note(w: &Rc<RefCell<Win>>, id: Option<String>, format: &str) {
    let mut win = w.borrow_mut();
    // Note ouverte, sinon ouverte en lecture le temps de l'export.
    let note = match &id {
        Some(i) if win.pane().is_none_or(|p| nb_app::types::id_of(p.ed.note_id) != *i) => {
            let Some(u) = uuid_of(i) else { return };
            let site = NoteStore::allocate_site(&win.lib.store);
            match NoteStore::open_note(&win.lib.store, u, site) {
                Ok(n) => n,
                Err(e) => return win.error(&tr("ios-common-export-impossible"), &e.to_string()),
            }
        }
        _ => match win.pane() {
            Some(p) => {
                let mut n = nb_model::note::Note::new(p.ed.note.header().clone(), p.ed.note.site());
                n.receive_all(p.ed.note.log().iter().cloned());
                n
            }
            None => return,
        },
    };
    let title = note.state().metadata.title.value.clone();
    let title = if title.is_empty() { tr("web-io-note") } else { title };
    let (ext, bytes) = match format {
        "ntb" => ("ntb", nb_app::ntb::write_ntb(&note, None)),
        _ => {
            win.pdf.load_note_assets(note.state(), &win.lib.store);
            ("pdf", win.pdf.export(note.state()))
        }
    };
    match bytes {
        Ok(b) => {
            let Some(path) = rfd::FileDialog::new().set_title(tr("web-library-exporter")).set_file_name(format!("{title}.{ext}")).save_file() else { return };
            match std::fs::write(&path, b) {
                Ok(_) => win.toast(&tr1("desktop-engines-exporte", path.display())),
                Err(e) => win.error(&tr("desktop-engines-ecriture-impossible"), &e.to_string()),
            }
        }
        Err(e) => win.error(&tr("ios-common-export-impossible"), &e),
    }
}

/// Raccourcis clavier hors menu (lettres d'outils, ⌘1…⌘9, Suppr, flèches, Échap).
fn key(w: &Rc<RefCell<Win>>, text: &str, shift: bool, cmd: bool, alt: bool) -> bool {
    let mut win = w.borrow_mut();
    let editor = win.app().is_some_and(|a| a.global::<Ui>().get_screen() == 1) && win.pane().is_some();
    let now = mono_ms();
    let ch = text.chars().next().unwrap_or('\0');
    if text == "\u{1b}" {
        if let Some(a) = win.app() {
            if a.global::<Ed>().get_eyedropper() {
                a.global::<Ed>().set_eyedropper(false);
                return true;
            }
        }
        if !win.ui.escape() {
            if let Some(p) = win.pane_mut() {
                p.ed.clear_selection();
            }
        }
        win.push_ui();
        win.push_editor();
        return true;
    }
    if !editor {
        return false;
    }
    // Audio : ⌘R enregistrer / arrêter, Espace lecture-pause (note avec audio), ⌘⇧← / ⌘⇧→ ±10 s.
    if let Some(cmd_audio) = audio_ui::key(&win, ch, shift, cmd, alt) {
        drop(win);
        audio_ui::key_command(w, cmd_audio);
        return true;
    }
    // Windows : Ctrl+Y rétablit (en plus de Ctrl+Maj+Z).
    if cfg!(windows) && cmd && !shift && (ch == 'y' || ch == 'Y' || ch == '\u{19}') {
        drop(win);
        edit(w, EditCommand::Redo);
        return true;
    }
    let handled = {
        let p = win.pane_mut().unwrap();
        match (ch, cmd, alt) {
            ('1'..='9', true, false) => {
                let ok = p.ed.toolbox.shortcut(ch as usize - '0' as usize);
                p.ed.tool_changed();
                ok
            }
            (c, false, false) if c.is_ascii_alphabetic() => {
                let ok = p.ed.toolbox.letter_shortcut(c, shift || c.is_ascii_uppercase());
                if ok {
                    p.ed.tool_changed();
                }
                ok
            }
            ('\u{7f}' | '\u{8}', _, _) => p.ed.delete_selection(),
            ('\u{f700}', _, _) => {
                p.ed.scroll_by(0.0, -nb_app::editor::KEY_SCROLL_PX, now);
                true
            }
            ('\u{f701}', _, _) => {
                p.ed.scroll_by(0.0, nb_app::editor::KEY_SCROLL_PX, now);
                true
            }
            ('\u{f72c}', _, _) => {
                p.ed.page_step(-1, now);
                true
            }
            ('\u{f72d}', _, _) => {
                p.ed.page_step(1, now);
                true
            }
            _ => false,
        }
    };
    if handled {
        win.ui.on_tool_changed();
        win.save_toolbox();
        win.after_edit();
        win.push_ui();
    }
    handled
}

fn menu(w: &Rc<RefCell<Win>>, cmd: &str) {
    let opts = Options::default();
    let editor = w.borrow().pane().is_some() && w.borrow().app().is_some_and(|a| a.global::<Ui>().get_screen() == 1);
    match cmd {
        "new-note" => {
            w.borrow_mut().new_note(false);
        }
        "record-note" => {
            // Nouvelle note qui démarre aussitôt l'enregistrement (écran 26 §2).
            let created = w.borrow_mut().new_note(false).is_some();
            if created {
                audio_ui::toggle_record(w);
            }
        }
        "new-window" => {
            let _ = open_window(None, &opts);
        }
        "import" => import_files(w, false),
        "export" => {
            let mut win = w.borrow_mut();
            if let Some(p) = win.pane() {
                let id = nb_app::types::id_of(p.ed.note_id);
                let t = p.ed.title();
                if let Some(a) = win.app() {
                    a.global::<Ui>().set_d_title(t.into());
                    a.global::<Ui>().set_d_text("pdf".into());
                }
                win.ui.open_modal(Modal::Export { id });
                win.push_ui();
            }
        }
        "switcher" => phase2::ui_action(w, "switcher"),
        "print" if editor => phase2::ui_action(w, "print"),
        "export-images" if editor => phase2::export_images(w, None, "png"),
        "focus-mode" if editor => phase2::ed_action(w, "focus-mode"),
        "present" if editor => phase2::ed_action(w, "present"),
        "settings" => {
            let mut win = w.borrow_mut();
            win.ui.open_settings();
            win.push_ui();
        }
        "about" => {
            let mut win = w.borrow_mut();
            win.ui.open_modal(Modal::About);
            win.push_ui();
        }
        "close-window" => {
            if !audio_ui::may_close(&mut w.borrow_mut()) {
                return;
            }
            if let Some(a) = w.borrow().app() {
                let _ = a.hide();
            }
            let mut win = w.borrow_mut();
            win.release();
            drop(win);
            WINDOWS.with(|ws| ws.borrow_mut().retain(|x| !Rc::ptr_eq(x, w)));
            if WINDOWS.with(|ws| ws.borrow().is_empty()) && !sys_ui::tray_active() {
                let _ = slint::quit_event_loop();
            }
        }
        "theme" => {
            let mut win = w.borrow_mut();
            let dark = win.lib.prefs.theme != nb_app::types::Theme::Dark;
            win.lib.prefs.theme = if dark { nb_app::types::Theme::Dark } else { nb_app::types::Theme::Light };
            win.lib.save_prefs();
            win.push_library();
            win.request_redraw();
        }
        "library" => {
            if editor {
                w.borrow_mut().back_to_library();
            }
        }
        _ if !editor => {}
        "copy" | "cut" | "paste" | "select-all" | "find" if text_ui::menu_text(w, cmd) => {}
        "undo" => {
            edit(w, EditCommand::Undo);
        }
        "redo" => {
            edit(w, EditCommand::Redo);
        }
        "cut" => {
            edit(w, EditCommand::Cut);
        }
        "copy" => {
            edit(w, EditCommand::Copy);
        }
        "paste" => {
            edit(w, EditCommand::Paste { at: None });
        }
        "select-all" => {
            edit(w, EditCommand::ActivateTool { kind: "lasso".into() });
            edit(w, EditCommand::SelectAll);
        }
        "zoom-in" => {
            edit(w, EditCommand::ZoomStep { dir: 1 });
        }
        "zoom-out" => {
            edit(w, EditCommand::ZoomStep { dir: -1 });
        }
        "zoom-reset" => {
            edit(w, EditCommand::ZoomReset);
        }
        "pages" => {
            let mut win = w.borrow_mut();
            win.ui.toggle_page_manager();
            win.push_editor();
        }
        "find" => text_ui::open_find(w),
        _ => {}
    }
}

/// Ouvre la modale d'édition des étiquettes d'une note.
pub(crate) fn open_tags_modal(w: &Rc<RefCell<Win>>, id: &str) {
    let tags = w.borrow().lib.tags_of(id).join(", ");
    let mut win = w.borrow_mut();
    if let Some(a) = win.app() {
        a.global::<Ui>().set_d_tags(tags.into());
    }
    win.ui.open_modal(Modal::EditTags { id: id.to_string() });
    win.push_ui();
}

fn confirm(w: &Rc<RefCell<Win>>, which: &str) {
    let mut win = w.borrow_mut();
    let Some(a) = win.app() else { return };
    let u = a.global::<Ui>();
    let modal = win.ui.modal.clone();
    match (which, modal) {
        ("new-folder", Some(Modal::NewFolder { parent, kind })) => {
            let name = u.get_d_text();
            if name.trim().is_empty() {
                u.set_d_text(SharedString::default());
                return;
            }
            if parent.as_deref().is_some_and(|id| win.lib.organizer(id).is_none()) {
                return win.error(&tr("web-core-creation-impossible"), &tr("library-folder-not-found"));
            }
            match win.lib.create_named_folder(parent.as_deref(), kind, &name) {
                Ok(Some(id)) => win.lib.open_folder(&id),
                Ok(None) => return win.error(&tr("web-core-creation-impossible"), &tr("library-folder-too-deep")),
                Err(e) => return win.error(&tr("web-core-creation-impossible"), &e.to_string()),
            }
        }
        ("edit-folder", Some(Modal::EditFolder { id })) => {
            let emoji = u.get_d_emoji().to_string();
            let _ = win.lib.edit_folder(&id, &u.get_d_title(), Some(hex_of(u.get_d_color())), (!emoji.trim().is_empty()).then_some(emoji));
        }
        ("rename-note", Some(Modal::RenameNote { id })) => {
            let t = u.get_d_title().to_string();
            let _ = win.lib.rename_note(&id, &t);
            for p in win.panes.iter_mut().flatten() {
                if nb_app::types::id_of(p.ed.note_id) == id {
                    p.ed.set_title(&t);
                }
            }
        }
        ("tags", Some(Modal::EditTags { id })) => {
            let _ = win.lib.set_tags(&id, &u.get_d_tags());
        }
        ("delete-notes", Some(Modal::DeleteNotes { ids })) => {
            if let Some(m) = ids.iter().find_map(|id| audio_ui::delete_blocked(id)) {
                win.toast(&m);
                return;
            }
            let _ = win.lib.trash(&ids);
            win.lib.set_select_mode(false);
        }
        ("purge", Some(Modal::DeleteNotes { ids })) => {
            if let Some(m) = ids.iter().find_map(|id| audio_ui::delete_blocked(id)) {
                win.toast(&m);
                return;
            }
            let _ = win.lib.purge(&ids);
        }
        ("delete-folder", Some(Modal::DeleteFolder { id })) => {
            let _ = win.lib.delete_folder(&id);
        }
        ("empty-trash", _) => {
            let _ = win.lib.empty_trash();
        }
        ("move-notes", Some(Modal::MoveNotes { ids })) => {
            let t = u.get_d_target().to_string();
            let _ = win.lib.move_notes(&ids, (!t.is_empty()).then_some(t.as_str()));
        }
        ("paper-page" | "paper-all", _) => {
            let paper = PaperKind::ALL[u.get_s_paper().clamp(0, 3) as usize];
            let size = PageSize::ALL[u.get_s_size().clamp(0, 3) as usize];
            if let Some(p) = win.pane_mut() {
                let page = (which == "paper-page").then(|| p.ed.current_page() as u32);
                let pi = PaperKind::ALL.iter().position(|k| *k == paper).unwrap_or(1) as u8;
                let si = PageSize::ALL.iter().position(|k| *k == size).unwrap_or(0) as u8;
                p.ed.apply(EditCommand::SetPaper { page, paper: pi, size: si }, mono_ms());
            }
        }
        (l, Some(Modal::LayoutSwitch { to })) if l.starts_with("layout") => {
            if let Some(p) = win.pane_mut() {
                let layout = match to {
                    Layout::Paged => 0,
                    Layout::Pageless => 1,
                    Layout::Whiteboard => 2,
                };
                p.ed.apply(EditCommand::SetLayout { layout }, mono_ms());
            }
            let msg = match to {
                Layout::Paged => tr("desktop-app-disposition-paginee-appliquee"),
                Layout::Pageless => tr("desktop-app-disposition-sans-pages-appliquee"),
                Layout::Whiteboard => tr("desktop-app-tableau-blanc-applique"),
            };
            win.toast(&msg);
        }
        ("export", Some(Modal::Export { id })) => {
            let fmt = u.get_d_text().to_string();
            win.ui.close_modal();
            win.push_ui();
            drop(win);
            if fmt == "png" || fmt == "jpeg" {
                // Rendu par nb-render (note ouverte), sinon par le PDF exporté.
                if !engines_ui::export_images_rendered(w, Some(&id), &fmt) {
                    phase2::export_images(w, Some(id), &fmt);
                }
            } else if matches!(fmt.as_str(), "md" | "rtf" | "txt") {
                engines_ui::export_text(w, Some(id), &fmt);
            } else {
                export_note(w, Some(id), &fmt);
            }
            return;
        }
        _ => {}
    }
    win.ui.close_modal();
    win.after_edit();
    win.push_all();
}

macro_rules! on {
    ($global:expr, $method:ident, $w:ident, |$($arg:ident),*| $body:expr) => {{
        let weak: Weak<RefCell<Win>> = Rc::downgrade($w);
        $global.$method(move |$($arg),*| {
            let Some($w) = weak.upgrade() else { return Default::default() };
            #[allow(clippy::unused_unit)]
            $body
        });
    }};
}

// Fonctions de la phase 2 (onglets, présentation, pipette, modèles…) : module enfant, après la
// macro `on!` qu'il utilise.
#[path = "phase2.rs"]
mod phase2;
pub use phase2::Presenter;
pub(crate) use phase2::image_bytes_to_ink;
pub(crate) use edit as edit_command;
// Texte dans le canevas (session nb-text, liens, recherche, tableaux, formules).
#[path = "text_ui.rs"]
mod text_ui;
// Recherche, synchronisation, cartes d'étude, formats (moteurs de la phase 2).
#[path = "engines_ui.rs"]
mod engines_ui;
#[path = "audio_ui.rs"]
mod audio_ui;
// Transcription (whisper.cpp sur l'appareil) : onglet du panneau audio, sous-titres en direct.
#[path = "transcribe_ui.rs"]
mod transcribe_ui;
// Learn et IA par le serveur (étude, discussion, MCP, YouTube, conversion Office).
#[path = "learn_ui.rs"]
mod learn_ui;
// Calendrier et réunions (bloc « À venir », cours, syllabus, carte de rappel).
#[path = "calendar_ui.rs"]
mod calendar_ui;

#[path = "billing_ui.rs"]
mod billing_ui;
// Reconnaissance (écriture, OCR, maths) et graphes.
#[path = "recognize_ui.rs"]
mod recognize_ui;
pub use recognize_ui::{demo_math_installed as recognize_demo_math, shot_close as recognize_shot_close, shot_model_dialog as recognize_shot_model_dialog};

/// Reconnaissance : moteurs de la plateforme (ou de démonstration pour les captures).
pub fn init_recognize(demo: bool) {
    recognize_ui::init(demo);
}
// Services système (dowze-note-sys) : instance unique, liens dowze-note://, icône, mises à jour…
#[path = "sys_ui.rs"]
pub mod sys_ui;
pub(crate) use billing_ui::{shot_free as billing_shot_free, shot_purchase as billing_shot_purchase};
pub(crate) use calendar_ui::{shot_hide_reminder as calendar_shot_hide_reminder, shot_refresh as calendar_shot_refresh, shot_reminder as calendar_shot_reminder, shot_seed as calendar_shot_seed, shot_syllabus as calendar_shot_syllabus};
pub(crate) use learn_ui::{open_link as learn_open_link, pump as learn_pump, start_mock as learn_start_mock, with_mock as learn_with_mock};
pub use audio_ui::advance_clock as audio_advance_clock;

/// Audio de l'app : micro synthétique (captures scriptées) ou capture cpal native ; puis la
/// transcription (moteur de démonstration pour les captures, whisper.cpp sinon).
pub fn init_audio(synthetic: bool) {
    if synthetic {
        // Captures : micro synthétique avec son de l'ordinateur (réunion) autorisé.
        let mut t = 0usize;
        let gen: nb_app::audio::nb_audio::capture::PcmGenerator = Box::new(move |n| {
            let out: Vec<f32> = (0..n).map(|i| (((t + i) as f32) * 0.031).sin() * 0.25 * (1.0 + (((t + i) as f32) * 0.0003).sin()) * 0.5).collect();
            t += n;
            out
        });
        let f = nb_app::audio::nb_audio::capture::SyntheticFactory {
            system_permission: Some(nb_app::audio::nb_audio::capture::SystemAudioPermission::Granted),
            system_generator: Some((48_000, gen)),
            ..Default::default()
        };
        audio_ui::init(Some(nb_app::audio::AudioController::with_factory(Box::new(f), Box::new(nb_app::audio::nb_audio::platform::NoKeepAwake))), false);
        let dir = std::env::temp_dir().join(format!("dowze-note-shots-transcribe-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        transcribe_ui::init(transcribe_ui::demo(&dir));
    } else {
        audio_ui::init(audio_ui::native(), true);
        transcribe_ui::init(transcribe_ui::native());
    }
}

fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    phase2::wire(app, win);
    text_ui::wire(app, win);
    engines_ui::wire(app, win);
    learn_ui::wire(app, win);
    calendar_ui::wire(app, win);
    billing_ui::wire(app, win);
    recognize_ui::wire(app, win);
    sys_ui::wire(app, win);
    let l = app.global::<Lib>();
    let u = app.global::<Ui>();
    let e = app.global::<Ed>();

    // ---- bibliothèque
    on!(l, on_select_row, win, |id| {
        let mut w = win.borrow_mut();
        match Collection::from_id(&id) {
            Collection::Folder(id) => w.lib.open_folder(&id),
            c => w.lib.select_collection(c),
        }
        if w.app().is_some_and(|a| a.global::<Ui>().get_screen() == 1) {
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
        let kind = match kind {
            3 => OrganizerKind::Subject,
            4 => OrganizerKind::Divider,
            _ => OrganizerKind::Folder,
        };
        let parent = (!parent.is_empty()).then(|| parent.to_string());
        if let Some(a) = w.app() {
            a.global::<Ui>().set_d_text(SharedString::default());
        }
        w.ui.open_modal(Modal::NewFolder { parent, kind });
        w.push_ui();
    });
    on!(l, on_rename_folder, win, |id, title| {
        let mut w = win.borrow_mut();
        // Une perte de focus peut arriver après Échap ou après le début d'un autre renommage.
        if w.lib.renaming.as_deref() != Some(id.as_str()) {
            return;
        }
        if let Err(e) = w.lib.rename_folder(&id, &title) {
            w.error(&tr("ios-library-renommer-dossier"), &e.to_string());
        }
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
    on!(l, on_edit_folder, win, |id| {
        let mut w = win.borrow_mut();
        if let (Some(o), Some(a)) = (w.lib.organizer(&id).cloned(), w.app()) {
            let u = a.global::<Ui>();
            u.set_d_title(o.title.as_str().into());
            u.set_d_emoji(o.emoji.clone().unwrap_or_default().into());
            u.set_d_color(o.color.as_deref().and_then(Color::parse_hex).map(slint_color).unwrap_or(slint::Color::from_rgb_u8(0, 0, 0)));
        }
        w.ui.open_modal(Modal::EditFolder { id: id.to_string() });
        w.push_ui();
    });
    on!(l, on_delete_folder, win, |id| {
        let mut w = win.borrow_mut();
        w.ui.open_modal(Modal::DeleteFolder { id: id.to_string() });
        w.push_ui();
    });
    on!(l, on_open_note, win, |id| {
        let mut w = win.borrow_mut();
        let pane = if w.panes[1].is_some() { w.focused } else { 0 };
        w.open_note(&id, pane);
        drop(w);
        // Ouverte depuis une recherche : termes surlignés, première occurrence affichée.
        engines_ui::reveal_search_match(&win);
    });
    on!(l, on_open_note_window, win, |id| {
        let _ = open_window(Some(id.to_string()), &Options::default());
        let _ = win;
    });
    on!(l, on_card_clicked, win, |id, additive| {
        let mut w = win.borrow_mut();
        // Corbeille : un clic sélectionne (récupérer / purger), comme en mode sélection.
        if w.lib.select_mode || additive || w.lib.collection == Collection::Trash {
            w.lib.toggle_selected(&id);
            w.push_library();
        } else {
            w.open_note(&id, 0);
        }
    });
    on!(l, on_new_note, win, | | {
        win.borrow_mut().new_note(false);
    });
    on!(l, on_new_whiteboard, win, | | {
        win.borrow_mut().new_note(true);
    });
    on!(l, on_record_note, win, | | menu(&win, "record-note"));
    on!(l, on_import, win, | | import_files(&win, false));
    on!(l, on_search, win, |q| {
        let mut w = win.borrow_mut();
        w.lib.set_query(Some(q.to_string()));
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
        if let Some(a) = w.app() {
            a.global::<Lib>().set_query("".into());
            request_keys_focus(&a, "3");
        }
        w.push_library();
    });
    on!(l, on_pick_recent, win, |q| {
        let mut w = win.borrow_mut();
        w.lib.set_query(Some(q.to_string()));
        if let Some(a) = w.app() {
            a.global::<Lib>().set_query(q.clone());
        }
        w.lib.commit_search();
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
        engines_ui::duplicate_notes(&mut w, t);
        w.push_library();
    });
    on!(l, on_favorite, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        let _ = w.lib.toggle_favorite(&t);
        w.push_library();
        w.push_editor();
    });
    on!(l, on_delete, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        if !t.is_empty() {
            w.ui.open_modal(Modal::DeleteNotes { ids: t });
            w.push_ui();
        }
    });
    on!(l, on_purge, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        if !t.is_empty() {
            w.ui.open_modal(Modal::DeleteNotes { ids: t });
            w.push_ui();
        }
    });
    on!(l, on_restore, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        if !billing_ui::allow(&mut w, nb_app::billing::Gate::RestoreNotes { count: t.len() as i64, owned: 0 }) {
            return;
        }
        let _ = w.lib.restore(&t);
        w.push_library();
    });
    on!(l, on_empty_trash, win, | | {
        let mut w = win.borrow_mut();
        w.ui.open_modal(Modal::EmptyTrash);
        w.push_ui();
    });
    on!(l, on_move, win, |id| {
        let mut w = win.borrow_mut();
        let t = w.lib.targets((!id.is_empty()).then_some(id.as_str()));
        if t.is_empty() {
            return;
        }
        // Destinations : tous les dossiers (arbre déplié).
        let mut rows = Vec::new();
        let orgs: Vec<nb_store::Organizer> = w.lib.store.organizers().unwrap_or_default();
        fn walk(orgs: &[nb_store::Organizer], parent: Option<nb_model::ids::Uuid>, depth: i32, out: &mut Vec<crate::SideRow>) {
            let mut kids: Vec<&nb_store::Organizer> = orgs.iter().filter(|o| o.parent == parent && o.kind != OrganizerKind::Divider).collect();
            kids.sort_by(|a, b| a.sibling_order.total_cmp(&b.sibling_order));
            for o in kids {
                out.push(crate::SideRow { id: nb_app::types::id_of(o.id).into(), kind: 2, title: o.title.as_str().into(), emoji: o.emoji.clone().unwrap_or_default().into(), depth, ..Default::default() });
                walk(orgs, Some(o.id), depth + 1, out);
            }
            // Les sujets rangés sous un séparateur restent atteignables.
            for d in orgs.iter().filter(|o| o.parent == parent && o.kind == OrganizerKind::Divider) {
                walk(orgs, Some(d.id), depth, out);
            }
        }
        walk(&orgs, None, 0, &mut rows);
        if let Some(a) = w.app() {
            a.global::<Ui>().set_d_folders(ModelRc::new(VecModel::from(rows)));
            a.global::<Ui>().set_d_target("".into());
        }
        w.ui.open_modal(Modal::MoveNotes { ids: t });
        w.push_ui();
    });
    on!(l, on_export, win, |id| {
        let t = win.borrow().lib.targets((!id.is_empty()).then_some(id.as_str()));
        if let Some(first) = t.first() {
            let title = win.borrow_mut().lib.view().notes.iter().find(|n| &n.id == first).map(|n| n.title.clone()).unwrap_or_default();
            let mut w = win.borrow_mut();
            if let Some(a) = w.app() {
                a.global::<Ui>().set_d_title(title.into());
                a.global::<Ui>().set_d_text("pdf".into());
            }
            w.ui.open_modal(Modal::Export { id: first.clone() });
            w.push_ui();
        }
    });
    on!(l, on_rename_note, win, |id| {
        let title = win.borrow_mut().lib.view().notes.iter().find(|n| n.id == id.as_str()).map(|n| n.title.clone()).unwrap_or_default();
        let mut w = win.borrow_mut();
        if let Some(a) = w.app() {
            a.global::<Ui>().set_d_title(title.into());
        }
        w.ui.open_modal(Modal::RenameNote { id: id.to_string() });
        w.push_ui();
    });
    on!(l, on_edit_tags, win, |id| {
        open_tags_modal(&win, &id);
    });
    on!(l, on_drop_note, win, |note, folder| {
        let mut w = win.borrow_mut();
        if let Some(f) = note.strip_prefix("folder:") {
            // Dossier déposé sur « Non classées » : à la racine.
            let _ = f;
        } else {
            let _ = w.lib.drop_note(&note, (!folder.is_empty()).then_some(folder.as_str()));
        }
        w.push_library();
    });
    on!(l, on_drop_folder, win, |what, target, pos| {
        let mut w = win.borrow_mut();
        if let Some(f) = what.strip_prefix("folder:") {
            let p = match pos {
                0 => nb_app::library::DropPosition::Before,
                2 => nb_app::library::DropPosition::After,
                _ => nb_app::library::DropPosition::Inside,
            };
            if !w.lib.move_folder(f, &target, p).unwrap_or(false) {
                w.toast(&tr("desktop-app-deplacement-impossible-boucle-plus-six"));
            }
        } else {
            let _ = w.lib.drop_note(&what, Some(&target));
        }
        w.push_library();
    });
    l.on_note_transfer(|id| slint::DataTransfer::from(SharedString::from(format!("dowze-note:{id}"))));
    l.on_transfer_id(|dt| dt.plain_text().ok().and_then(|t| t.strip_prefix("dowze-note:").map(SharedString::from)).unwrap_or_default());

    // ---- interface
    on!(u, on_close_modal, win, | | {
        let mut w = win.borrow_mut();
        w.ui.close_modal();
        w.push_ui();
    });
    on!(u, on_confirm, win, |which| confirm(&win, &which));
    on!(u, on_set_locale, win, |tag| {
        let _ = &win;
        change_locale(&tag);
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
        let Some(a) = w.app() else { return };
        let u = a.global::<Ui>();
        let p = &mut w.lib.prefs;
        p.shape_detection = u.get_s_shape_detection();
        p.prediction = u.get_s_prediction();
        p.draw_with_mouse = u.get_s_draw_with_mouse();
        p.dated_titles = u.get_s_dated_titles();
        p.show_library_in_editor = u.get_show_library_in_editor();
        p.library_sidebar_width = u.get_library_sidebar_width().clamp(180.0, 420.0);
        p.library_sidebar_collapsed = u.get_library_sidebar_collapsed();
        p.stabilization = nb_app::toolbox::STABILIZATION[u.get_s_stabilization().clamp(0, 3) as usize];
        p.default_paper = PaperKind::ALL[u.get_s_paper().clamp(0, 3) as usize];
        p.default_page_size = PageSize::ALL[u.get_s_size().clamp(0, 3) as usize];
        let (sd, pr, dm) = (p.shape_detection, p.prediction, p.draw_with_mouse);
        w.lib.save_prefs();
        for pane in w.panes.iter_mut().flatten() {
            pane.ed.shape_detection = sd;
            pane.ed.prediction = pr;
            pane.ed.draw_with_mouse = dm;
        }
    });
    on!(u, on_open_settings, win, | | menu(&win, "settings"));
    on!(u, on_escape, win, | | {
        key(&win, "\u{1b}", false, false, false);
    });
    {
        let weak = Rc::downgrade(win);
        app.on_menu(move |cmd| {
            if let Some(w) = weak.upgrade() {
                menu(&w, &cmd);
            }
        });
    }
    {
        let weak = Rc::downgrade(win);
        app.on_key(move |t, shift, cmd, alt| weak.upgrade().is_some_and(|w| key(&w, &t, shift, cmd, alt)));
    }

    // ---- éditeur
    on!(e, on_back, win, | | {
        win.borrow_mut().back_to_library();
    });
    on!(e, on_set_title, win, |t| {
        let mut w = win.borrow_mut();
        if let Some(p) = w.pane_mut() {
            p.ed.apply(EditCommand::SetTitle { title: t.to_string() }, mono_ms());
            let (id, title, pages) = (nb_app::types::id_of(p.ed.note_id), p.ed.title(), p.ed.pages.len() as u32);
            w.lib.note_edited(&id, &title, pages);
        }
        w.after_edit();
        if let Some(a) = w.app() {
            request_keys_focus(&a, "4");
        }
    });
    on!(e, on_undo, win, | | menu(&win, "undo"));
    on!(e, on_redo, win, | | menu(&win, "redo"));
    on!(e, on_tool_tapped, win, |id, x, y| tool_tapped(&win, id as u32, x, y));
    on!(e, on_set_dock, win, |d| style(&win, EditCommand::SetDock { dock: d.clamp(0, 3) as u8, x: 0.0, y: 0.0 }, None));
    on!(e, on_set_color, win, |c| {
        let col = hex_of(c);
        style(&win, EditCommand::SetColor { rgba: col.0 }, Some(col));
    });
    on!(e, on_set_hex, win, |h| {
        match Color::parse_hex(&h) {
            Some(col) => style(&win, EditCommand::SetColor { rgba: col.0 }, Some(col)),
            None => win.borrow_mut().toast(&tr("web-toolbox-code-hexadecimal-invalide-6")),
        }
    });
    on!(e, on_set_width, win, |i| style(&win, EditCommand::SetWidthStep { step: i.clamp(0, 13) as u32 }, None));
    on!(e, on_set_stroke, win, |i| style(&win, EditCommand::SetStroke { kind: i.clamp(0, 3) as u8 }, None));
    on!(e, on_set_stabilization, win, |i| style(&win, EditCommand::SetStabilization { level: i.clamp(0, 3) as u8 }, None));
    on!(e, on_add_preset, win, | | style(&win, EditCommand::AddPreset, None));
    on!(e, on_apply_preset, win, |i| style(&win, EditCommand::ApplyPreset { index: i.max(0) as u32 }, None));
    on!(e, on_remove_preset, win, |i| style(&win, EditCommand::RemovePreset { index: i.max(0) as u32 }, None));
    on!(e, on_set_eraser, win, |mode, size| style(&win, EditCommand::SetEraser { mode: mode.clamp(0, 1) as u8, size: size.clamp(0, 11) as u8 }, None));
    on!(e, on_set_select_mode, win, |m| style(&win, EditCommand::SetSelectMode { mode: m.clamp(0, 1) as u8 }, None));
    on!(e, on_set_shape, win, |i, sides, fill| style(&win, EditCommand::SetShape { kind: i.clamp(0, 7) as u8, sides: sides.clamp(5, 8) as u8, fill }, None));
    on!(e, on_customise_begin, win, | | {
        edit(&win, EditCommand::CustomiseBegin);
        let mut w = win.borrow_mut();
        w.ui.open_modal(Modal::CustomiseToolbox);
        w.push_editor();
        w.push_ui();
    });
    on!(e, on_customise_move, win, |a, b| {
        edit(&win, EditCommand::CustomiseMove { from: a.max(0) as u32, to: b.max(0) as u32 });
    });
    on!(e, on_customise_duplicate, win, |i| {
        edit(&win, EditCommand::CustomiseDuplicate { index: i.max(0) as u32 });
    });
    on!(e, on_customise_hide, win, |i| {
        edit(&win, EditCommand::CustomiseHide { index: i.max(0) as u32 });
    });
    on!(e, on_customise_unhide, win, |i| {
        edit(&win, EditCommand::CustomiseUnhide { index: i.max(0) as u32 });
    });
    on!(e, on_customise_done, win, |ok| {
        edit(&win, EditCommand::CustomiseDone { keep: ok });
        let mut w = win.borrow_mut();
        w.ui.close_modal();
        w.save_toolbox();
        w.push_editor();
        w.push_ui();
    });
    on!(e, on_close_popover, win, | | {
        let mut w = win.borrow_mut();
        w.ui.close_popovers();
        w.push_ui();
    });
    on!(e, on_open_popover, win, |name, x, y| {
        let mut w = win.borrow_mut();
        match name.as_str() {
            "zoom" => w.ui.toggle_popover(Popover::Zoom),
            "options" => w.ui.toggle_popover(Popover::NoteOptions),
            "more-tools" => w.ui.toggle_popover(Popover::MoreTools),
            "import-pdf" => {
                drop(w);
                import_files(&win, true);
                return;
            }
            "import-image" => {
                drop(w);
                insert_images(&win);
                return;
            }
            _ => {}
        }
        if let Some(a) = w.app() {
            a.global::<Ed>().set_pop_x(x);
            a.global::<Ed>().set_pop_y(y);
        }
        w.push_ui();
    });
    on!(e, on_zoom_step, win, |d| menu(&win, if d > 0 { "zoom-in" } else { "zoom-out" }));
    on!(e, on_zoom_set, win, |p| {
        edit(&win, EditCommand::ZoomSet { percent: p });
        let mut w = win.borrow_mut();
        w.ui.close_popovers();
        w.push_ui();
    });
    on!(e, on_zoom_reset, win, | | {
        menu(&win, "zoom-reset");
        let mut w = win.borrow_mut();
        w.ui.close_popovers();
        w.push_ui();
    });
    on!(e, on_go_page, win, |i| {
        edit(&win, EditCommand::GoToPage { index: i.max(0) as u32 });
    });
    on!(e, on_page_step, win, |d| {
        edit(&win, EditCommand::PageStep { dir: d });
    });
    on!(e, on_add_page, win, |after| {
        edit(&win, EditCommand::AddPage { after: Some(after.max(0) as u32) });
    });
    on!(e, on_delete_page, win, |i| {
        edit(&win, EditCommand::DeletePage { index: i.max(0) as u32 });
    });
    on!(e, on_duplicate_page, win, |i| {
        edit(&win, EditCommand::DuplicatePage { index: i.max(0) as u32 });
    });
    on!(e, on_move_page, win, |a, b| {
        edit(&win, EditCommand::MovePage { from: a.max(0) as u32, to: b.max(0) as u32 });
    });
    on!(e, on_bookmark_page, win, |i| {
        edit(&win, EditCommand::ToggleBookmark { index: i.max(0) as u32 });
    });
    on!(e, on_rotate_page, win, |i, cw| {
        edit(&win, EditCommand::RotatePage { index: i.max(0) as u32, clockwise: cw });
    });
    on!(e, on_toggle_page_manager, win, | | menu(&win, "pages"));
    on!(e, on_set_paper, win, |paper, size, all| {
        let page = if all { None } else { win.borrow().pane().map(|p| p.ed.current_page() as u32) };
        edit(&win, EditCommand::SetPaper { page, paper: paper.clamp(0, 3) as u8, size: size.clamp(0, 3) as u8 });
    });
    on!(e, on_set_layout, win, |l| {
        let mut w = win.borrow_mut();
        let to = match l {
            1 => Layout::Pageless,
            2 => Layout::Whiteboard,
            _ => Layout::Paged,
        };
        if w.pane().is_some_and(|p| p.ed.layout != to) {
            w.ui.open_modal(Modal::LayoutSwitch { to });
        } else {
            w.ui.close_popovers();
        }
        w.push_ui();
    });
    on!(e, on_sel_cut, win, | | menu(&win, "cut"));
    on!(e, on_sel_copy, win, | | menu(&win, "copy"));
    on!(e, on_paste, win, | | menu(&win, "paste"));
    on!(e, on_select_all, win, | | menu(&win, "select-all"));
    on!(e, on_sel_delete, win, | | {
        edit(&win, EditCommand::Delete);
    });
    on!(e, on_sel_duplicate, win, | | {
        edit(&win, EditCommand::Duplicate);
    });
    on!(e, on_sel_color, win, |c| {
        let col = hex_of(c);
        edit(&win, EditCommand::Recolor { rgba: col.0 });
        win.borrow_mut().lib.prefs.push_recent_color(col);
    });
    on!(e, on_sel_action, win, |a| {
        if recognize_ui::sel_action(&win, &a) {
            return;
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
            "convert-text" => EditCommand::ConvertSelection { target: nb_app::commands::ConvertTarget::Text },
            "convert-latex" => EditCommand::ConvertSelection { target: nb_app::commands::ConvertTarget::Latex },
            "convert-graph" => EditCommand::ConvertSelection { target: nb_app::commands::ConvertTarget::Graph },
            _ => return,
        };
        match edit(&win, cmd) {
            EditReply::Index { value } if a.as_str() == "unlock-page" => {
                let msg = if value == 0 { tr("desktop-app-rien-verrouille-page") } else { tr1("desktop-app-element-s-deverrouille-s", value) };
                win.borrow_mut().toast(&msg);
            }
            EditReply::Ok if a.as_str() == "lock" => win.borrow_mut().toast(&tr("desktop-app-verrouille-clic-droit-page-deverrouiller")),
            EditReply::Error { message } if a.starts_with("convert-") => win.borrow_mut().toast(&tr1("desktop-app-conversion-erreur", message)),
            _ => {}
        }
    });
    on!(e, on_toggle_split, win, | | {
        let mut w = win.borrow_mut();
        if let Some(p) = w.panes[1].take() {
            w.close_pane(p);
            w.focused = 0;
            w.push_editor();
        } else {
            // Deuxième note : la plus récente autre que celle ouverte.
            let cur = w.panes[0].as_ref().map(|p| nb_app::types::id_of(p.ed.note_id));
            let other = w.lib.store.notes(&nb_store::NoteFilter { workspace: Some(w.lib.workspace), ..Default::default() }, nb_store::NoteSort::default()).unwrap_or_default().into_iter().map(|n| nb_app::types::id_of(n.id)).find(|i| Some(i) != cur.as_ref());
            match other {
                Some(id) => w.open_note(&id, 1),
                None => {
                    if let Ok(id) = w.lib.create_note(None) {
                        w.open_note(&id, 1);
                    }
                }
            }
        }
        if let Some(a) = w.app() {
            a.global::<Ed>().set_split(w.panes[1].is_some());
        }
        w.request_redraw();
    });
    on!(e, on_focus_pane, win, |i| {
        let mut w = win.borrow_mut();
        if w.panes[i as usize].is_some() && w.focused != i as usize {
            w.focused = i as usize;
            w.push_editor();
        }
        // Le clavier revient aux raccourcis, sauf avec l'outil Texte (le bloc créé prend le focus).
        let text_tool = w.pane().is_some_and(|p| p.ed.toolbox.active_kind() == ToolKind::Text);
        if let (Some(a), false) = (w.app(), text_tool) {
            request_keys_focus(&a, "5");
        }
    });
    on!(e, on_export_note, win, | | menu(&win, "export"));
    on!(e, on_scroll, win, |pane, dx, dy, zoom, mx, my| {
        let mut w = win.borrow_mut();
        let Some(p) = w.panes[pane as usize].as_mut() else { return };
        if zoom {
            p.ed.zoom_by((dy * 0.01).exp(), (mx, my));
        } else {
            p.ed.scroll_by(-dx, -dy, mono_ms());
        }
        w.focused = pane as usize;
        w.push_editor();
        w.request_redraw();
    });
    on!(e, on_canvas_pointer, win, |pane, phase, x, y, shift, cmd| pointer(&win, pane as usize, phase, x, y, shift, cmd));
}

#[cfg(all(test, debug_assertions))]
#[path = "sidebar_tests.rs"]
mod sidebar_tests;

#[cfg(test)]
mod sync_model_tests {
    use super::*;

    /// Le modèle n'est jamais recréé : même `VecModel`, lignes modifiées en place, ajouts et
    /// retraits en fin ; le remplacement (`set`) n'a lieu que pour un modèle d'un autre type.
    #[test]
    fn models_are_updated_in_place() {
        let vm = Rc::new(VecModel::from(vec![1, 2, 3]));
        let cur: ModelRc<i32> = ModelRc::from(vm.clone());
        let mut replaced = false;
        sync_model(cur.clone(), vec![1, 2, 3], |_| replaced = true);
        sync_model(cur.clone(), vec![1, 5, 3, 4], |_| replaced = true);
        assert!(!replaced);
        assert_eq!(vm.iter().collect::<Vec<_>>(), vec![1, 5, 3, 4]);
        sync_model(cur.clone(), vec![7], |_| replaced = true);
        assert!(!replaced);
        assert_eq!(vm.iter().collect::<Vec<_>>(), vec![7]);
        // Modèle par défaut (vide, pas un VecModel) : remplacé une fois.
        let mut got = None;
        sync_model(ModelRc::<i32>::default(), vec![9], |m| got = Some(m));
        assert_eq!(got.map(|m| m.iter().collect::<Vec<_>>()), Some(vec![9]));
    }
}
