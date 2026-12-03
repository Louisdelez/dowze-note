//! État global de l'application (signaux Dioxus partagés par contexte).

use crate::platform;
use dioxus::prelude::*;
use dowze_note_core::eraser::EraserMode;
use dowze_note_core::history::History;
use dowze_note_core::{color, Color, Element, InkKind, Library, Note, Point};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Pen,
    Highlighter,
    Eraser,
    Lasso,
    Text,
    Shape,
    Laser,
    Tape,
    Hand,
}

impl Tool {
    pub fn label(self) -> &'static str {
        match self {
            Tool::Pen => "Stylo",
            Tool::Highlighter => "Surligneur",
            Tool::Eraser => "Gomme",
            Tool::Lasso => "Lasso",
            Tool::Text => "Texte",
            Tool::Shape => "Formes",
            Tool::Laser => "Pointeur laser",
            Tool::Tape => "Ruban d'étude",
            Tool::Hand => "Main / lecture",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Tool::Pen => "✒️",
            Tool::Highlighter => "🖍️",
            Tool::Eraser => "⌫",
            Tool::Lasso => "➰",
            Tool::Text => "T",
            Tool::Shape => "△",
            Tool::Laser => "✨",
            Tool::Tape => "▬",
            Tool::Hand => "✋",
        }
    }
    pub fn draws(self) -> bool {
        matches!(self, Tool::Pen | Tool::Highlighter | Tool::Eraser | Tool::Lasso | Tool::Shape | Tool::Laser | Tool::Tape | Tool::Hand)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolState {
    pub tool: Tool,
    pub ink: InkKind,
    pub pen_color: Color,
    pub pen_width: f32,
    pub hl_color: Color,
    pub hl_width: f32,
    pub eraser_mode: EraserMode,
    pub eraser_size: f32,
    pub dashed: bool,
}

impl Default for ToolState {
    fn default() -> Self {
        Self {
            tool: Tool::Pen,
            ink: InkKind::Pen,
            pen_color: color::PEN_PALETTE[0],
            pen_width: InkKind::Pen.default_width(),
            hl_color: color::HIGHLIGHTER_PALETTE[0],
            hl_width: InkKind::Highlighter.default_width(),
            eraser_mode: EraserMode::Partial,
            eraser_size: 10.0,
            dashed: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum View {
    Library,
    Editor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    All,
    Favorites,
    Unfiled,
    Folder(String),
    Tag(String),
    Trash,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Modal {
    Paper,
    Export,
    Settings,
    Flashcards,
    NewFolder(Option<String>),
    RenameFolder(String),
    MoveNote(String),
    Transcript,
    About,
    Pages,
}

/// Sélection courante (lasso) sur une page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Selection {
    pub page: usize,
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecorderState {
    pub active: bool,
    pub recording_id: Option<String>,
    pub started: i64,
    pub level: f32,
    pub elapsed: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlayerState {
    pub recording: Option<String>,
    pub t_ms: f64,
    pub duration_ms: f64,
    pub playing: bool,
    pub rate: f32,
    /// Relecture : les éléments écrits après l'instant courant sont estompés.
    pub replay: bool,
    pub gen: u32,
}

/// Trait en cours de saisie.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Live {
    pub page: usize,
    pub points: Vec<Point>,
    pub started: i64,
    pub last_move: i64,
    pub pointer: i32,
    /// Traits laser éphémères (page, points, instant).
    pub laser: Vec<(usize, Vec<Point>, i64)>,
    /// Déplacement de la sélection en cours (point de départ).
    pub drag_from: Option<(f32, f32)>,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub lib: Signal<Library>,
    pub view: Signal<View>,
    pub note: Signal<Option<Note>>,
    pub history: Signal<History>,
    pub tools: Signal<ToolState>,
    pub selection: Signal<Selection>,
    pub clipboard: Signal<Vec<Element>>,
    pub filter: Signal<Filter>,
    pub search: Signal<String>,
    pub zoom: Signal<f32>,
    pub recorder: Signal<RecorderState>,
    pub player: Signal<PlayerState>,
    pub modal: Signal<Option<Modal>>,
    pub toast: Signal<Option<String>>,
    pub live: Signal<Live>,
    pub dirty: Signal<u64>,
    pub saved_assets: Signal<BTreeSet<String>>,
    pub loaded: Signal<bool>,
    pub current_page: Signal<usize>,
    pub sidebar_open: Signal<bool>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            lib: Signal::new(Library::default()),
            view: Signal::new(View::Library),
            note: Signal::new(None),
            history: Signal::new(History::new(200)),
            tools: Signal::new(ToolState::default()),
            selection: Signal::new(Selection::default()),
            clipboard: Signal::new(Vec::new()),
            filter: Signal::new(Filter::All),
            search: Signal::new(String::new()),
            zoom: Signal::new(1.25),
            recorder: Signal::new(RecorderState::default()),
            player: Signal::new(PlayerState { rate: 1.0, ..Default::default() }),
            modal: Signal::new(None),
            toast: Signal::new(None),
            live: Signal::new(Live::default()),
            dirty: Signal::new(0),
            saved_assets: Signal::new(BTreeSet::new()),
            loaded: Signal::new(false),
            current_page: Signal::new(0),
            sidebar_open: Signal::new(true),
        }
    }

    pub fn toast(mut self, msg: impl Into<String>) {
        let msg = msg.into();
        self.toast.set(Some(msg.clone()));
        spawn(async move {
            platform::sleep_ms(3200).await;
            if self.toast.peek().as_deref() == Some(msg.as_str()) {
                self.toast.set(None);
            }
        });
    }

    /// Modification de la note ouverte avec point d'annulation.
    pub fn edit(mut self, f: impl FnOnce(&mut Note)) {
        let mut changed = false;
        {
            let mut guard = self.note.write();
            if let Some(n) = guard.as_mut() {
                self.history.write().checkpoint(&n.pages);
                f(n);
                n.modified = platform::now_ms();
                for p in &mut n.pages {
                    p.grow_if_needed();
                }
                changed = true;
            }
        }
        if changed {
            self.schedule_save();
        }
    }

    /// Modification sans point d'annulation (frappe de texte, métadonnées).
    pub fn edit_silent(mut self, f: impl FnOnce(&mut Note)) {
        let mut changed = false;
        if let Some(n) = self.note.write().as_mut() {
            f(n);
            n.modified = platform::now_ms();
            changed = true;
        }
        if changed {
            self.schedule_save();
        }
    }

    pub fn undo(mut self) {
        let mut ok = false;
        if let Some(n) = self.note.write().as_mut() {
            ok = self.history.write().undo(&mut n.pages);
        }
        if ok {
            self.selection.set(Selection::default());
            self.schedule_save();
        }
    }

    pub fn redo(mut self) {
        let mut ok = false;
        if let Some(n) = self.note.write().as_mut() {
            ok = self.history.write().redo(&mut n.pages);
        }
        if ok {
            self.selection.set(Selection::default());
            self.schedule_save();
        }
    }

    /// Sauvegarde différée (regroupe les modifications rapprochées).
    pub fn schedule_save(mut self) {
        let ticket = {
            let mut d = self.dirty.write();
            *d += 1;
            *d
        };
        spawn(async move {
            platform::sleep_ms(600).await;
            if *self.dirty.peek() == ticket {
                self.save_now().await;
            }
        });
    }

    pub async fn save_now(mut self) {
        let note = self.note.peek().clone();
        if let Some(note) = note {
            let mut known = self.saved_assets.peek().clone();
            platform::save_note(&note, &mut known).await;
            self.saved_assets.set(known);
            self.lib.write().upsert_meta(note.meta());
        }
        let lib = self.lib.peek().clone();
        platform::save_library(&lib).await;
    }

    pub async fn save_library(self) {
        let lib = self.lib.peek().clone();
        platform::save_library(&lib).await;
    }

    pub async fn open_note(mut self, id: String) {
        if let Some(note) = platform::load_note(&id).await {
            self.saved_assets.set(note.assets.keys().cloned().collect());
            self.history.write().clear();
            self.selection.set(Selection::default());
            self.current_page.set(0);
            self.note.set(Some(note));
            self.view.set(View::Editor);
        } else {
            self.toast("Note introuvable dans le stockage.");
        }
    }

    /// Ajoute une note neuve (ou importée) à la bibliothèque et l'ouvre.
    pub async fn add_and_open(mut self, mut note: Note) {
        if let Filter::Folder(f) = &*self.filter.peek() {
            if note.folder.is_none() {
                note.folder = Some(f.clone());
            }
        }
        let mut known = BTreeSet::new();
        platform::save_note(&note, &mut known).await;
        self.lib.write().upsert_meta(note.meta());
        self.save_library().await;
        self.saved_assets.set(known);
        self.history.write().clear();
        self.selection.set(Selection::default());
        self.current_page.set(0);
        self.note.set(Some(note));
        self.view.set(View::Editor);
    }

    pub async fn close_note(mut self) {
        if self.recorder.peek().active {
            platform::stop_recording();
            platform::sleep_ms(400).await;
        }
        platform::player_close();
        self.player.set(PlayerState { rate: 1.0, ..Default::default() });
        self.save_now().await;
        self.note.set(None);
        self.view.set(View::Library);
    }
}
