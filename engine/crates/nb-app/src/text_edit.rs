//! Édition du texte **dans le canevas** (fonction `text`) : une session `nb_text::TextEditor` par
//! champ édité — zone de texte, cellule de tableau ou corps de la note (disposition sans pages).
//!
//! Le texte affiché, le curseur, la sélection et la composition IME viennent de `nb-text` (couche
//! texte du canevas + couche en direct) ; la coquille ne sert que de source clavier / IME et relaie
//! des commandes ([`crate::commands::EditCommand`] `Text*`) :
//!
//! * clavier : [`EditorController::text_key`] (flèches, effacements, Entrée, Tab, raccourcis ⌘…) ;
//! * saisie : [`EditorController::text_insert`] ; IME : `text_preedit` / `text_commit_preedit` ;
//! * pointeur : l'outil Texte pose le curseur, sélectionne mot / paragraphe (double / triple
//!   clic), glisse la sélection, ouvre les liens (⌘ + clic) ;
//! * presse-papiers : `text_copy` / `text_cut` renvoient texte et HTML, `text_paste` les reçoit ;
//! * liens (⌘K), recherche et remplacement dans toute la note, tableaux, formules.
//!
//! Coordonnées : points du document (`nb_ink::Vec2`) dans ce module ; les commandes convertissent
//! depuis les pixels de la vue.

use std::ops::Range;
use std::rc::Rc;

use nb_ink::{vec2, Rect, Vec2};
use nb_model::entities::{BlockPatch, BlockProps, EntityBody};
use nb_model::ids::EntityId;
use nb_model::op::{Payload, BODY_TEXT};
use nb_model::state::TextKey;
use nb_model::values::{Axis, BlockKind, Point, Size};
use nb_text::clipboard::{ClipboardData, PasteMode};
use nb_text::editor::{Key, KeyEvent, Modifiers, UiRequest};
use nb_text::find::FindOptions;
use nb_text::{FieldLayout, TextEditor};

use crate::text::{TextFormat, TextService, BODY_MARGIN, MATH_PAD};
use crate::types::Layout;
use crate::EditorController;

/// Champ de texte édité.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldTarget {
    /// Zone de texte (bloc).
    Block(EntityId),
    /// Corps de la note (disposition sans pages).
    Body,
    /// Cellule de tableau (`field` : entité du texte de la cellule).
    Cell { table: EntityId, row: usize, col: usize, field: EntityId },
}

impl FieldTarget {
    /// Entité du champ (`BODY_TEXT` pour le corps).
    pub fn field(&self) -> EntityId {
        match *self {
            FieldTarget::Block(id) => id,
            FieldTarget::Body => BODY_TEXT,
            FieldTarget::Cell { field, .. } => field,
        }
    }

    /// Identifiant texte : `"site:compteur"` (bloc), `"body"`, `"cell:site:compteur:ligne:colonne"`.
    pub fn key(&self) -> String {
        match *self {
            FieldTarget::Block(id) => crate::commands::entity_key(id),
            FieldTarget::Body => "body".into(),
            FieldTarget::Cell { table, row, col, .. } => format!("cell:{}:{row}:{col}", crate::commands::entity_key(table)),
        }
    }
}

/// Session d'édition d'un champ.
pub struct TextSession {
    pub editor: TextEditor,
    pub target: FieldTarget,
    /// Demande ⌘K en attente (URL actuelle, texte sélectionné) : la coquille ouvre son popover.
    pub edit_link: Option<(Option<String>, String)>,
}

/// Champ mis en page, placé dans le document.
pub struct FieldGeom {
    /// Origine du texte (pt du document).
    pub origin: Vec2,
    /// Cadre du champ (zone, cellule, colonne du corps), pt du document.
    pub frame: Rect,
    pub layout: FieldLayout,
}

impl FieldGeom {
    fn local(&self, p: Vec2) -> Point {
        Point::new(p.x - self.origin.x, p.y - self.origin.y)
    }
    fn doc_rect(&self, r: &nb_model::values::Rect) -> Rect {
        Rect::new(self.origin.x + r.origin.x, self.origin.y + r.origin.y, self.origin.x + r.origin.x + r.size.width, self.origin.y + r.origin.y + r.size.height)
    }
}

/// Recherche dans la note (barre ⌘F).
#[derive(Clone, Debug, Default)]
pub struct NoteFind {
    pub query: String,
    pub options: FindOptions,
    pub matches: Vec<(FieldTarget, Range<usize>)>,
    pub current: Option<usize>,
}

/// Presse-papiers produit par une copie.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipOut {
    pub plain: String,
    pub html: Option<String>,
}

/// Résultat d'une action de texte, pour la coquille.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextOutcome {
    /// Le modèle a changé.
    pub changed: bool,
    /// Le clic a touché un champ (sinon l'outil Texte crée une zone).
    pub hit: bool,
    /// À écrire dans le presse-papiers du système.
    pub clipboard: Option<ClipOut>,
    /// La coquille lit son presse-papiers puis envoie `TextPaste`.
    pub wants_paste: bool,
    /// Lien à ouvrir.
    pub open_link: Option<String>,
    /// Ouvrir le popover de lien (URL actuelle, texte).
    pub edit_link: Option<(Option<String>, String)>,
    /// Ouvrir la barre de recherche (⌘F).
    pub open_find: bool,
    /// La session s'est terminée (Échap).
    pub ended: bool,
}

/// État de l'édition pour l'interface (repère de la vue, px logiques).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextUi {
    /// Champ édité ([`FieldTarget::key`]).
    pub field: String,
    /// Le champ est le corps de la note.
    pub body: bool,
    /// Le champ est une cellule de tableau.
    pub cell: bool,
    /// Cadre du champ.
    pub frame: crate::types::Rect,
    /// Curseur (ou zone de composition IME).
    pub caret: crate::types::Rect,
    /// Sélection (rangs de caractères).
    pub selection: (usize, usize),
    /// Composition IME en cours.
    pub composing: bool,
    /// Menu « / » ouvert : libellés et ligne active.
    pub slash: Option<(Vec<String>, usize)>,
    /// Menu « : » ouvert : (émoji, nom) et ligne active.
    pub emoji: Option<(Vec<String>, usize)>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    /// Lien sous le curseur.
    pub link: Option<String>,
}

/// Délai et distance d'un double / triple clic.
const MULTI_CLICK_MS: f64 = 450.0;
const MULTI_CLICK_PT: f32 = 6.0;

fn key_of(name: &str) -> Option<Key> {
    Some(match name {
        "enter" | "return" => Key::Enter,
        "tab" => Key::Tab,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "left" => Key::Left,
        "right" => Key::Right,
        "up" => Key::Up,
        "down" => Key::Down,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "escape" => Key::Escape,
        s => {
            let mut it = s.chars();
            let c = it.next()?;
            if it.next().is_some() {
                return None;
            }
            Key::Char(c)
        }
    })
}

impl EditorController {
    /// Service de texte (polices, moteur) partagé par la coquille, créé au besoin.
    pub fn text_service(&mut self) -> Rc<TextService> {
        self.text_service.get_or_insert_with(|| Rc::new(TextService::new())).clone()
    }

    fn svc(&self) -> Option<Rc<TextService>> {
        self.text_service.clone()
    }

    fn page_min(&self, page: nb_model::ids::PageId) -> Option<Vec2> {
        self.pages.iter().find(|p| p.id == page).map(|p| p.rect.min)
    }

    /// Champ mis en page dans le document (avec la composition de la session s'il est édité).
    pub fn field_geom(&self, target: FieldTarget) -> Option<FieldGeom> {
        let svc = self.svc()?;
        let state = self.note.state();
        let ov = self.text_session.as_ref().filter(|s| s.target == target).map(|s| s.editor.overlay()).unwrap_or_default();
        match target {
            FieldTarget::Block(id) => {
                let e = state.live_entity(id)?;
                let pl = e.placement.as_ref()?;
                let o = self.page_min(pl.page.value)? + vec2(pl.origin.value.x, pl.origin.value.y);
                let l = svc.layout_block_with(state, id, &ov)?;
                Some(FieldGeom { origin: o + vec2(l.content_origin.x, l.content_origin.y), frame: Rect::new(o.x, o.y, o.x + l.size.width, o.y + l.size.height), layout: l.field })
            }
            FieldTarget::Body => {
                if self.layout != Layout::Pageless {
                    return None;
                }
                let page = self.pages.first()?.rect;
                let l = svc.layout_body(state, page.width(), &ov);
                let o = page.min + vec2(BODY_MARGIN, BODY_MARGIN);
                let h = (l.bottom + BODY_MARGIN).max(48.0);
                Some(FieldGeom { origin: o, frame: Rect::new(page.min.x, page.min.y, page.max.x, page.min.y + BODY_MARGIN + h), layout: l })
            }
            FieldTarget::Cell { table, row, col, .. } => {
                let e = state.live_entity(table)?;
                let pl = e.placement.as_ref()?;
                let o = self.page_min(pl.page.value)? + vec2(pl.origin.value.x, pl.origin.value.y);
                let tl = svc.layout_table(state, table, Some((row, col, &ov)))?;
                let c = tl.cells.into_iter().find(|c| c.row == row && c.col == col)?;
                let frame = Rect::new(o.x + c.rect.origin.x, o.y + c.rect.origin.y, o.x + c.rect.origin.x + c.rect.size.width, o.y + c.rect.origin.y + c.rect.size.height);
                Some(FieldGeom { origin: o + vec2(c.text_origin.x, c.text_origin.y), frame, layout: c.layout })
            }
        }
    }

    /// Champ de texte sous un point du document (zones, cellules, corps sans pages).
    pub fn text_hit(&mut self, p: Vec2) -> Option<FieldTarget> {
        let svc = self.text_service();
        let state = self.note.state();
        let mut best: Option<(i64, FieldTarget)> = None;
        for e in state.live_entities() {
            let (EntityBody::Block(b), Some(pl)) = (&e.body, &e.placement) else { continue };
            if pl.locked.value {
                continue;
            }
            let Some(o) = self.page_min(pl.page.value).map(|m| m + vec2(pl.origin.value.x, pl.origin.value.y)) else { continue };
            let z = pl.z.value.unwrap_or(0);
            let found = match b.state.kind.value {
                BlockKind::Text => {
                    // Hauteur du contenu (le cadre minimal d'une zone est invisible hors édition :
                    // un clic sous le texte crée une nouvelle zone).
                    let (w, h) = svc
                        .layout_block(state, e.id)
                        .map(|l| {
                            let m = nb_text::textbox::margins_of(&b.state);
                            (l.size.width, l.field.bottom + m.top + m.bottom)
                        })
                        .unwrap_or((b.state.size.value.width, b.state.size.value.height));
                    Rect::new(o.x, o.y, o.x + w, o.y + h.max(24.0)).contains(p).then_some(FieldTarget::Block(e.id))
                }
                BlockKind::Table => svc.layout_table(state, e.id, None).and_then(|tl| {
                    let (row, col, _) = tl.hit(Point::new(p.x - o.x, p.y - o.y))?;
                    let field = tl.model.cells.get(row)?.get(col).copied().flatten().unwrap_or(BODY_TEXT);
                    Some(FieldTarget::Cell { table: e.id, row, col, field })
                }),
                _ => None,
            };
            if let Some(t) = found {
                if best.as_ref().is_none_or(|(bz, _)| z >= *bz) {
                    best = Some((z, t));
                }
            }
        }
        if let Some((_, t)) = best {
            return Some(t);
        }
        // Corps (sans pages) : sa colonne, jusqu'un peu sous la dernière ligne.
        let g = self.field_geom(FieldTarget::Body)?;
        g.frame.contains(p).then_some(FieldTarget::Body)
    }

    /// Ouvre l'édition d'un champ (termine la session précédente).
    pub fn text_begin(&mut self, target: FieldTarget) {
        if self.text_session.as_ref().is_some_and(|s| s.target == target) {
            return;
        }
        self.text_end();
        let _ = self.text_service();
        // Cellule sans entité de texte : créée maintenant.
        let target = match target {
            FieldTarget::Cell { table, row, col, field } if field == BODY_TEXT => {
                let f = nb_text::table::cell_field(&mut self.note, table, row, col).unwrap_or(BODY_TEXT);
                FieldTarget::Cell { table, row, col, field: f }
            }
            t => t,
        };
        let mut editor = TextEditor::new(&self.note, target.field());
        editor.platform = if self.text_keys_apple { nb_text::editor::KeyPlatform::Apple } else { nb_text::editor::KeyPlatform::Other };
        let n = editor.len();
        editor.set_selection(&self.note, n, n);
        self.editing_text = Some(target.field());
        self.text_session = Some(TextSession { editor, target, edit_link: None });
        self.text_revision += 1;
    }

    /// Termine l'édition : zone vide supprimée, composition abandonnée.
    pub fn text_end(&mut self) {
        let Some(mut s) = self.text_session.take() else { return };
        s.editor.cancel_preedit();
        s.editor.close_undo_group(&mut self.note);
        if let FieldTarget::Block(id) = s.target {
            self.text_box_done(id);
        }
        self.editing_text = None;
        self.text_revision += 1;
        self.bump();
    }

    fn after_text_edit(&mut self, changed: bool) {
        self.text_revision += 1;
        if changed {
            self.bump();
            self.refresh_find();
        } else {
            self.bump_view();
        }
    }

    /// Appui de l'outil Texte : champ touché → curseur / mot / paragraphe ; sinon `hit = false`.
    pub fn text_pointer_down(&mut self, p: Vec2, shift: bool, meta: bool, now: f64) -> TextOutcome {
        let mut out = TextOutcome::default();
        let Some(target) = self.text_hit(p) else { return out };
        out.hit = true;
        let (t0, p0, n) = self.text_clicks;
        let clicks = if now - t0 <= MULTI_CLICK_MS && (p - p0).length() <= MULTI_CLICK_PT { (n % 3) + 1 } else { 1 };
        self.text_clicks = (now, p, clicks);
        self.text_begin(target);
        let Some(g) = self.field_geom(target) else { return out };
        let mods = Modifiers { shift, meta, ctrl: false, alt: false };
        let pt = g.local(p);
        let Some(s) = self.text_session.as_mut() else { return out };
        let req = s.editor.pointer_down(&mut self.note, &g.layout, pt, clicks, mods, crate::now_ms());
        match req {
            Some(UiRequest::OpenLink(url)) => out.open_link = Some(url),
            Some(UiRequest::CheckboxToggled(_)) => out.changed = true,
            _ => {}
        }
        self.after_text_edit(out.changed);
        out
    }

    /// Glisser de la sélection.
    pub fn text_pointer_drag(&mut self, p: Vec2) {
        let Some(target) = self.text_session.as_ref().map(|s| s.target) else { return };
        let Some(g) = self.field_geom(target) else { return };
        if let Some(s) = self.text_session.as_mut() {
            s.editor.pointer_drag(&self.note, &g.layout, g.local(p));
        }
        self.after_text_edit(false);
    }

    /// Fin du geste de sélection.
    pub fn text_pointer_up(&mut self) {
        if let Some(s) = self.text_session.as_mut() {
            s.editor.pointer_up();
        }
    }

    /// Lien sous un point (⌘ + clic hors édition).
    pub fn link_at(&mut self, p: Vec2) -> Option<String> {
        let target = self.text_hit(p)?;
        let g = self.field_geom(target)?;
        g.layout.link_at(g.local(p))
    }

    /// Touche (nom : `"left"`, `"backspace"`, `"enter"`, `"tab"`, `"escape"`… ou un caractère
    /// avec ⌘ / Ctrl pour les raccourcis).
    pub fn text_key(&mut self, name: &str, shift: bool, alt: bool, ctrl: bool, meta: bool) -> TextOutcome {
        let mut out = TextOutcome::default();
        let Some(key) = key_of(name) else { return out };
        let Some(target) = self.text_session.as_ref().map(|s| s.target) else { return out };
        if key == Key::Escape && self.text_session.as_ref().is_some_and(|s| s.editor.slash.is_none() && s.editor.emoji.is_none() && s.editor.preedit.is_none()) {
            self.text_end();
            out.ended = true;
            return out;
        }
        // Tab dans un tableau : cellule suivante / précédente.
        if let (Key::Tab, FieldTarget::Cell { table, row, col, .. }) = (&key, target) {
            if let Some(m) = nb_text::table::TableModel::read(self.note.state(), table) {
                let next = m.next_cell(row, col, shift);
                let (r, c) = match next {
                    Some(rc) => rc,
                    None if !shift => {
                        // Tab dans la dernière cellule : nouvelle ligne.
                        nb_text::table::insert_axis(&mut self.note, table, Axis::Rows, m.rows.len(), 1);
                        out.changed = true;
                        (m.rows.len(), 0)
                    }
                    None => (row, col),
                };
                let field = nb_text::table::TableModel::read(self.note.state(), table).and_then(|m| m.cells.get(r).and_then(|x| x.get(c)).copied().flatten()).unwrap_or(BODY_TEXT);
                self.text_begin(FieldTarget::Cell { table, row: r, col: c, field });
                self.after_text_edit(out.changed);
                return out;
            }
        }
        let g = self.field_geom(target);
        let ev = KeyEvent { key, mods: Modifiers { shift, alt, ctrl, meta } };
        let now = crate::now_ms();
        let Some(s) = self.text_session.as_mut() else { return out };
        let r = s.editor.handle_key(&mut self.note, g.as_ref().map(|g| &g.layout), &ev, now);
        out.changed = r.changed;
        match r.request {
            Some(UiRequest::Copy(d)) | Some(UiRequest::Cut(d)) => out.clipboard = Some(ClipOut { plain: d.plain, html: d.html }),
            Some(UiRequest::Paste(_)) => out.wants_paste = true,
            Some(UiRequest::EditLink { url, text }) => {
                s.edit_link = Some((url.clone(), text.clone()));
                out.edit_link = Some((url, text));
            }
            Some(UiRequest::OpenLink(u)) => out.open_link = Some(u),
            Some(UiRequest::Find) => out.open_find = true,
            _ => {}
        }
        self.after_text_edit(out.changed);
        out
    }

    /// Texte tapé (caractères imprimables, collage de texte brut).
    pub fn text_insert(&mut self, text: &str) -> TextOutcome {
        let now = crate::now_ms();
        let Some(s) = self.text_session.as_mut() else { return TextOutcome::default() };
        if s.editor.preedit.is_some() {
            s.editor.commit_preedit(&mut self.note, text, now);
        } else {
            s.editor.insert_text(&mut self.note, text, now);
        }
        self.after_text_edit(true);
        TextOutcome { changed: true, ..Default::default() }
    }

    /// Différence du champ caché rejouée autour du curseur ([`crate::ime::ime_diff`]). Une
    /// insertion pure au curseur remplace la sélection éventuelle, comme une frappe.
    pub fn text_apply_ime(&mut self, e: &crate::ime::ImeEdit) -> TextOutcome {
        if e.is_noop() {
            return TextOutcome::default();
        }
        let now = crate::now_ms();
        let Some(s) = self.text_session.as_mut() else { return TextOutcome::default() };
        let n = s.editor.len();
        let pure_insert = e.move_before == 0 && e.delete_before == 0 && e.delete_after == 0;
        if !(pure_insert && !s.editor.selection.is_collapsed()) {
            let c = s.editor.selection.focus.min(n);
            let at = (c as i64 + e.move_before as i64).clamp(0, n as i64) as usize;
            let from = at.saturating_sub(e.delete_before as usize);
            let to = (at + e.delete_after as usize).min(n);
            if from < to {
                if e.insert.is_empty() {
                    s.editor.delete_range(&mut self.note, from..to, now);
                } else {
                    s.editor.set_selection(&self.note, from, to);
                }
            } else {
                s.editor.set_selection(&self.note, at, at);
            }
        }
        if !e.insert.is_empty() {
            if s.editor.preedit.is_some() {
                s.editor.commit_preedit(&mut self.note, &e.insert, now);
            } else {
                s.editor.insert_text(&mut self.note, &e.insert, now);
            }
        }
        if e.move_after != 0 {
            let n = s.editor.len();
            let c = (s.editor.selection.focus as i64 + e.move_after as i64).clamp(0, n as i64) as usize;
            s.editor.set_selection(&self.note, c, c);
        }
        let changed = e.changes_text();
        self.after_text_edit(changed);
        TextOutcome { changed, ..Default::default() }
    }

    /// Composition IME (texte provisoire, affiché mais pas écrit) ; `cursor` en octets UTF-8.
    pub fn text_preedit(&mut self, text: &str, cursor: Option<(usize, usize)>) {
        let now = crate::now_ms();
        if let Some(s) = self.text_session.as_mut() {
            s.editor.set_preedit(&mut self.note, text, cursor.map(|(a, b)| a.min(b)..a.max(b)), now);
        }
        self.after_text_edit(false);
    }

    /// Valide la composition IME.
    pub fn text_commit_preedit(&mut self, text: &str) -> TextOutcome {
        let now = crate::now_ms();
        let Some(s) = self.text_session.as_mut() else { return TextOutcome::default() };
        s.editor.commit_preedit(&mut self.note, text, now);
        self.after_text_edit(true);
        TextOutcome { changed: true, ..Default::default() }
    }

    /// Abandonne la composition IME.
    pub fn text_cancel_preedit(&mut self) {
        if let Some(s) = self.text_session.as_mut() {
            s.editor.cancel_preedit();
        }
        self.after_text_edit(false);
    }

    /// Sélection (rangs de caractères ; `a == b` : curseur).
    pub fn text_set_selection(&mut self, a: usize, b: usize) {
        if let Some(s) = self.text_session.as_mut() {
            let n = s.editor.len();
            s.editor.set_selection(&self.note, a.min(n), b.min(n));
        }
        self.after_text_edit(false);
    }

    /// Copie de la sélection.
    pub fn text_copy(&self) -> Option<ClipOut> {
        let s = self.text_session.as_ref()?;
        let d = s.editor.copy();
        Some(ClipOut { plain: d.plain, html: d.html })
    }

    /// Couper.
    pub fn text_cut(&mut self) -> Option<ClipOut> {
        let now = crate::now_ms();
        let s = self.text_session.as_mut()?;
        let d = s.editor.cut(&mut self.note, now);
        self.after_text_edit(true);
        Some(ClipOut { plain: d.plain, html: d.html })
    }

    /// Coller (texte brut et, si présent, HTML : styles repris) ; `match_style` : ⌘⇧V.
    pub fn text_paste(&mut self, plain: &str, html: Option<&str>, match_style: bool) -> TextOutcome {
        let now = crate::now_ms();
        let Some(s) = self.text_session.as_mut() else { return TextOutcome::default() };
        let data = ClipboardData { plain: plain.to_owned(), html: html.map(str::to_owned), markdown: None, rich: None };
        s.editor.paste(&mut self.note, &data, if match_style { PasteMode::MatchStyle } else { PasteMode::Rich }, now);
        self.after_text_edit(true);
        TextOutcome { changed: true, ..Default::default() }
    }

    /// Pose (ou remplace) un lien sur la sélection ; sélection vide : insère `text` lié.
    pub fn text_set_link(&mut self, url: &str, text: Option<&str>) -> bool {
        let now = crate::now_ms();
        let Some(s) = self.text_session.as_mut() else { return false };
        s.editor.set_link(&mut self.note, url, text, now);
        s.edit_link = None;
        self.after_text_edit(true);
        true
    }

    /// Retire le lien sous le curseur ou sur la sélection.
    pub fn text_remove_link(&mut self) -> bool {
        let now = crate::now_ms();
        let Some(s) = self.text_session.as_mut() else { return false };
        s.editor.remove_link(&mut self.note, now);
        s.edit_link = None;
        self.after_text_edit(true);
        true
    }

    /// Demande ⌘K depuis l'interface (bouton) : renvoie (URL actuelle, texte sélectionné).
    pub fn text_link_request(&mut self) -> Option<(Option<String>, String)> {
        let s = self.text_session.as_mut()?;
        let r = s.editor.selection.range();
        let url = s.editor.link_range_at(r.start).map(|x| x.1);
        let text = s.editor.selected_text();
        s.edit_link = Some((url.clone(), text.clone()));
        Some((url, text))
    }

    /// Mise en forme de la session (sélection courante ; vide = style de saisie).
    pub fn text_format_session(&mut self, f: TextFormat) -> bool {
        let now = crate::now_ms();
        let Some(s) = self.text_session.as_mut() else { return false };
        use nb_text::editor::CharAttr;
        let ed = &mut s.editor;
        let note = &mut self.note;
        match f {
            TextFormat::Bold => ed.toggle(note, CharAttr::Bold, now),
            TextFormat::Italic => ed.toggle(note, CharAttr::Italic, now),
            TextFormat::Underline => ed.toggle(note, CharAttr::Underline, now),
            TextFormat::Strikethrough => ed.toggle(note, CharAttr::Strikethrough, now),
            TextFormat::BulletList => ed.toggle_list(note, nb_model::text::ListKind::Bullet, now),
            TextFormat::NumberedList => ed.toggle_list(note, nb_model::text::ListKind::Number, now),
            TextFormat::Checklist => ed.toggle_list(note, nb_model::text::ListKind::CheckBox, now),
            TextFormat::Size(sz) => ed.set_char_style(note, nb_model::text::CharStylePatch { font_size: Some(Some(sz)), ..Default::default() }, now),
            TextFormat::Color(c) => ed.set_char_style(note, nb_model::text::CharStylePatch { color: Some(Some(nb_ink::model::color_to_model(c.to_ink()))), ..Default::default() }, now),
            TextFormat::Slash(i) if ed.emoji.as_ref().is_some_and(|m| m.visible()) => {
                // Menu « : » : la ligne `i` est choisie.
                if let Some(m) = ed.emoji.as_mut() {
                    m.active = i.min(m.results.len().saturating_sub(1));
                }
                ed.apply_emoji_selection(note, now);
            }
            TextFormat::Slash(i) => {
                // Menu « / » ouvert : la commande remplace « /requête » ; sinon au curseur.
                let cmd = match &ed.slash {
                    Some(m) => m.filtered.get(i).copied(),
                    None => crate::text::slash_commands().get(i).map(|c| c.0),
                };
                if let Some(cmd) = cmd {
                    let trigger = ed.slash.as_ref().map(|m| m.trigger).unwrap_or(ed.selection.range().start);
                    let _ = ed.apply_slash_command(note, trigger, cmd, now);
                }
            }
        }
        self.after_text_edit(true);
        true
    }

    /// Annuler pendant l'édition (la sélection suit).
    pub(crate) fn text_undo(&mut self, redo: bool) -> Option<bool> {
        let s = self.text_session.as_mut()?;
        let r = if redo { s.editor.redo(&mut self.note) } else { s.editor.undo(&mut self.note) };
        self.after_text_edit(true);
        Some(r)
    }

    /// Ops distantes : la session suit ses caractères.
    pub(crate) fn text_sync_remote(&mut self) {
        if let Some(s) = self.text_session.as_mut() {
            s.editor.sync_remote(&self.note);
        }
        self.text_revision += 1;
    }

    /// État de l'édition pour l'interface (repère de la vue).
    pub fn text_ui(&self) -> Option<TextUi> {
        let s = self.text_session.as_ref()?;
        let g = self.field_geom(s.target)?;
        let vp = self.viewport;
        let to_view = |r: Rect| {
            let (x, y) = vp.doc_to_screen(r.min);
            crate::types::Rect { x, y, w: r.width() * vp.zoom, h: r.height() * vp.zoom }
        };
        let caret = if s.editor.preedit.is_some() { s.editor.ime_cursor_area(&g.layout) } else { g.layout.caret_rect(s.editor.selection.caret_pos(), 1.5) };
        let a = s.editor.attributes();
        let r = s.editor.selection.range();
        // Cellule : le cadre est celui du tableau entier (la barre se place au-dessus).
        let frame = match s.target {
            FieldTarget::Cell { table, .. } => self.table_frame(table).unwrap_or(g.frame),
            _ => g.frame,
        };
        Some(TextUi {
            field: s.target.key(),
            body: s.target == FieldTarget::Body,
            cell: matches!(s.target, FieldTarget::Cell { .. }),
            frame: to_view(frame),
            caret: to_view(g.doc_rect(&caret)),
            selection: (r.start, r.end),
            composing: s.editor.preedit.is_some(),
            slash: s.editor.slash.as_ref().map(|m| (m.filtered.iter().map(|c| c.label_fr().to_string()).collect(), m.active)),
            emoji: s.editor.emoji.as_ref().filter(|m| m.visible()).map(|m| (m.results.iter().map(|e| format!("{} {}", e.emoji, e.name)).collect(), m.active)),
            bold: a.bold == Some(true),
            italic: a.italic == Some(true),
            underline: a.underline == Some(true),
            strikethrough: a.strikethrough == Some(true),
            link: s.editor.link_range_at(r.start).map(|x| x.1),
        })
    }

    /// Cadre d'un tableau (pt du document).
    fn table_frame(&self, table: EntityId) -> Option<Rect> {
        let svc = self.svc()?;
        let state = self.note.state();
        let pl = state.live_entity(table)?.placement.clone()?;
        let o = self.page_min(pl.page.value)? + vec2(pl.origin.value.x, pl.origin.value.y);
        let tl = svc.layout_table(state, table, None)?;
        Some(Rect::new(o.x, o.y, o.x + tl.size.width, o.y + tl.size.height))
    }

    /// Marques de la couche en direct (pt du document) : curseur, sélection, occurrences de la
    /// recherche (`true` = occurrence courante).
    pub fn text_marks(&self) -> (Option<Rect>, Vec<Rect>, Vec<(Rect, bool)>) {
        let mut caret = None;
        let mut sel = Vec::new();
        if let Some(s) = self.text_session.as_ref() {
            if let Some(g) = self.field_geom(s.target) {
                let r = s.editor.selection.range();
                if r.is_empty() {
                    let c = if s.editor.preedit.is_some() { s.editor.ime_cursor_area(&g.layout) } else { g.layout.caret_rect(s.editor.selection.caret_pos(), 1.5) };
                    caret = Some(g.doc_rect(&c));
                } else {
                    sel = g.layout.selection_rects(r).iter().map(|x| g.doc_rect(x)).collect();
                }
            }
        }
        let mut found = Vec::new();
        if let Some(f) = self.find.as_ref() {
            let mut cache: Vec<(FieldTarget, FieldGeom)> = Vec::new();
            for (i, (t, range)) in f.matches.iter().enumerate() {
                if !cache.iter().any(|(c, _)| c == t) {
                    if let Some(g) = self.field_geom(*t) {
                        cache.push((*t, g));
                    }
                }
                if let Some((_, g)) = cache.iter().find(|(c, _)| c == t) {
                    for (r, _) in nb_text::geometry::range_line_rects(&g.layout, range.clone(), false) {
                        found.push((g.doc_rect(&r), Some(i) == f.current));
                    }
                }
            }
        }
        (caret, sel, found)
    }

    // ------------------------------------------------------------------ recherche

    fn target_of_key(&self, key: TextKey) -> Option<FieldTarget> {
        let state = self.note.state();
        Some(match key {
            TextKey::Body => FieldTarget::Body,
            TextKey::Entity(e) => FieldTarget::Block(e),
            TextKey::Cell { table, row, column } => {
                let m = nb_text::table::TableModel::read(state, table)?;
                let r = m.rows.iter().position(|x| *x == row)?;
                let c = m.columns.iter().position(|x| *x == column)?;
                let field = nb_text::find::field_of(state, key)?;
                FieldTarget::Cell { table, row: r, col: c, field }
            }
        })
    }

    /// Recherche dans toute la note (corps, zones, cellules). Renvoie (occurrences, courante).
    pub fn find_in_note(&mut self, query: &str, case_sensitive: bool, whole_word: bool) -> (usize, Option<usize>) {
        let options = FindOptions { case_sensitive, whole_word, ..FindOptions::default() };
        let mut f = NoteFind { query: query.to_owned(), options, ..Default::default() };
        if !query.is_empty() {
            let exact = || nb_text::find::find_in_note(self.note.state(), query, options).into_iter().map(|m| (m.field, m.range)).collect::<Vec<_>>();
            let found: Vec<(TextKey, Range<usize>)> = if case_sensitive || whole_word {
                // Options exactes : moteur de recherche de `nb-text`.
                exact()
            } else {
                // Par défaut : `nb-search` (mots : accents et casse ignorés, préfixe, fautes de
                // frappe) ; à défaut, une sous-chaîne au milieu d'un mot (`nb-text`).
                let words: Vec<_> = crate::search::find_in_state(self.note_id, self.note.state(), query)
                    .into_iter()
                    .filter_map(|m| match m.key {
                        nb_search::SegmentKey::Text(k) => Some((k, m.range)),
                        _ => None,
                    })
                    .collect();
                if words.is_empty() {
                    exact()
                } else {
                    words
                }
            };
            for (key, range) in found {
                if key == TextKey::Body && self.layout != Layout::Pageless {
                    continue;
                }
                if let Some(t) = self.target_of_key(key) {
                    f.matches.push((t, range));
                }
            }
        }
        f.current = if f.matches.is_empty() { None } else { Some(0) };
        self.find = Some(f);
        self.reveal_find();
        self.text_revision += 1;
        self.bump_view();
        self.find_status()
    }

    /// (occurrences, courante) de la recherche ouverte.
    pub fn find_status(&self) -> (usize, Option<usize>) {
        self.find.as_ref().map(|f| (f.matches.len(), f.current)).unwrap_or((0, None))
    }

    /// Occurrence suivante (`dir` > 0) ou précédente, circulaire.
    pub fn find_step(&mut self, dir: i32) -> (usize, Option<usize>) {
        if let Some(f) = self.find.as_mut() {
            let n = f.matches.len();
            if n > 0 {
                f.current = Some(match f.current {
                    None => 0,
                    Some(c) if dir >= 0 => (c + 1) % n,
                    Some(c) => (c + n - 1) % n,
                });
            }
        }
        self.reveal_find();
        self.text_revision += 1;
        self.bump_view();
        self.find_status()
    }

    /// Fait défiler la vue jusqu'à l'occurrence courante.
    fn reveal_find(&mut self) {
        let Some((t, range)) = self.find.as_ref().and_then(|f| f.current.and_then(|c| f.matches.get(c).cloned())) else { return };
        let Some(g) = self.field_geom(t) else { return };
        let Some(r) = nb_text::geometry::range_line_rects(&g.layout, range, false).first().map(|(r, _)| g.doc_rect(r)) else { return };
        let v = self.viewport.visible();
        if !v.contains(r.min) || !v.contains(r.max) {
            let c = vec2((r.min.x + r.max.x) * 0.5, (r.min.y + r.max.y) * 0.5);
            let (w, h) = (v.width(), v.height());
            self.viewport.origin = vec2(c.x - w * 0.5, c.y - h * 0.4);
            self.bump_view();
        }
    }

    fn refresh_find(&mut self) {
        let Some(f) = self.find.clone() else { return };
        let cur = f.current;
        self.find_in_note(&f.query, f.options.case_sensitive, f.options.whole_word);
        if let (Some(nf), Some(c)) = (self.find.as_mut(), cur) {
            let n = nf.matches.len();
            nf.current = if n == 0 { None } else { Some(c.min(n - 1)) };
        }
    }

    /// Remplace l'occurrence courante puis passe à la suivante.
    pub fn replace_current(&mut self, replacement: &str) -> (usize, Option<usize>) {
        let Some((t, range)) = self.find.as_ref().and_then(|f| f.current.and_then(|c| f.matches.get(c).cloned())) else { return self.find_status() };
        let now = crate::now_ms();
        self.text_end();
        let mut ed = TextEditor::new(&self.note, t.field());
        ed.replace_range(&mut self.note, range, replacement, now);
        ed.close_undo_group(&mut self.note);
        self.bump();
        self.refresh_find();
        self.reveal_find();
        self.find_status()
    }

    /// Remplace toutes les occurrences (une étape d'annulation). Renvoie le nombre remplacé.
    pub fn replace_all(&mut self, replacement: &str) -> usize {
        let Some(f) = self.find.clone() else { return 0 };
        if f.query.is_empty() {
            return 0;
        }
        let now = crate::now_ms();
        self.text_end();
        let mut fields: Vec<FieldTarget> = Vec::new();
        for (t, _) in &f.matches {
            if !fields.contains(t) {
                fields.push(*t);
            }
        }
        self.close_group();
        self.note.undo_manager().begin_group();
        let mut n = 0;
        for t in fields {
            let mut ed = TextEditor::new(&self.note, t.field());
            n += ed.replace_all(&mut self.note, &f.query, replacement, f.options, now);
        }
        self.note.undo_manager().end_group();
        self.bump();
        self.refresh_find();
        n
    }

    /// Ferme la recherche.
    pub fn find_close(&mut self) {
        self.find = None;
        self.text_revision += 1;
        self.bump_view();
    }

    // ------------------------------------------------------------------ tableaux, formules

    fn place_at(&self, at: Option<Vec2>, size: Size) -> (nb_model::ids::PageId, Point) {
        let v = self.viewport.visible();
        let c = at.unwrap_or(vec2((v.min.x + v.max.x) * 0.5, (v.min.y + v.max.y) * 0.5));
        let i = self.page_at_doc(c);
        let pg = &self.pages[i];
        let r = pg.rect;
        let x = (c.x - size.width * 0.5).clamp(r.min.x, (r.max.x - size.width).max(r.min.x));
        let y = (c.y - size.height * 0.5).clamp(r.min.y, (r.max.y - size.height).max(r.min.y));
        (pg.id, Point::new(x - r.min.x, y - r.min.y))
    }

    /// Insère un tableau `rows` × `cols` (ligne d'en-tête) au point ou au centre de la vue, et
    /// ouvre sa première cellule.
    pub fn insert_table(&mut self, rows: u32, cols: u32, at: Option<Vec2>) -> EntityId {
        let (rows, cols) = (rows.clamp(1, 50), cols.clamp(1, 20));
        let size = Size::new(cols as f32 * nb_text::table::DEFAULT_COLUMN_WIDTH, rows as f32 * nb_text::table::DEFAULT_ROW_HEIGHT);
        self.ensure_page();
        let (page, origin) = self.place_at(at, size);
        self.text_end();
        self.close_group();
        let id = nb_text::table::create_table(&mut self.note, page, origin, rows, cols, true);
        self.bump();
        self.text_begin(FieldTarget::Cell { table: id, row: 0, col: 0, field: BODY_TEXT });
        id
    }

    /// Opération sur le tableau de la cellule éditée : 0 ligne dessous, 1 ligne dessus,
    /// 2 colonne à droite, 3 colonne à gauche, 4 supprimer la ligne, 5 supprimer la colonne,
    /// 6 basculer la ligne d'en-tête.
    pub fn table_op(&mut self, op: u8) -> bool {
        let Some(FieldTarget::Cell { table, row, col, .. }) = self.text_session.as_ref().map(|s| s.target) else { return false };
        let Some(m) = nb_text::table::TableModel::read(self.note.state(), table) else { return false };
        self.text_end();
        self.close_group();
        let done = match op {
            0 => nb_text::table::insert_axis(&mut self.note, table, Axis::Rows, row + 1, 1).is_some(),
            1 => nb_text::table::insert_axis(&mut self.note, table, Axis::Rows, row, 1).is_some(),
            2 => nb_text::table::insert_axis(&mut self.note, table, Axis::Columns, col + 1, 1).is_some(),
            3 => nb_text::table::insert_axis(&mut self.note, table, Axis::Columns, col, 1).is_some(),
            4 if m.rows.len() > 1 => nb_text::table::delete_axis(&mut self.note, table, Axis::Rows, row).is_some(),
            5 if m.columns.len() > 1 => nb_text::table::delete_axis(&mut self.note, table, Axis::Columns, col).is_some(),
            6 => {
                nb_text::table::set_header_row(&mut self.note, table, !m.header_row);
                true
            }
            _ => false,
        };
        self.bump();
        if let Some(m) = nb_text::table::TableModel::read(self.note.state(), table) {
            let (r, c) = (row.min(m.rows.len().saturating_sub(1)), col.min(m.columns.len().saturating_sub(1)));
            let r = if op == 0 { r + 1 } else { r }.min(m.rows.len().saturating_sub(1));
            let c = if op == 2 { c + 1 } else { c }.min(m.columns.len().saturating_sub(1));
            let field = m.cells.get(r).and_then(|x| x.get(c)).copied().flatten().unwrap_or(BODY_TEXT);
            self.text_begin(FieldTarget::Cell { table, row: r, col: c, field });
        }
        done
    }

    fn math_size(&mut self, latex: &str) -> Size {
        let svc = self.text_service();
        match svc.layout_math(latex, nb_text::style::DEFAULT_TEXT_COLOR) {
            Ok(m) => Size::new(m.width + 2.0 * MATH_PAD, m.height + 2.0 * MATH_PAD),
            Err(_) => Size::new((latex.chars().count() as f32 * 8.0).clamp(80.0, 400.0) + 2.0 * MATH_PAD, 28.0),
        }
    }

    /// Insère une formule LaTeX au point ou au centre de la vue.
    pub fn insert_math(&mut self, latex: &str, at: Option<Vec2>) -> EntityId {
        let size = self.math_size(latex);
        self.ensure_page();
        let (page, origin) = self.place_at(at, size);
        self.text_end();
        self.close_group();
        let id = self.note.create_block(page, origin, BlockProps { kind: BlockKind::Math, size, math_latex: Some(latex.to_owned()), ..Default::default() }, None);
        self.bump();
        id
    }

    /// Change la source d'une formule (taille du bloc ajustée).
    pub fn set_math_latex(&mut self, id: EntityId, latex: &str) -> bool {
        let is_math = matches!(self.note.state().live_entity(id).map(|e| &e.body), Some(EntityBody::Block(b)) if b.state.kind.value == BlockKind::Math);
        if !is_math {
            return false;
        }
        let size = self.math_size(latex);
        self.close_group();
        let patch = BlockPatch { math_latex: Some(Some(latex.to_owned())), size: Some(size), ..Default::default() };
        self.note.commit(Payload::ModifyBlocks { blocks: vec![id], placement: Box::default(), patch: Box::new(patch) });
        self.bump();
        true
    }

    /// Formule sous un point (édition de sa source).
    pub fn math_at(&self, p: Vec2) -> Option<(EntityId, String)> {
        let state = self.note.state();
        for e in state.live_entities() {
            let (EntityBody::Block(b), Some(pl)) = (&e.body, &e.placement) else { continue };
            if b.state.kind.value != BlockKind::Math {
                continue;
            }
            let Some(o) = self.page_min(pl.page.value).map(|m| m + vec2(pl.origin.value.x, pl.origin.value.y)) else { continue };
            let s = b.state.size.value;
            if Rect::new(o.x, o.y, o.x + s.width, o.y + s.height).contains(p) {
                return Some((e.id, b.state.math_latex.value.clone().unwrap_or_default()));
            }
        }
        None
    }

    /// Le corps de la note est-il éditable (disposition sans pages) ?
    pub fn body_editable(&self) -> bool {
        self.layout == Layout::Pageless
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{PointerEvent, PointerPhase, PointerSample};
    use nb_model::ids::SiteId;

    fn editor() -> EditorController {
        let mut e = EditorController::blank(SiteId(4));
        // Raccourcis à la manière d'Apple (⌘) quelle que soit la machine des tests.
        e.text_keys_apple = true;
        e.resize(800.0, 900.0);
        e.toolbox.activate_kind(crate::toolbox::ToolKind::Text);
        e.tool_changed();
        e
    }

    fn click(e: &mut EditorController, x: f32, y: f32, t: f64) -> crate::editor::Effect {
        let fx = e.pointer(&PointerEvent::single(PointerPhase::Down, PointerSample::mouse(x, y, t)), t);
        e.pointer(&PointerEvent::single(PointerPhase::Up, PointerSample::mouse(x, y, t + 10.0)), t + 10.0);
        fx
    }

    fn text_of(e: &EditorController, id: EntityId) -> String {
        e.note.state().text(id).map(|t| t.plain_text()).unwrap_or_default()
    }

    #[test]
    fn typing_navigation_ime_and_click_selection() {
        let mut e = editor();
        let fx = click(&mut e, 150.0, 200.0, 0.0);
        let id = fx.new_text_box.expect("zone créée");
        assert!(e.text_session.is_some());
        e.text_insert("Bonjour");
        e.text_insert(" le monde");
        assert_eq!(text_of(&e, id), "Bonjour le monde");
        // Navigation : ← ×5, retour arrière.
        for _ in 0..5 {
            e.text_key("left", false, false, false, false);
        }
        e.text_key("backspace", false, false, false, false);
        assert_eq!(text_of(&e, id), "Bonjour lemonde");
        // IME : composition affichée mais pas écrite, puis validée.
        e.text_preedit("に", None);
        assert_eq!(text_of(&e, id), "Bonjour lemonde");
        assert!(e.text_ui().unwrap().composing);
        e.text_commit_preedit("日");
        assert_eq!(text_of(&e, id), "Bonjour le日monde");
        // Double clic sur le premier mot : sélection du mot.
        let ui = e.text_ui().unwrap();
        let (x, y) = (ui.frame.x + 12.0, ui.frame.y + 10.0);
        click(&mut e, x, y, 1000.0);
        click(&mut e, x, y, 1100.0);
        let s = e.text_ui().unwrap().selection;
        assert_eq!((s.0, s.1), (0, 7), "mot « Bonjour »");
        // ⌘B sur la sélection, puis la touche ⌘C donne le texte.
        e.text_key("b", false, false, false, true);
        assert!(e.text_ui().unwrap().bold);
        let c = e.text_key("c", false, false, false, true);
        assert_eq!(c.clipboard.unwrap().plain, "Bonjour");
        // Marques : sélection visible, puis curseur après un clic simple.
        assert!(!e.text_marks().1.is_empty());
        click(&mut e, x, y, 5000.0);
        assert!(e.text_marks().0.is_some());
        // Échap termine ; une zone vidée disparaît.
        assert!(e.text_key("escape", false, false, false, false).ended);
        assert!(e.text_session.is_none());
    }

    /// Champ caché gardé par la coquille : le clavier renvoie tout le champ (Gboard), corrige un
    /// mot, remplace un accent ; seule la différence est rejouée (pas de « BonjourOnjour »).
    #[test]
    fn ime_field_diff_replayed_on_the_note() {
        use crate::commands::{EditCommand, EditReply};
        let mut e = editor();
        let id = click(&mut e, 150.0, 200.0, 0.0).new_text_box.expect("zone créée");
        // Miroir du champ de la coquille (texte, curseur en caractères).
        let mut field = (String::new(), 0usize);
        let mut send = |e: &mut EditorController, new: &str, caret: usize| {
            let d = crate::ime::ime_diff(&field.0, new, field.1, caret);
            let r = e.apply(EditCommand::TextImeEdit { move_before: d.move_before, delete_before: d.delete_before, delete_after: d.delete_after, insert: d.insert, move_after: d.move_after }, 0.0);
            assert!(!matches!(r, EditReply::Error { .. }), "{r:?}");
            field = (new.to_string(), caret);
        };
        for (i, w) in ["B", "Bo", "Bon", "Bonj", "Bonjo", "Bonjou", "Bonjour"].iter().enumerate() {
            send(&mut e, w, i + 1);
        }
        assert_eq!(text_of(&e, id), "Bonjour");
        send(&mut e, "Bonjour le chta", 15);
        // Correction automatique au milieu, curseur resté en fin de champ.
        send(&mut e, "Bonjour le chat", 15);
        assert_eq!(text_of(&e, id), "Bonjour le chat");
        // Menu des accents : « e » → « é » ; puis retour arrière par le clavier.
        send(&mut e, "Bonjour le chat e", 17);
        send(&mut e, "Bonjour le chat é", 17);
        send(&mut e, "Bonjour le chat ", 16);
        assert_eq!(text_of(&e, id), "Bonjour le chat ");
        // Dictée qui réécrit « le chat » ; le curseur suit.
        send(&mut e, "Bonjour mon ami ", 16);
        assert_eq!(text_of(&e, id), "Bonjour mon ami ");
        assert_eq!(e.text_ui().unwrap().selection, (16, 16));
        // Rien de changé : aucune op.
        let ops = e.note.log().len();
        send(&mut e, "Bonjour mon ami ", 16);
        assert_eq!(e.note.log().len(), ops);
    }

    #[test]
    fn markdown_slash_link_and_paste() {
        let mut e = editor();
        let id = click(&mut e, 150.0, 200.0, 0.0).new_text_box.unwrap();
        // Saisie touche par touche (comme la coquille) : « - » puis espace → puce.
        e.text_insert("-");
        e.text_insert(" ");
        e.text_insert("liste");
        let st = e.note.state().text(id).unwrap();
        assert_eq!(st.plain_text(), "liste", "raccourci Markdown « - » → puce");
        e.text_key("enter", false, false, false, false);
        e.text_insert("/");
        assert!(e.text_ui().unwrap().slash.is_some(), "menu « / »");
        e.text_key("escape", false, false, false, false);
        assert!(e.text_session.is_some(), "Échap ferme d'abord le menu");
        e.text_key("backspace", false, false, false, false);
        // Lien sur une sélection.
        e.text_insert("site");
        let n = e.text_session.as_ref().unwrap().editor.len();
        e.text_set_selection(n - 4, n);
        let k = e.text_key("k", false, false, false, true);
        assert!(k.edit_link.is_some(), "⌘K ouvre le popover de lien");
        assert!(e.text_set_link("https://exemple.org", None));
        e.text_set_selection(n - 2, n - 2);
        assert_eq!(e.text_ui().unwrap().link.as_deref(), Some("https://exemple.org"));
        // Collage HTML : gras repris.
        e.text_paste("gras", Some("<b>gras</b>"), false);
        assert!(text_of(&e, id).contains("gras"));
    }

    #[test]
    fn find_replace_across_blocks() {
        let mut e = editor();
        let a = click(&mut e, 150.0, 150.0, 0.0).new_text_box.unwrap();
        e.text_insert("chat et chat");
        e.text_end();
        let b = click(&mut e, 150.0, 450.0, 2000.0).new_text_box.unwrap();
        e.text_insert("un chat");
        e.text_end();
        assert_eq!(e.find_in_note("chat", false, false), (3, Some(0)));
        assert_eq!(e.find_step(1).1, Some(1));
        assert_eq!(e.find_step(-1).1, Some(0));
        assert_eq!(e.text_marks().2.len(), 3);
        // Remplacer la courante, puis tout.
        e.replace_current("chien");
        assert_eq!(text_of(&e, a), "chien et chat");
        assert_eq!(e.find_status().0, 2);
        assert_eq!(e.replace_all("loup"), 2);
        assert_eq!(text_of(&e, a), "chien et loup");
        assert_eq!(text_of(&e, b), "un loup");
        e.undo();
        assert_eq!(text_of(&e, b), "un chat", "remplacer tout : une étape");
        e.find_close();
        assert!(e.text_marks().2.is_empty());
    }

    #[test]
    fn tables_and_math_blocks() {
        let mut e = editor();
        let t = e.insert_table(2, 3, None);
        assert!(matches!(e.text_session.as_ref().map(|s| s.target), Some(FieldTarget::Cell { row: 0, col: 0, .. })));
        e.text_insert("A");
        e.text_key("tab", false, false, false, false);
        e.text_insert("B");
        let m = nb_text::table::TableModel::read(e.note.state(), t).unwrap();
        assert_eq!((m.rows.len(), m.columns.len()), (2, 3));
        assert!(e.table_op(0), "ligne dessous");
        assert!(e.table_op(2), "colonne à droite");
        let m = nb_text::table::TableModel::read(e.note.state(), t).unwrap();
        assert_eq!((m.rows.len(), m.columns.len()), (3, 4));
        let cell0 = m.cells[0][0].unwrap();
        assert_eq!(text_of(&e, cell0), "A");
        assert!(e.table_op(4), "supprimer la ligne");
        e.text_end();
        // Formule.
        let f = e.insert_math("\\frac{a}{b}", None);
        assert!(e.set_math_latex(f, "x^2 + y^2"));
        let p = {
            let st = e.note.state();
            let pl = st.live_entity(f).unwrap().placement.clone().unwrap();
            e.pages[0].rect.min + vec2(pl.origin.value.x + 4.0, pl.origin.value.y + 4.0)
        };
        assert_eq!(e.math_at(p).map(|x| x.1), Some("x^2 + y^2".to_string()));
        #[cfg(feature = "canvas")]
        {
            let svc = e.text_service();
            let runs = svc.page_runs(&e);
            assert!(runs.pages[0].len() > 4, "tableau et formule dessinés");
        }
    }

    #[test]
    fn pageless_body_editing() {
        let mut e = editor();
        e.set_layout(Layout::Pageless);
        assert!(e.body_editable());
        // Clic en haut de la colonne : le corps passe en édition.
        let (x, y) = e.viewport.doc_to_screen(e.pages[0].rect.min + vec2(80.0, 50.0));
        let fx = click(&mut e, x, y, 0.0);
        assert!(fx.new_text_box.is_none());
        assert_eq!(e.text_session.as_ref().map(|s| s.target), Some(FieldTarget::Body));
        e.text_insert("#");
        e.text_insert(" ");
        e.text_insert("Titre");
        e.text_key("enter", false, false, false, false);
        e.text_insert("Corps du texte.");
        assert_eq!(e.note.state().text(BODY_TEXT).unwrap().plain_text(), "Titre\nCorps du texte.");
        assert!(e.text_ui().unwrap().body);
        // Plus bas : nouvelle zone de texte (hors de la colonne du corps).
        let (x2, y2) = e.viewport.doc_to_screen(e.pages[0].rect.min + vec2(80.0, 600.0));
        assert!(click(&mut e, x2, y2, 3000.0).new_text_box.is_some());
        #[cfg(feature = "canvas")]
        {
            let svc = e.text_service();
            assert!(!svc.page_runs(&e).pages[0].is_empty());
        }
    }

    /// Même chemin par la couche de commandes (`AppCore::dispatch(Command::Edit)`).
    #[test]
    fn text_commands_through_apply() {
        use crate::commands::{EditCommand as C, EditReply};
        let mut e = editor();
        let fx = e.apply(C::Pointer { event: PointerEvent::single(PointerPhase::Down, PointerSample::mouse(150.0, 200.0, 0.0)) }, 0.0);
        let EditReply::Effect(r) = fx else { panic!("{fx:?}") };
        assert!(r.new_text_box.is_some());
        e.apply(C::TextInsert { text: "Encre".into() }, 1.0);
        e.apply(C::TextKey { key: "a".into(), shift: false, alt: false, ctrl: false, meta: true }, 2.0);
        let EditReply::Text(c) = e.apply(C::TextCopy, 3.0) else { panic!() };
        assert_eq!(c.clipboard_plain.as_deref(), Some("Encre"));
        let EditReply::Text(k) = e.apply(C::TextKey { key: "f".into(), shift: false, alt: false, ctrl: false, meta: true }, 4.0) else { panic!() };
        assert!(k.open_find);
        let EditReply::Text(f) = e.apply(C::Find { query: "cre".into(), case_sensitive: false, whole_word: false }, 5.0) else { panic!() };
        assert_eq!((f.find_count, f.find_current), (1, Some(0)));
        let EditReply::Text(r) = e.apply(C::ReplaceAll { replacement: "CRE".into() }, 6.0) else { panic!() };
        assert!(r.changed);
        e.apply(C::TextEnd, 7.0);
        assert!(e.text_session.is_none());
        let EditReply::Created { .. } = e.apply(C::InsertTable { rows: 2, cols: 2, at: None }, 8.0) else { panic!() };
        let EditReply::Text(t) = e.apply(C::TableOp { op: 2 }, 9.0) else { panic!() };
        assert!(t.changed);
        let EditReply::Created { id } = e.apply(C::InsertMath { latex: "a^2".into(), at: Some((300.0, 500.0)) }, 10.0) else { panic!() };
        assert!(matches!(e.apply(C::SetMathLatex { id, latex: "b^2".into() }, 11.0), EditReply::Text(_)));
        // Corps refusé hors disposition sans pages.
        assert!(matches!(e.apply(C::TextFocus { id: "body".into() }, 12.0), EditReply::Error { .. }));
    }
}
