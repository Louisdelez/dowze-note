//! Relecture synchronisée (« Note Replay ») : état visible de la note à un instant de lecture,
//! révélation progressive des traits, et correspondance inverse « toucher → instant ».
//!
//! Deux niveaux :
//! * [`ReplayIndex`] / [`ReplayController`] : rapide, par image. Chaque entité a un instant de
//!   création (son temps audio, `Entity::audio_time`) et, pour l'encre, une durée de tracé
//!   (`InkState::audio_duration`). Le tracé est révélé de `audio_time` à
//!   `audio_time + audio_duration`, au prorata de la longueur d'arc ([`partial_path`]). Le
//!   texte est révélé caractère par caractère (temps audio de l'op qui a inséré le caractère).
//! * [`ExactReplay`] : l'état complet via `Note::state_at_audio_time` (déplacements,
//!   suppressions et recolorations postérieures pris en compte), mis en cache tant que
//!   l'instant ne franchit pas l'horodatage d'une op. Plus coûteux : à réserver à l'arrêt sur
//!   image ou aux notes modestes.
//!
//! **Convention d'écriture** (à respecter par `nb-app`) : pendant un enregistrement, un trait
//! est validé avec `Note::set_audio_time(Some(horloge au poser du stylet))` et
//! `audio_duration = levée − pose` (ms). Ainsi `audio_time` = début du tracé, et toucher le
//! trait saute au moment où il a commencé.

use std::collections::HashMap;

use nb_model::entities::{EntityBody, EntityKind};
use nb_model::ids::{CharId, EntityId, OpId, PageId};
use nb_model::note::Note;
use nb_model::path::{PathElement, Segment};
use nb_model::state::NoteState;
use nb_model::text::RichText;
use nb_model::values::Point;

use crate::timeline::Timeline;

/// Durée de mise en évidence de ce qui vient d'être écrit (ms). Provisoire.
pub const RECENT_HIGHLIGHT_MS: i64 = 1500;
/// Opacité de l'encre « future » en mode atténué (écran 26 §4.2 « atténuée »). Provisoire.
pub const FUTURE_OPACITY: f32 = 0.25;

/// Présentation de ce qui n'est pas encore écrit à l'instant courant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ReplayMode {
    /// Contenu futur atténué (comportement de l'app de référence).
    #[default]
    Dim,
    /// Contenu futur masqué (rejeu « l'encre apparaît au rythme de l'audio »).
    Hide,
}

/// Phase d'une entité à un instant donné.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reveal {
    /// Pas encore écrite.
    Future,
    /// En cours de tracé : fraction de la longueur du chemin déjà écrite (0..1).
    Drawing(f32),
    /// Écrite il y a moins de [`RECENT_HIGHLIGHT_MS`] : mise en évidence.
    Recent,
    /// Écrite.
    Past,
}

/// Rendu d'une entité pour le moteur de rendu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityReplayState {
    /// Opacité à appliquer (0 = masquée).
    pub opacity: f32,
    /// Mise en évidence (« l'encre de l'instant »).
    pub highlighted: bool,
    /// Fraction du chemin à dessiner (1 = entier).
    pub reveal: f32,
}

impl EntityReplayState {
    /// Rendu normal (hors relecture).
    pub const NORMAL: EntityReplayState = EntityReplayState { opacity: 1.0, highlighted: false, reveal: 1.0 };

    fn from_reveal(r: Reveal, mode: ReplayMode) -> Self {
        let hidden = if mode == ReplayMode::Dim { FUTURE_OPACITY } else { 0.0 };
        match r {
            Reveal::Future => EntityReplayState { opacity: hidden, highlighted: false, reveal: if mode == ReplayMode::Dim { 1.0 } else { 0.0 } },
            Reveal::Drawing(f) => EntityReplayState { opacity: 1.0, highlighted: true, reveal: f },
            Reveal::Recent => EntityReplayState { opacity: 1.0, highlighted: true, reveal: 1.0 },
            Reveal::Past => EntityReplayState::NORMAL,
        }
    }
}

/// Instant et durée de création d'une entité.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityTiming {
    /// Entité.
    pub id: EntityId,
    /// Page.
    pub page: Option<PageId>,
    /// Type.
    pub kind: EntityKind,
    /// Temps audio de création.
    pub start: i64,
    /// Durée de tracé (ms, 0 = instantané).
    pub duration: i64,
}

impl EntityTiming {
    /// Phase à l'instant `clock`.
    pub fn reveal(&self, clock: i64) -> Reveal {
        if clock < self.start {
            Reveal::Future
        } else if clock < self.start + self.duration {
            Reveal::Drawing(((clock - self.start) as f32 / self.duration as f32).clamp(0.0, 1.0))
        } else if clock < self.start + self.duration + RECENT_HIGHLIGHT_MS {
            Reveal::Recent
        } else {
            Reveal::Past
        }
    }
}

/// Index de relecture d'une note (à reconstruire quand le journal change).
#[derive(Clone, Debug, Default)]
pub struct ReplayIndex {
    op_clock: HashMap<OpId, i64>,
    timings: Vec<EntityTiming>,
    by_id: HashMap<EntityId, usize>,
}

impl ReplayIndex {
    /// Construit l'index depuis l'état et le journal de la note.
    pub fn build(note: &Note) -> Self {
        let op_clock = note.log().iter().map(|op| (op.id, op.audio_clock())).collect();
        Self::from_parts(note.state(), op_clock)
    }

    /// Construit depuis un état et une table « op → temps audio ».
    pub fn from_parts(state: &NoteState, op_clock: HashMap<OpId, i64>) -> Self {
        let mut timings: Vec<EntityTiming> = state
            .live_entities()
            .filter(|e| e.placement.is_some())
            .map(|e| {
                let duration = match &e.body {
                    EntityBody::Ink(ink) => ink.state.audio_duration.value.unwrap_or(0) as i64,
                    _ => 0,
                };
                EntityTiming { id: e.id, page: e.page(), kind: e.body.kind(), start: e.audio_time, duration }
            })
            .collect();
        timings.sort_by_key(|t| (t.start, t.id));
        let by_id = timings.iter().enumerate().map(|(i, t)| (t.id, i)).collect();
        ReplayIndex { op_clock, timings, by_id }
    }

    /// Entités du canevas triées par instant de création.
    pub fn timings(&self) -> &[EntityTiming] {
        &self.timings
    }

    /// Calendrier d'une entité.
    pub fn timing(&self, id: EntityId) -> Option<&EntityTiming> {
        self.by_id.get(&id).map(|&i| &self.timings[i])
    }

    /// Temps audio d'une op.
    pub fn op_clock(&self, op: OpId) -> Option<i64> {
        self.op_clock.get(&op).copied()
    }

    /// Entités dont la phase peut changer entre `a` et `b` (tuiles à redessiner).
    pub fn changed_between(&self, a: i64, b: i64) -> Vec<EntityId> {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        self.timings
            .iter()
            .filter(|t| {
                let end = t.start + t.duration + RECENT_HIGHLIGHT_MS;
                // Une borne de phase (début, fin du tracé, fin de mise en évidence) dans ]lo, hi],
                // ou un tracé en cours (révélation continue).
                let crosses = |x: i64| x > lo && x <= hi;
                crosses(t.start) || crosses(t.start + t.duration) || crosses(end) || (t.duration > 0 && lo < t.start + t.duration && hi >= t.start)
            })
            .map(|t| t.id)
            .collect()
    }

    /// Entités visibles (créées) à l'instant `clock` sur une page.
    pub fn visible_on_page(&self, page: PageId, clock: i64) -> Vec<EntityId> {
        self.timings.iter().filter(|t| t.page == Some(page) && t.start <= clock).map(|t| t.id).collect()
    }

    /// Caractère écrit à l'instant `clock` ?
    pub fn char_visible(&self, c: CharId, clock: i64) -> bool {
        self.op_clock(c.op).is_none_or(|t| t <= clock)
    }

    /// Masque des caractères visibles d'un champ (aligné sur les caractères vivants).
    pub fn char_mask(&self, text: &RichText, clock: i64) -> Vec<bool> {
        text.chars.iter().map(|(id, _)| self.char_visible(id, clock)).collect()
    }
}

/// Image de relecture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReplayFrame {
    /// Instant de l'horloge audio (`None` : la position n'est dans aucun enregistrement).
    pub clock: Option<i64>,
    /// Entités dont le rendu a changé depuis l'image précédente.
    pub changed: Vec<EntityId>,
    /// Traits en cours de tracé et fraction révélée.
    pub drawing: Vec<(EntityId, f32)>,
}

/// Contrôleur de relecture : position de lecture → rendu par entité.
#[derive(Clone, Debug, Default)]
pub struct ReplayController {
    index: ReplayIndex,
    timeline: Timeline,
    mode: ReplayMode,
    clock: Option<i64>,
    active: bool,
}

impl ReplayController {
    /// Nouveau contrôleur.
    pub fn new(index: ReplayIndex, timeline: Timeline) -> Self {
        ReplayController { index, timeline, mode: ReplayMode::Dim, clock: None, active: false }
    }

    /// Depuis une note.
    pub fn from_note(note: &Note) -> Self {
        Self::new(ReplayIndex::build(note), Timeline::from_state(note.state()))
    }

    /// Remplace l'index et la frise (après une modification de la note).
    pub fn rebuild(&mut self, note: &Note) {
        self.index = ReplayIndex::build(note);
        self.timeline = Timeline::from_state(note.state());
    }

    /// Mode d'affichage du futur.
    pub fn set_mode(&mut self, mode: ReplayMode) {
        self.mode = mode;
    }

    /// Frise.
    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    /// Index.
    pub fn index(&self) -> &ReplayIndex {
        &self.index
    }

    /// Instant courant de l'horloge audio.
    pub fn clock(&self) -> Option<i64> {
        self.clock
    }

    /// Relecture active (lecture ou pause en cours).
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Fin de relecture : tout redevient normal.
    pub fn stop(&mut self) -> Vec<EntityId> {
        self.active = false;
        self.clock = None;
        self.index.timings.iter().map(|t| t.id).collect()
    }

    /// Met à jour pour la position de lecture `t_ms` (à appeler à chaque image, avec la position
    /// interpolée du lecteur pour une révélation fluide).
    pub fn update(&mut self, t_ms: u64) -> ReplayFrame {
        let new = self.timeline.clock_at(t_ms);
        let changed = match (self.clock, new, self.active) {
            (Some(a), Some(b), true) => self.index.changed_between(a, b),
            _ => self.index.timings.iter().map(|t| t.id).collect(),
        };
        self.active = true;
        self.clock = new;
        let drawing = match new {
            Some(c) => self
                .index
                .timings
                .iter()
                .filter_map(|t| match t.reveal(c) {
                    Reveal::Drawing(f) => Some((t.id, f)),
                    _ => None,
                })
                .collect(),
            None => Vec::new(),
        };
        ReplayFrame { clock: new, changed, drawing }
    }

    /// Rendu d'une entité à l'instant courant.
    pub fn entity_state(&self, id: EntityId) -> EntityReplayState {
        match (self.active, self.clock, self.index.timing(id)) {
            (true, Some(c), Some(t)) => EntityReplayState::from_reveal(t.reveal(c), self.mode),
            _ => EntityReplayState::NORMAL,
        }
    }

    /// Toucher une entité (outil Main) : temps de lecture où elle a été créée.
    pub fn seek_time_for_entity(&self, id: EntityId) -> Option<u64> {
        self.timeline.seek_time_for_clock(self.index.timing(id)?.start)
    }

    /// Toucher un caractère : temps de lecture où il a été tapé.
    pub fn seek_time_for_char(&self, c: CharId) -> Option<u64> {
        self.timeline.seek_time_for_clock(self.index.op_clock(c.op)?)
    }
}

/// État exact à l'instant audio, mis en cache par intervalle entre deux ops.
#[derive(Debug, Default)]
pub struct ExactReplay {
    times: Vec<i64>,
    cached: Option<(usize, NoteState)>,
}

impl ExactReplay {
    /// Prépare pour une note (à refaire quand le journal change).
    pub fn new(note: &Note) -> Self {
        let mut times: Vec<i64> = note.log().iter().map(|op| op.audio_clock()).collect();
        times.sort_unstable();
        times.dedup();
        ExactReplay { times, cached: None }
    }

    /// État de la note à `clock`. Recalculé seulement si une op a été franchie.
    pub fn state_at(&mut self, note: &Note, clock: i64) -> Option<&NoteState> {
        let k = self.times.partition_point(|&t| t <= clock);
        if self.cached.as_ref().is_none_or(|(i, _)| *i != k) {
            let s = note.state_at_audio_time(clock).ok()?;
            self.cached = Some((k, s));
        }
        self.cached.as_ref().map(|(_, s)| s)
    }

    /// Nombre de recalculs évitables : instants distincts.
    pub fn distinct_times(&self) -> usize {
        self.times.len()
    }
}

fn lerp(a: Point, b: Point, t: f32) -> Point {
    Point { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t }
}

fn dist(a: Point, b: Point) -> f32 {
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
}

fn eval(seg: &Segment, from: Point, t: f32) -> Point {
    match *seg {
        Segment::MoveTo(p) => p,
        Segment::LineTo(p) => lerp(from, p, t),
        Segment::QuadTo(c, p) => lerp(lerp(from, c, t), lerp(c, p, t), t),
        Segment::CubicTo(c1, c2, p) => {
            let (a, b, c) = (lerp(from, c1, t), lerp(c1, c2, t), lerp(c2, p, t));
            lerp(lerp(a, b, t), lerp(b, c, t), t)
        }
    }
}

/// Longueur approchée d'un élément (16 cordes pour les courbes).
fn seg_len(seg: &Segment, from: Point) -> f32 {
    match seg {
        Segment::MoveTo(_) => 0.0,
        Segment::LineTo(p) => dist(from, *p),
        _ => {
            let mut l = 0.0;
            let mut prev = from;
            for i in 1..=16 {
                let q = eval(seg, from, i as f32 / 16.0);
                l += dist(prev, q);
                prev = q;
            }
            l
        }
    }
}

/// Premier morceau `[0, t]` d'un élément (de Casteljau).
fn split_seg(seg: &Segment, from: Point, t: f32) -> Segment {
    match *seg {
        Segment::MoveTo(p) => Segment::MoveTo(p),
        Segment::LineTo(p) => Segment::LineTo(lerp(from, p, t)),
        Segment::QuadTo(c, p) => {
            let c1 = lerp(from, c, t);
            let end = lerp(c1, lerp(c, p, t), t);
            Segment::QuadTo(c1, end)
        }
        Segment::CubicTo(c1, c2, p) => {
            let (a, b, c) = (lerp(from, c1, t), lerp(c1, c2, t), lerp(c2, p, t));
            let (ab, bc) = (lerp(a, b, t), lerp(b, c, t));
            Segment::CubicTo(a, ab, lerp(ab, bc, t))
        }
    }
}

/// Début d'un chemin couvrant `fraction` (0..1) de sa longueur : révélation progressive d'un
/// trait. Les attributs (largeur, force) de l'élément coupé sont conservés.
pub fn partial_path(elements: &[PathElement], fraction: f32) -> Vec<PathElement> {
    if fraction >= 1.0 {
        return elements.to_vec();
    }
    if fraction <= 0.0 || elements.is_empty() {
        return Vec::new();
    }
    let mut lens = Vec::with_capacity(elements.len());
    let mut cur = Point::default();
    for e in elements {
        lens.push(seg_len(&e.segment, cur));
        cur = e.segment.end();
    }
    let total: f32 = lens.iter().sum();
    if total <= 0.0 {
        // Point (trait de longueur nulle) : visible dès le début.
        return elements.to_vec();
    }
    let target = total * fraction;
    let mut acc = 0.0;
    let mut out = Vec::new();
    let mut cur = Point::default();
    for (e, &l) in elements.iter().zip(&lens) {
        if acc + l <= target || l == 0.0 {
            out.push(*e);
            acc += l;
            cur = e.segment.end();
            continue;
        }
        let t = ((target - acc) / l).clamp(0.0, 1.0);
        if t > 0.0 {
            out.push(PathElement { segment: split_seg(&e.segment, cur, t), attrs: e.attrs });
        }
        break;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    #[test]
    fn partial_line_path() {
        let els = vec![
            PathElement { segment: Segment::MoveTo(p(0.0, 0.0)), attrs: None },
            PathElement { segment: Segment::LineTo(p(10.0, 0.0)), attrs: None },
            PathElement { segment: Segment::LineTo(p(10.0, 10.0)), attrs: None },
        ];
        let half = partial_path(&els, 0.5);
        assert_eq!(half.len(), 2);
        assert_eq!(half[1].segment.end(), p(10.0, 0.0));
        let q = partial_path(&els, 0.75);
        assert_eq!(q.len(), 3);
        assert!((q[2].segment.end().y - 5.0).abs() < 1e-4);
        assert!(partial_path(&els, 0.0).is_empty());
        assert_eq!(partial_path(&els, 1.0), els);
    }

    #[test]
    fn partial_curve_is_on_curve() {
        let els = vec![
            PathElement { segment: Segment::MoveTo(p(0.0, 0.0)), attrs: None },
            PathElement { segment: Segment::CubicTo(p(0.0, 10.0), p(10.0, 10.0), p(10.0, 0.0)), attrs: None },
        ];
        let half = partial_path(&els, 0.5);
        // Courbe symétrique : la moitié de la longueur est au sommet (x = 5).
        let end = half[1].segment.end();
        assert!((end.x - 5.0).abs() < 0.2 && (end.y - 7.5).abs() < 0.2, "{end:?}");
    }

    #[test]
    fn reveal_phases() {
        let t = EntityTiming { id: OpId::ZERO, page: None, kind: EntityKind::Ink, start: 1000, duration: 400 };
        assert_eq!(t.reveal(999), Reveal::Future);
        assert_eq!(t.reveal(1200), Reveal::Drawing(0.5));
        assert_eq!(t.reveal(1400), Reveal::Recent);
        assert_eq!(t.reveal(1400 + RECENT_HIGHLIGHT_MS), Reveal::Past);
        let hidden = EntityReplayState::from_reveal(Reveal::Future, ReplayMode::Hide);
        assert_eq!(hidden.opacity, 0.0);
    }
}
