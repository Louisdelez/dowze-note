//! Annulation / rétablissement par site, sous forme d'ops inverses.
//!
//! Avant d'appliquer une op locale, on calcule son **inverse** à partir de l'état courant :
//! anciennes valeurs des champs LWW touchés, suppression de ce qui a été créé, résurrection de
//! ce qui a été supprimé, retour aux emplacements d'origine pour un déplacement…
//!
//! Chaque inverse est **gardé** par l'identifiant de l'op d'origine : au moment d'annuler, un
//! champ n'est restauré que si sa valeur courante est encore celle écrite par cette op. Si un
//! autre utilisateur l'a modifié entre-temps, sa modification est conservée (annulation sûre en
//! collaboration : on n'annule que ses propres effets encore visibles). L'annulation émet de
//! nouvelles ops ordinaires, synchronisées comme les autres.

use crate::entities::{EntityBody, PlacementPatch};
use crate::ids::OpId;
use crate::op::{DeleteTarget, MoveTarget, Op, Payload, PlacementChange};
use crate::state::NoteState;

/// Étape d'annulation : charge utile à émettre, gardée par l'op d'origine.
#[derive(Clone, Debug, PartialEq)]
pub struct InverseStep {
    /// Charge utile inverse (valeurs capturées avant l'op d'origine).
    pub payload: Payload,
    /// Op d'origine ; seuls les champs encore écrits par elle sont restaurés.
    pub owner: OpId,
}

fn step(payload: Payload, owner: OpId) -> InverseStep {
    InverseStep { payload, owner }
}

/// Calcule les étapes inverses de `op` à partir de l'état **avant** son application.
pub fn inverse_of(state: &NoteState, op: &Op) -> Vec<InverseStep> {
    let id = op.id;
    let del = |delete: Vec<DeleteTarget>| vec![step(Payload::SetDeleted { delete, revive: Vec::new() }, id)];
    match &op.payload {
        Payload::SetMetadata(p) => vec![step(Payload::SetMetadata(state.metadata.capture(p).into()), id)],
        Payload::AssetPersisted { .. }
        | Payload::AppendInkPath { .. }
        | Payload::EndTransient { .. }
        | Payload::Neutralized
        | Payload::Presence(_) => Vec::new(),
        Payload::CreatePages { count, .. } => del((0..*count).map(|i| DeleteTarget::Page(id.item(i))).collect()),
        Payload::ModifyPages { pages, patch, move_to } => {
            let mut out: Vec<InverseStep> = pages
                .iter()
                .filter_map(|p| state.page_props.get(p).map(|st| (p, st)))
                .filter(|_| !patch.is_empty())
                .map(|(p, st)| {
                    step(Payload::ModifyPages { pages: vec![*p], patch: st.capture(patch).into(), move_to: None }, id)
                })
                .collect();
            if move_to.is_some() {
                let slots = pages.iter().map(|p| state.pages.slot_of(*p)).collect();
                out.push(step(
                    Payload::ModifyPages {
                        pages: pages.clone(),
                        patch: Default::default(),
                        move_to: Some(MoveTarget::Restore(slots)),
                    },
                    id,
                ));
            }
            out
        }
        Payload::CreateRecording(_)
        | Payload::CreateInk { .. }
        | Payload::CreateShape { .. }
        | Payload::CreateGroup(_)
        | Payload::CreateBlock { .. }
        | Payload::CreateComment(_)
        | Payload::CreateConnector { .. }
        | Payload::CreateGraph { .. }
        | Payload::CreateTableCell(_) => del(vec![DeleteTarget::Entity(id)]),
        Payload::ModifyRecording { recording, patch } => match state.entity(*recording).map(|e| &e.body) {
            Some(EntityBody::Recording(r)) => {
                vec![step(Payload::ModifyRecording { recording: *recording, patch: r.capture(patch).into() }, id)]
            }
            _ => Vec::new(),
        },
        Payload::InsertText { field, text, .. } => {
            let n = text.chars().count() as u32;
            vec![step(Payload::RemoveText { field: *field, chars: (0..n).map(|i| id.item(i)).collect() }, id)]
        }
        Payload::RemoveText { field, chars } => {
            let Some(t) = state.text(*field) else { return Vec::new() };
            let chars: Vec<_> = chars.iter().copied().filter(|c| t.chars.is_live(*c)).collect();
            vec![step(Payload::ReviveText { field: *field, chars }, id)]
        }
        Payload::ReviveText { field, chars } => {
            let Some(t) = state.text(*field) else { return Vec::new() };
            let chars: Vec<_> =
                chars.iter().copied().filter(|c| t.chars.deleted(*c).is_some_and(|d| d.value)).collect();
            vec![step(Payload::RemoveText { field: *field, chars }, id)]
        }
        Payload::MoveText { field, chars, .. } => {
            let Some(t) = state.text(*field) else { return Vec::new() };
            let slots = chars.iter().map(|c| t.chars.slot_of(*c)).collect();
            vec![step(Payload::MoveText { field: *field, chars: chars.clone(), to: MoveTarget::Restore(slots) }, id)]
        }
        Payload::SetCharStyle { field, .. }
        | Payload::SetParagraphStyle { field, .. }
        | Payload::ClearStyle { field, .. }
        | Payload::SetCheckbox { field, .. } => del(vec![DeleteTarget::Mark { field: *field, mark: id }]),
        Payload::ModifyInks { inks: ids, placement, .. }
        | Payload::ModifyShapes { shapes: ids, placement, .. }
        | Payload::ModifyBlocks { blocks: ids, placement, .. }
        | Payload::ModifyConnectors { connectors: ids, placement, .. }
        | Payload::ModifyGraphs { graphs: ids, placement, .. } => {
            let mut out = Vec::new();
            for e in ids {
                let Some(ent) = state.entity(*e) else { continue };
                let place: PlacementPatch = ent.placement.as_ref().map(|p| p.capture(placement)).unwrap_or_default();
                let payload = match (&op.payload, &ent.body) {
                    (Payload::ModifyInks { patch, .. }, EntityBody::Ink(i)) => {
                        Payload::ModifyInks { inks: vec![*e], placement: place.into(), patch: i.state.capture(patch).into() }
                    }
                    (Payload::ModifyShapes { patch, .. }, EntityBody::Shape(s)) => {
                        Payload::ModifyShapes { shapes: vec![*e], placement: place.into(), patch: s.capture(patch).into() }
                    }
                    (Payload::ModifyBlocks { patch, .. }, EntityBody::Block(b)) => {
                        Payload::ModifyBlocks { blocks: vec![*e], placement: place.into(), patch: b.state.capture(patch).into() }
                    }
                    (Payload::ModifyConnectors { patch, .. }, EntityBody::Connector(c)) => {
                        Payload::ModifyConnectors { connectors: vec![*e], placement: place.into(), patch: c.capture(patch).into() }
                    }
                    (Payload::ModifyGraphs { patch, .. }, EntityBody::Graph(g)) => {
                        Payload::ModifyGraphs { graphs: vec![*e], placement: place.into(), patch: g.capture(patch).into() }
                    }
                    _ => continue,
                };
                out.push(step(payload, id));
            }
            out
        }
        Payload::ModifyGroup { group, patch } => match state.entity(*group).map(|e| &e.body) {
            Some(EntityBody::Group(g)) => vec![step(Payload::ModifyGroup { group: *group, patch: g.capture(patch) }, id)],
            _ => Vec::new(),
        },
        Payload::Study(s) => {
            use crate::study::StudyOp;
            let modify = |p: StudyOp| vec![step(Payload::Study(Box::new(p)), id)];
            match &**s {
                StudyOp::CreateDeck(_) | StudyOp::CreateCard(_) => del(vec![DeleteTarget::Entity(id)]),
                StudyOp::ModifyDeck { deck, patch } => match state.entity(*deck).map(|e| &e.body) {
                    Some(EntityBody::Deck(d)) => modify(StudyOp::ModifyDeck { deck: *deck, patch: d.capture(patch) }),
                    _ => Vec::new(),
                },
                StudyOp::ModifyCard { card, patch } => match state.entity(*card).map(|e| &e.body) {
                    Some(EntityBody::Card(c)) => modify(StudyOp::ModifyCard { card: *card, patch: c.capture(patch) }),
                    _ => Vec::new(),
                },
            }
        }
        Payload::ModifyComment { comment, patch } => match state.entity(*comment).map(|e| &e.body) {
            Some(EntityBody::Comment(c)) => {
                vec![step(Payload::ModifyComment { comment: *comment, patch: c.capture(patch).into() }, id)]
            }
            _ => Vec::new(),
        },
        Payload::ModifyPlacements(changes) => {
            let inv: Vec<PlacementChange> = changes
                .iter()
                .filter_map(|c| {
                    let p = state.entity(c.target)?.placement.as_ref()?;
                    Some(PlacementChange { target: c.target, patch: p.capture(&c.patch) })
                })
                .collect();
            vec![step(Payload::ModifyPlacements(inv), id)]
        }
        Payload::SetDeleted { delete, revive } => {
            let flip = |list: &Vec<DeleteTarget>, to: bool| -> Vec<DeleteTarget> {
                list.iter().copied().filter(|t| state.deleted_reg(*t).is_some_and(|r| r.value != to)).collect()
            };
            // Ce qui a été supprimé est ressuscité, et inversement.
            vec![step(Payload::SetDeleted { delete: flip(revive, false), revive: flip(delete, true) }, id)]
        }
        Payload::SetPdfField(f) => {
            let old = state.pdf_fields.get(&(f.asset, f.key.clone())).and_then(|r| r.value.clone());
            let change = crate::op::PdfFieldChange { asset: f.asset, key: f.key.clone(), value: old };
            vec![step(Payload::SetPdfField(Box::new(change)), id)]
        }
        Payload::ModifyTable { table, column_widths, row_heights, header_row } => {
            let Some(EntityBody::Block(b)) = state.entity(*table).map(|e| &e.body) else { return Vec::new() };
            let Some(t) = &b.table else { return Vec::new() };
            let cap = |axis, list: &Vec<(crate::ids::AxisId, f32)>| -> Vec<(crate::ids::AxisId, f32)> {
                list.iter().filter_map(|(a, _)| t.size_of(axis, *a).map(|s| (*a, s))).collect()
            };
            vec![step(
                Payload::ModifyTable {
                    table: *table,
                    column_widths: cap(crate::values::Axis::Columns, column_widths),
                    row_heights: cap(crate::values::Axis::Rows, row_heights),
                    header_row: header_row.map(|_| t.header_row.value),
                },
                id,
            )]
        }
        Payload::InsertTableAxis { table, axis, count, .. } => del(
            (0..*count)
                .map(|i| DeleteTarget::TableAxis { table: *table, axis: *axis, id: id.item(i) })
                .collect(),
        ),
    }
}

/// Restreint une charge inverse aux effets encore « possédés » par `owner` dans l'état courant.
/// Renvoie `None` si plus rien n'est à restaurer.
pub fn retain_owned(state: &NoteState, payload: Payload, owner: OpId) -> Option<Payload> {
    retain_owned_by(state, payload, owner, &|_| false)
}

/// Comme [`retain_owned`], mais un caractère dont la pierre tombale a été écrite par une op
/// pour laquelle `restored_locally` est vrai (op émise par l'annulation / le rétablissement de
/// ce site) compte aussi comme possédé. Sans cela, « taper a, l'effacer, annuler, annuler »
/// laisserait le « a » : la résurrection par l'annulation change le tampon du caractère et
/// l'inverse de l'insertion n'en serait plus propriétaire.
pub fn retain_owned_by(
    state: &NoteState,
    payload: Payload,
    owner: OpId,
    restored_locally: &dyn Fn(OpId) -> bool,
) -> Option<Payload> {
    fn some_if<T>(keep: bool, v: T) -> Option<T> {
        keep.then_some(v)
    }
    // Possédé : écrit par l'op d'origine, ou par une annulation / un rétablissement de ce site
    // (qui a remis l'effet de cette op en place). Une écriture d'un autre site n'est jamais
    // possédée : la garde collaborative est conservée.
    let owns = |s: OpId| s == owner || restored_locally(s);
    match payload {
        Payload::SetMetadata(mut p) => {
            state.metadata.retain_owned_if(&mut p, &owns);
            some_if(!p.is_empty(), Payload::SetMetadata(p))
        }
        Payload::ModifyPages { pages, mut patch, move_to } => match move_to {
            Some(MoveTarget::Restore(slots)) => {
                let (pages, slots): (Vec<_>, Vec<_>) =
                    pages.into_iter().zip(slots).filter(|(p, _)| owns(state.pages.position(*p).stamp)).unzip();
                some_if(
                    !pages.is_empty(),
                    Payload::ModifyPages { pages, patch, move_to: Some(MoveTarget::Restore(slots)) },
                )
            }
            _ => {
                let st = state.page_props.get(pages.first()?)?;
                st.retain_owned_if(&mut patch, &owns);
                some_if(!patch.is_empty(), Payload::ModifyPages { pages, patch, move_to: None })
            }
        },
        Payload::MoveText { field, chars, to: MoveTarget::Restore(slots) } => {
            let t = state.text(field)?;
            let (chars, slots): (Vec<_>, Vec<_>) =
                chars.into_iter().zip(slots).filter(|(c, _)| owns(t.chars.position(*c).stamp)).unzip();
            some_if(!chars.is_empty(), Payload::MoveText { field, chars, to: MoveTarget::Restore(slots) })
        }
        Payload::ModifyRecording { recording, mut patch } => match &state.entity(recording)?.body {
            EntityBody::Recording(r) => {
                r.retain_owned_if(&mut patch, &owns);
                some_if(!patch.is_empty(), Payload::ModifyRecording { recording, patch })
            }
            _ => None,
        },
        Payload::RemoveText { field, mut chars } => {
            let t = state.text(field)?;
            chars.retain(|c| t.chars.deleted(*c).is_some_and(|d| owns(d.stamp)));
            some_if(!chars.is_empty(), Payload::RemoveText { field, chars })
        }
        Payload::ReviveText { field, mut chars } => {
            let t = state.text(field)?;
            chars.retain(|c| t.chars.deleted(*c).is_some_and(|d| owns(d.stamp)));
            some_if(!chars.is_empty(), Payload::ReviveText { field, chars })
        }
        Payload::SetDeleted { mut delete, mut revive } => {
            let owned = |t: &DeleteTarget| state.deleted_reg(*t).is_some_and(|r| owns(r.stamp));
            delete.retain(owned);
            revive.retain(owned);
            some_if(!delete.is_empty() || !revive.is_empty(), Payload::SetDeleted { delete, revive })
        }
        Payload::ModifyInks { inks, mut placement, mut patch } => {
            let e = state.entity(*inks.first()?)?;
            let EntityBody::Ink(i) = &e.body else { return None };
            i.state.retain_owned_if(&mut patch, &owns);
            e.placement.as_ref()?.retain_owned_if(&mut placement, &owns);
            some_if(!patch.is_empty() || !placement.is_empty(), Payload::ModifyInks { inks, placement, patch })
        }
        Payload::ModifyShapes { shapes, mut placement, mut patch } => {
            let e = state.entity(*shapes.first()?)?;
            let EntityBody::Shape(s) = &e.body else { return None };
            s.retain_owned_if(&mut patch, &owns);
            e.placement.as_ref()?.retain_owned_if(&mut placement, &owns);
            some_if(!patch.is_empty() || !placement.is_empty(), Payload::ModifyShapes { shapes, placement, patch })
        }
        Payload::ModifyBlocks { blocks, mut placement, mut patch } => {
            let e = state.entity(*blocks.first()?)?;
            let EntityBody::Block(b) = &e.body else { return None };
            b.state.retain_owned_if(&mut patch, &owns);
            e.placement.as_ref()?.retain_owned_if(&mut placement, &owns);
            some_if(!patch.is_empty() || !placement.is_empty(), Payload::ModifyBlocks { blocks, placement, patch })
        }
        Payload::ModifyGraphs { graphs, mut placement, mut patch } => {
            let e = state.entity(*graphs.first()?)?;
            let EntityBody::Graph(g) = &e.body else { return None };
            g.retain_owned_if(&mut patch, &owns);
            e.placement.as_ref()?.retain_owned_if(&mut placement, &owns);
            some_if(!patch.is_empty() || !placement.is_empty(), Payload::ModifyGraphs { graphs, placement, patch })
        }
        Payload::ModifyConnectors { connectors, mut placement, mut patch } => {
            let e = state.entity(*connectors.first()?)?;
            let EntityBody::Connector(c) = &e.body else { return None };
            c.retain_owned_if(&mut patch, &owns);
            e.placement.as_ref()?.retain_owned_if(&mut placement, &owns);
            some_if(
                !patch.is_empty() || !placement.is_empty(),
                Payload::ModifyConnectors { connectors, placement, patch },
            )
        }
        Payload::ModifyGroup { group, mut patch } => match &state.entity(group)?.body {
            EntityBody::Group(g) => {
                g.retain_owned_if(&mut patch, &owns);
                some_if(!patch.is_empty(), Payload::ModifyGroup { group, patch })
            }
            _ => None,
        },
        Payload::Study(s) => {
            use crate::study::StudyOp;
            match *s {
                StudyOp::ModifyDeck { deck, mut patch } => match &state.entity(deck)?.body {
                    EntityBody::Deck(d) => {
                        d.retain_owned_if(&mut patch, &owns);
                        some_if(!patch.is_empty(), Payload::Study(Box::new(StudyOp::ModifyDeck { deck, patch })))
                    }
                    _ => None,
                },
                StudyOp::ModifyCard { card, mut patch } => match &state.entity(card)?.body {
                    EntityBody::Card(c) => {
                        c.retain_owned_if(&mut patch, &owns);
                        some_if(!patch.is_empty(), Payload::Study(Box::new(StudyOp::ModifyCard { card, patch })))
                    }
                    _ => None,
                },
                other => Some(Payload::Study(Box::new(other))),
            }
        }
        Payload::ModifyComment { comment, mut patch } => match &state.entity(comment)?.body {
            EntityBody::Comment(c) => {
                c.retain_owned_if(&mut patch, &owns);
                some_if(!patch.is_empty(), Payload::ModifyComment { comment, patch })
            }
            _ => None,
        },
        Payload::ModifyPlacements(mut changes) => {
            for c in &mut changes {
                match state.entity(c.target).and_then(|e| e.placement.as_ref()) {
                    Some(p) => p.retain_owned_if(&mut c.patch, &owns),
                    None => c.patch = Default::default(),
                }
            }
            changes.retain(|c| !c.patch.is_empty());
            some_if(!changes.is_empty(), Payload::ModifyPlacements(changes))
        }
        Payload::SetPdfField(f) => {
            let owned = state.pdf_fields.get(&(f.asset, f.key.clone())).is_some_and(|r| owns(r.stamp));
            some_if(owned, Payload::SetPdfField(f))
        }
        Payload::ModifyTable { table, mut column_widths, mut row_heights, mut header_row } => {
            let EntityBody::Block(b) = &state.entity(table)?.body else { return None };
            let t = b.table.as_ref()?;
            let owned = |axis, a: &crate::ids::AxisId| t.sizes.get(&(axis, *a)).is_some_and(|r| owns(r.stamp));
            column_widths.retain(|(a, _)| owned(crate::values::Axis::Columns, a));
            row_heights.retain(|(a, _)| owned(crate::values::Axis::Rows, a));
            if !owns(t.header_row.stamp) {
                header_row = None;
            }
            some_if(
                !column_widths.is_empty() || !row_heights.is_empty() || header_row.is_some(),
                Payload::ModifyTable { table, column_widths, row_heights, header_row },
            )
        }
        other => Some(other),
    }
}

/// Pile d'annulation d'un site.
#[derive(Clone, Debug, Default)]
pub struct UndoManager {
    undo: Vec<Vec<InverseStep>>,
    redo: Vec<Vec<InverseStep>>,
    open: Option<Vec<InverseStep>>,
    /// Profondeur maximale conservée (0 = illimitée).
    pub limit: usize,
}

/// Pile visée par un enregistrement d'inverses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stack {
    Undo,
    Redo,
}

impl UndoManager {
    /// Pile vide (100 niveaux).
    pub fn new() -> Self {
        UndoManager { limit: 100, ..Default::default() }
    }

    /// Ouvre un groupe : les ops jusqu'à [`UndoManager::end_group`] s'annulent ensemble.
    pub fn begin_group(&mut self) {
        if self.open.is_none() {
            self.open = Some(Vec::new());
        }
    }

    /// Ferme le groupe ouvert.
    pub fn end_group(&mut self) {
        if let Some(g) = self.open.take() {
            if !g.is_empty() {
                self.push_undo(g);
            }
        }
    }

    fn push_undo(&mut self, g: Vec<InverseStep>) {
        self.undo.push(g);
        if self.limit > 0 && self.undo.len() > self.limit {
            self.undo.remove(0);
        }
    }

    /// Enregistre les inverses d'une op locale ordinaire (efface la pile de rétablissement).
    pub(crate) fn record(&mut self, steps: Vec<InverseStep>) {
        self.redo.clear();
        if steps.is_empty() {
            return;
        }
        match &mut self.open {
            Some(g) => g.extend(steps),
            None => self.push_undo(steps),
        }
    }

    pub(crate) fn push(&mut self, stack: Stack, g: Vec<InverseStep>) {
        if g.is_empty() {
            return;
        }
        match stack {
            Stack::Undo => self.push_undo(g),
            Stack::Redo => self.redo.push(g),
        }
    }

    pub(crate) fn pop(&mut self, stack: Stack) -> Option<Vec<InverseStep>> {
        self.end_group();
        match stack {
            Stack::Undo => self.undo.pop(),
            Stack::Redo => self.redo.pop(),
        }
    }

    /// Vrai si une annulation est possible.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.open.as_ref().is_some_and(|g| !g.is_empty())
    }

    /// Vrai si un rétablissement est possible.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Vide les deux piles.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.open = None;
    }
}
