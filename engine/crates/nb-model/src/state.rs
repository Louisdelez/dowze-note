//! État matérialisé d'une note et application des ops.
//!
//! [`NoteState::apply`] est une fonction de transition **totale** : une référence vers un objet
//! absent ou d'un autre type est ignorée (de façon déterministe, puisque l'existence et le type
//! d'un objet ne dépendent que de son op de création). L'ordre causal est assuré en amont par
//! [`Engine`](crate::engine::Engine) ; l'historique et la relecture audio réutilisent
//! directement `apply` sur des sous-ensembles du journal.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::entities::*;
use crate::ids::{AssetHash, EntityId, OpId, PageId};
use crate::lww::Reg;
use crate::op::{DeleteTarget, MoveTarget, Op, Payload};
use crate::rga::Rga;
use crate::text::{Boundary, Mark, MarkKind, ParagraphStylePatch, RichText};
use crate::ids::AxisId;
use crate::values::{Axis, PdfFieldValue};

/// Clé de stockage d'un champ de texte.
///
/// Les cellules de tableau sont rangées par coordonnées : si deux sites créent la même cellule
/// en même temps, les ops de texte adressées à l'une ou l'autre entité (l'« alias ») alimentent
/// le même texte, quel que soit l'ordre d'arrivée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TextKey {
    /// Corps de la note ([`BODY_TEXT`](crate::op::BODY_TEXT)).
    Body,
    /// Champ porté par une entité (bloc texte, légende d'image, étiquette de connecteur…).
    Entity(EntityId),
    /// Cellule de tableau.
    Cell {
        /// Bloc tableau.
        table: EntityId,
        /// Ligne.
        row: AxisId,
        /// Colonne.
        column: AxisId,
    },
}

/// État matérialisé d'une note.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "NoteStateRepr")]
pub struct NoteState {
    /// Métadonnées.
    pub metadata: MetadataState,
    /// Ordre des pages.
    pub pages: Rga<()>,
    /// Propriétés des pages (y compris supprimées).
    pub page_props: BTreeMap<PageId, PageState>,
    /// Rang de chaque page parmi les pages visées par l'op qui a posé son fond (page PDF
    /// affichée = `page_offset` + rang), écrit avec le même stamp que le fond.
    pub page_pdf_rank: BTreeMap<PageId, Reg<u32>>,
    /// Entités (y compris supprimées).
    pub entities: BTreeMap<EntityId, Entity>,
    /// Champs de texte riche (corps de la note, blocs, cellules, étiquettes).
    pub texts: BTreeMap<TextKey, RichText>,
    /// Champs de formulaire PDF.
    pub pdf_fields: BTreeMap<(AssetHash, String), Reg<Option<PdfFieldValue>>>,
    /// Assets confirmés par le serveur.
    pub persisted_assets: BTreeSet<AssetHash>,
    /// Index dérivé : entités placées par page.
    #[serde(skip)]
    by_page: BTreeMap<PageId, BTreeSet<EntityId>>,
}

#[derive(Deserialize)]
struct NoteStateRepr {
    metadata: MetadataState,
    pages: Rga<()>,
    page_props: BTreeMap<PageId, PageState>,
    page_pdf_rank: BTreeMap<PageId, Reg<u32>>,
    entities: BTreeMap<EntityId, Entity>,
    texts: BTreeMap<TextKey, RichText>,
    pdf_fields: BTreeMap<(AssetHash, String), Reg<Option<PdfFieldValue>>>,
    persisted_assets: BTreeSet<AssetHash>,
}

impl From<NoteStateRepr> for NoteState {
    fn from(r: NoteStateRepr) -> Self {
        let mut s = NoteState {
            metadata: r.metadata,
            pages: r.pages,
            page_props: r.page_props,
            page_pdf_rank: r.page_pdf_rank,
            entities: r.entities,
            texts: r.texts,
            pdf_fields: r.pdf_fields,
            persisted_assets: r.persisted_assets,
            by_page: BTreeMap::new(),
        };
        s.rebuild_indexes();
        s
    }
}

impl PartialEq for NoteState {
    /// Égalité du contenu persistant (les index dérivés sont ignorés).
    fn eq(&self, o: &Self) -> bool {
        self.metadata == o.metadata
            && self.pages == o.pages
            && self.page_props == o.page_props
            && self.page_pdf_rank == o.page_pdf_rank
            && self.entities == o.entities
            && self.texts == o.texts
            && self.pdf_fields == o.pdf_fields
            && self.persisted_assets == o.persisted_assets
    }
}

impl Default for NoteState {
    fn default() -> Self {
        NoteState {
            metadata: MetadataState::new(OpId::ZERO, MetadataProps::default()),
            pages: Rga::new(),
            page_props: BTreeMap::new(),
            page_pdf_rank: BTreeMap::new(),
            entities: BTreeMap::new(),
            texts: BTreeMap::new(),
            pdf_fields: BTreeMap::new(),
            persisted_assets: BTreeSet::new(),
            by_page: BTreeMap::new(),
        }
    }
}

/// Page visible, dans l'ordre.
#[derive(Clone, Copy, Debug)]
pub struct PageView<'a> {
    /// Identifiant.
    pub id: PageId,
    /// Rang (0-based).
    pub index: usize,
    /// Propriétés.
    pub props: &'a PageState,
}

/// Compteurs de l'état (diagnostic, tests d'échelle).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateStats {
    /// Pages visibles.
    pub pages: usize,
    /// Entités vivantes.
    pub live_entities: usize,
    /// Entités au total (pierres tombales comprises).
    pub entities: usize,
    /// Champs de texte.
    pub text_fields: usize,
    /// Caractères visibles.
    pub chars: usize,
}

impl NoteState {
    /// État vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reconstruit les index dérivés (après désérialisation).
    pub fn rebuild_indexes(&mut self) {
        self.by_page.clear();
        for (id, e) in &self.entities {
            if let Some(p) = e.page() {
                self.by_page.entry(p).or_default().insert(*id);
            }
        }
    }

    // ------------------------------------------------------------------ requêtes

    /// Pages visibles dans l'ordre.
    pub fn pages(&self) -> impl Iterator<Item = PageView<'_>> + '_ {
        self.pages.ids().enumerate().filter_map(move |(index, id)| {
            self.page_props.get(&id).map(|props| PageView { id, index, props })
        })
    }

    /// Nombre de pages visibles.
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Page PDF (base 0) affichée par une page adossée à un PDF : `page_offset` + rang de la
    /// page parmi celles visées par l'op qui a posé le fond.
    pub fn pdf_page_index(&self, page: PageId) -> Option<u32> {
        let bg = &self.page_props.get(&page)?.background.value;
        let pdf = bg.pdf.as_ref()?;
        let rank = self.page_pdf_rank.get(&page).map_or(0, |r| r.value);
        Some(pdf.page_offset + rank)
    }

    /// Page visible au rang `index`.
    pub fn page_at(&self, index: usize) -> Option<PageId> {
        self.pages.nth(index)
    }

    /// Entité (même supprimée).
    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    /// Entité vivante.
    pub fn live_entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id).filter(|e| e.is_live())
    }

    /// Trait.
    pub fn ink(&self, id: EntityId) -> Option<&InkEntity> {
        match &self.entities.get(&id)?.body {
            EntityBody::Ink(i) => Some(i),
            _ => None,
        }
    }

    /// Bloc.
    pub fn block(&self, id: EntityId) -> Option<&BlockEntity> {
        match &self.entities.get(&id)?.body {
            EntityBody::Block(b) => Some(b),
            _ => None,
        }
    }

    /// Clé de stockage du champ de texte désigné par `field` (`BODY_TEXT`, entité ou cellule).
    pub fn text_key(&self, field: EntityId) -> Option<TextKey> {
        if field == crate::op::BODY_TEXT {
            return Some(TextKey::Body);
        }
        Some(match &self.entities.get(&field)?.body {
            EntityBody::TableCell(c) => TextKey::Cell { table: c.table, row: c.row, column: c.column },
            _ => TextKey::Entity(field),
        })
    }

    /// Champ de texte (corps de la note avec [`BODY_TEXT`](crate::op::BODY_TEXT)).
    pub fn text(&self, field: EntityId) -> Option<&RichText> {
        self.texts.get(&self.text_key(field)?)
    }

    /// Entités vivantes d'une page, triées par ordre Z puis par identifiant (ordre de dessin).
    pub fn entities_on_page(&self, page: PageId) -> Vec<&Entity> {
        let mut v: Vec<&Entity> = self
            .by_page
            .get(&page)
            .into_iter()
            .flatten()
            .filter_map(|id| self.entities.get(id))
            .filter(|e| e.is_live())
            .collect();
        v.sort_by_key(|e| (e.z(), e.id));
        v
    }

    /// Entités d'une page visibles au temps audio `t` (relecture synchronisée) : celles créées
    /// sans temps audio ou avant `t`.
    pub fn entities_on_page_at_audio_time(&self, page: PageId, t: i64) -> Vec<&Entity> {
        let mut v = self.entities_on_page(page);
        v.retain(|e| e.audio_time <= t);
        v
    }

    /// Ordre Z maximal d'une page (pour « mettre au premier plan »).
    pub fn max_z(&self, page: PageId) -> i64 {
        self.by_page
            .get(&page)
            .into_iter()
            .flatten()
            .filter_map(|id| self.entities.get(id))
            .map(Entity::z)
            .max()
            .unwrap_or(0)
    }

    /// Entités vivantes de tout type.
    pub fn live_entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values().filter(|e| e.is_live())
    }

    /// Valeur d'un champ de formulaire PDF.
    pub fn pdf_field(&self, asset: &AssetHash, key: &str) -> Option<&PdfFieldValue> {
        self.pdf_fields.get(&(*asset, key.to_owned()))?.value.as_ref()
    }

    /// Compteurs.
    pub fn stats(&self) -> StateStats {
        StateStats {
            pages: self.pages.len(),
            live_entities: self.entities.values().filter(|e| e.is_live()).count(),
            entities: self.entities.len(),
            text_fields: self.texts.len(),
            chars: self.texts.values().map(|t| t.len()).sum(),
        }
    }

    // ------------------------------------------------------------------ application

    fn insert_entity(&mut self, op: &Op, placement: Option<PlacementProps>, body: EntityBody) -> bool {
        if self.entities.contains_key(&op.id) {
            return false;
        }
        let placement = placement.map(|p| PlacementState::new(op.id, p));
        if let Some(p) = &placement {
            self.by_page.entry(p.page.value).or_default().insert(op.id);
        }
        self.entities.insert(
            op.id,
            Entity {
                id: op.id,
                deleted: Reg::new(false, op.id),
                placement,
                audio_time: op.audio_clock(),
                created_at: op.client_time,
                body,
            },
        );
        true
    }

    fn apply_placement(&mut self, id: EntityId, stamp: OpId, patch: &PlacementPatch) -> bool {
        if patch.is_empty() {
            return false;
        }
        let Some(p) = self.entities.get_mut(&id).and_then(|e| e.placement.as_mut()) else {
            return false;
        };
        let old = p.page.value;
        let changed = p.apply(stamp, patch);
        let new = p.page.value;
        if old != new {
            if let Some(set) = self.by_page.get_mut(&old) {
                set.remove(&id);
            }
            self.by_page.entry(new).or_default().insert(id);
        }
        changed
    }

    fn modify_each(
        &mut self,
        ids: &[EntityId],
        stamp: OpId,
        placement: &PlacementPatch,
        mut f: impl FnMut(&mut EntityBody) -> Option<bool>,
    ) -> bool {
        let mut changed = false;
        for e in ids {
            let Some(c) = self.body_mut(*e).and_then(&mut f) else { continue };
            changed |= c;
            changed |= self.apply_placement(*e, stamp, placement);
        }
        changed
    }

    fn body_mut(&mut self, id: EntityId) -> Option<&mut EntityBody> {
        self.entities.get_mut(&id).map(|e| &mut e.body)
    }

    fn text_mut(&mut self, field: EntityId) -> Option<&mut RichText> {
        let key = self.text_key(field)?;
        Some(self.texts.entry(key).or_default())
    }

    fn table_mut(&mut self, table: EntityId) -> Option<&mut TableState> {
        match self.body_mut(table)? {
            EntityBody::Block(b) => b.table.as_mut(),
            _ => None,
        }
    }

    fn boundary_ok(text: &RichText, b: &Boundary) -> bool {
        b.char_id().is_none_or(|c| text.chars.contains(c))
    }

    fn add_mark(&mut self, op: OpId, field: EntityId, start: Boundary, end: Boundary, kind: MarkKind) -> bool {
        let Some(text) = self.text_mut(field) else { return false };
        if text.marks.contains_key(&op) || !Self::boundary_ok(text, &start) || !Self::boundary_ok(text, &end) {
            return false;
        }
        text.marks.insert(op, Mark { start, end, kind, deleted: Reg::new(false, op) });
        true
    }

    fn move_in(seq: &mut Rga<impl Clone>, op: OpId, elems: &[crate::ids::ItemId], to: &MoveTarget) -> bool {
        let mut changed = false;
        match to {
            MoveTarget::After(anchor) => {
                let mut prev = *anchor;
                for (i, e) in elems.iter().enumerate() {
                    let slot = op.item(i as u32);
                    match seq.move_elem(*e, prev, slot) {
                        Ok(c) => {
                            changed |= c;
                            prev = Some(slot);
                        }
                        Err(_) => {
                            // Élément absent : le rang reste réservé pour garder des
                            // identifiants d'emplacement déterministes.
                        }
                    }
                }
            }
            MoveTarget::Restore(slots) => {
                for (e, s) in elems.iter().zip(slots) {
                    changed |= seq.restore_slot(*e, *s, op).unwrap_or(false);
                }
            }
        }
        changed
    }

    /// Applique une op (supposée causalement prête). Renvoie `true` si l'état a changé.
    /// Les ops transitoires ne modifient pas l'état persistant.
    pub fn apply(&mut self, op: &Op) -> bool {
        let id = op.id;
        match &op.payload {
            Payload::SetMetadata(p) => self.metadata.apply(id, p),
            Payload::AssetPersisted { hash } => self.persisted_assets.insert(*hash),
            Payload::CreatePages { after, count, props } => {
                if *count == 0 || self.pages.contains(id.item(0)) {
                    return false;
                }
                if self.pages.insert(*after, id.item(0), (0..*count).map(|_| ())).is_err() {
                    return false;
                }
                for i in 0..*count {
                    self.page_props.insert(id.item(i), PageState::new(id, (**props).clone()));
                    self.page_pdf_rank.insert(id.item(i), Reg::new(i, id));
                }
                true
            }
            Payload::ModifyPages { pages, patch, move_to } => {
                let mut changed = false;
                for (k, p) in pages.iter().enumerate() {
                    if let Some(st) = self.page_props.get_mut(p) {
                        changed |= st.apply(id, patch);
                        if patch.background.is_some() {
                            let r = self.page_pdf_rank.entry(*p).or_insert_with(|| Reg::new(0, OpId::ZERO));
                            r.set(k as u32, id);
                        }
                    }
                }
                if let Some(to) = move_to {
                    changed |= Self::move_in(&mut self.pages, id, pages, to);
                }
                changed
            }
            Payload::CreateRecording(props) => {
                self.insert_entity(op, None, EntityBody::Recording(RecordingState::new(id, (**props).clone())))
            }
            Payload::ModifyRecording { recording, patch } => match self.body_mut(*recording) {
                Some(EntityBody::Recording(r)) => r.apply(id, patch),
                _ => false,
            },
            Payload::InsertText { field, after, text } => {
                let Some(t) = self.text_mut(*field) else { return false };
                t.chars.insert(*after, id.item(0), text.chars()).unwrap_or(false)
            }
            Payload::RemoveText { field, chars } | Payload::ReviveText { field, chars } => {
                let deleted = matches!(op.payload, Payload::RemoveText { .. });
                let Some(t) = self.text_mut(*field) else { return false };
                let mut changed = false;
                for c in chars {
                    changed |= t.chars.set_deleted(*c, deleted, id).unwrap_or(false);
                }
                changed
            }
            Payload::MoveText { field, chars, to } => {
                let Some(t) = self.text_mut(*field) else { return false };
                Self::move_in(&mut t.chars, id, chars, to)
            }
            Payload::SetCharStyle { field, start, end, style } => {
                self.add_mark(id, *field, *start, *end, MarkKind::Char((**style).clone()))
            }
            Payload::SetParagraphStyle { field, start, end, style } => {
                let (s, e) = RichText::paragraph_boundaries(*start, *end);
                self.add_mark(id, *field, s, e, MarkKind::Paragraph((**style).clone()))
            }
            Payload::ClearStyle { field, start, end, paragraph } => {
                let kind = if *paragraph { MarkKind::ClearParagraph } else { MarkKind::ClearChar };
                self.add_mark(id, *field, *start, *end, kind)
            }
            Payload::SetCheckbox { field, paragraph, checked } => {
                let style = ParagraphStylePatch { checked: Some(*checked), ..Default::default() };
                let (s, e) = RichText::single_paragraph_boundaries(*paragraph);
                self.add_mark(id, *field, s, e, MarkKind::Paragraph(style))
            }
            Payload::CreateInk { placement, props } => {
                let ink = InkEntity { state: InkState::new(id, (**props).clone()), appended: Vec::new(), estimated: None };
                self.insert_entity(op, Some(placement.clone()), EntityBody::Ink(ink))
            }
            Payload::AppendInkPath { ink, elements, estimated } => match self.body_mut(*ink) {
                Some(EntityBody::Ink(i)) => i.append(id, elements, estimated),
                _ => false,
            },
            Payload::ModifyInks { inks, placement, patch } => {
                self.modify_each(inks, id, placement, |b| match b {
                    EntityBody::Ink(i) => Some(i.state.apply(id, patch)),
                    _ => None,
                })
            }
            Payload::CreateShape { placement, props } => {
                self.insert_entity(op, Some(placement.clone()), EntityBody::Shape(ShapeState::new(id, (**props).clone())))
            }
            Payload::ModifyShapes { shapes, placement, patch } => {
                self.modify_each(shapes, id, placement, |b| match b {
                    EntityBody::Shape(i) => Some(i.apply(id, patch)),
                    _ => None,
                })
            }
            Payload::CreateGroup(props) => {
                self.insert_entity(op, None, EntityBody::Group(GroupState::new(id, props.clone())))
            }
            Payload::ModifyGroup { group, patch } => match self.body_mut(*group) {
                Some(EntityBody::Group(g)) => g.apply(id, patch),
                _ => false,
            },
            Payload::CreateBlock { placement, props, table } => {
                let table = match (props.kind, table) {
                    (crate::values::BlockKind::Table, Some(init)) => Some(TableState::new(id, init.as_ref())),
                    (crate::values::BlockKind::Table, None) => Some(TableState::new(id, &Default::default())),
                    _ => None,
                };
                let is_text = props.kind == crate::values::BlockKind::Text;
                let block = BlockEntity { state: BlockState::new(id, (**props).clone()), table };
                let created = self.insert_entity(op, Some(placement.clone()), EntityBody::Block(Box::new(block)));
                if created && is_text {
                    self.texts.entry(TextKey::Entity(id)).or_default();
                }
                created
            }
            Payload::ModifyBlocks { blocks, placement, patch } => {
                self.modify_each(blocks, id, placement, |b| match b {
                    EntityBody::Block(i) => Some(i.state.apply(id, patch)),
                    _ => None,
                })
            }
            Payload::ModifyPlacements(changes) => {
                let mut changed = false;
                for c in changes {
                    changed |= self.apply_placement(c.target, id, &c.patch);
                }
                changed
            }
            Payload::SetDeleted { delete, revive } => {
                let mut changed = false;
                for t in delete {
                    changed |= self.set_deleted(*t, true, id);
                }
                for t in revive {
                    changed |= self.set_deleted(*t, false, id);
                }
                changed
            }
            Payload::EndTransient { .. } | Payload::Presence(_) | Payload::Neutralized => false,
            Payload::SetPdfField(f) => {
                match self.pdf_fields.get_mut(&(f.asset, f.key.clone())) {
                    Some(r) => r.set(f.value.clone(), id),
                    None => {
                        self.pdf_fields.insert((f.asset, f.key.clone()), Reg::new(f.value.clone(), id));
                        true
                    }
                }
            }
            Payload::Study(s) => {
                use crate::study::{CardState, DeckState, StudyOp};
                match &**s {
                    StudyOp::CreateDeck(p) => self.insert_entity(op, None, EntityBody::Deck(DeckState::new(id, p.clone()))),
                    StudyOp::CreateCard(p) => {
                        self.insert_entity(op, None, EntityBody::Card(Box::new(CardState::new(id, p.clone()))))
                    }
                    StudyOp::ModifyDeck { deck, patch } => match self.body_mut(*deck) {
                        Some(EntityBody::Deck(d)) => d.apply(id, patch),
                        _ => false,
                    },
                    StudyOp::ModifyCard { card, patch } => match self.body_mut(*card) {
                        Some(EntityBody::Card(c)) => c.apply(id, patch),
                        _ => false,
                    },
                }
            }
            Payload::CreateComment(props) => {
                self.insert_entity(op, None, EntityBody::Comment(CommentState::new(id, (**props).clone())))
            }
            Payload::ModifyComment { comment, patch } => match self.body_mut(*comment) {
                Some(EntityBody::Comment(c)) => c.apply(id, patch),
                _ => false,
            },
            Payload::CreateGraph { placement, props } => {
                self.insert_entity(op, Some(placement.clone()), EntityBody::Graph(Box::new(GraphState::new(id, (**props).clone()))))
            }
            Payload::ModifyGraphs { graphs, placement, patch } => self.modify_each(graphs, id, placement, |b| match b {
                EntityBody::Graph(g) => Some(g.apply(id, patch)),
                _ => None,
            }),
            Payload::CreateConnector { placement, props } => {
                self.insert_entity(op, Some(placement.clone()), EntityBody::Connector(ConnectorState::new(id, (**props).clone())))
            }
            Payload::ModifyConnectors { connectors, placement, patch } => {
                self.modify_each(connectors, id, placement, |b| match b {
                    EntityBody::Connector(i) => Some(i.apply(id, patch)),
                    _ => None,
                })
            }
            Payload::ModifyTable { table, column_widths, row_heights, header_row } => {
                let Some(t) = self.table_mut(*table) else { return false };
                let mut changed = false;
                for (axis, list) in [(Axis::Columns, column_widths), (Axis::Rows, row_heights)] {
                    for (a, size) in list {
                        if !t.axis(axis).contains(*a) {
                            continue;
                        }
                        match t.sizes.get_mut(&(axis, *a)) {
                            Some(r) => changed |= r.set(*size, id),
                            None => {
                                t.sizes.insert((axis, *a), Reg::new(*size, id));
                                changed = true;
                            }
                        }
                    }
                }
                if let Some(h) = header_row {
                    changed |= t.header_row.set(*h, id);
                }
                changed
            }
            Payload::CreateTableCell(cell) => {
                let ok = match self.entities.get(&cell.table).map(|e| &e.body) {
                    Some(EntityBody::Block(b)) => b
                        .table
                        .as_ref()
                        .is_some_and(|t| t.rows.contains(cell.row) && t.columns.contains(cell.column)),
                    _ => false,
                };
                if !ok || !self.insert_entity(op, None, EntityBody::TableCell(*cell)) {
                    return false;
                }
                self.texts.entry(TextKey::Cell { table: cell.table, row: cell.row, column: cell.column }).or_default();
                if let Some(t) = self.table_mut(cell.table) {
                    let v = t.cells.entry((cell.row, cell.column)).or_default();
                    if let Err(i) = v.binary_search(&id) {
                        v.insert(i, id);
                    }
                }
                true
            }
            Payload::InsertTableAxis { table, axis, after, count, sizes } => {
                let Some(t) = self.table_mut(*table) else { return false };
                if *count == 0 || t.axis(*axis).contains(id.item(0)) {
                    return false;
                }
                if t.axis_mut(*axis).insert(*after, id.item(0), (0..*count).map(|_| ())).is_err() {
                    return false;
                }
                for (i, s) in sizes.iter().take(*count as usize).enumerate() {
                    t.sizes.insert((*axis, id.item(i as u32)), Reg::new(*s, id));
                }
                true
            }
        }
    }

    fn set_deleted(&mut self, target: DeleteTarget, deleted: bool, stamp: OpId) -> bool {
        match target {
            DeleteTarget::Entity(e) => self.entities.get_mut(&e).is_some_and(|e| e.deleted.set(deleted, stamp)),
            DeleteTarget::Page(p) => self.pages.set_deleted(p, deleted, stamp).unwrap_or(false),
            DeleteTarget::TableAxis { table, axis, id } => self
                .table_mut(table)
                .is_some_and(|t| t.axis_mut(axis).set_deleted(id, deleted, stamp).unwrap_or(false)),
            DeleteTarget::Mark { field, mark } => match self.text_key(field) {
                Some(key) => self
                    .texts
                    .get_mut(&key)
                    .and_then(|t| t.marks.get_mut(&mark))
                    .is_some_and(|m| m.deleted.set(deleted, stamp)),
                None => false,
            },
        }
    }

    /// Registre de suppression d'une cible (pour l'annulation).
    pub fn deleted_reg(&self, target: DeleteTarget) -> Option<Reg<bool>> {
        match target {
            DeleteTarget::Entity(e) => self.entities.get(&e).map(|e| e.deleted.clone()),
            DeleteTarget::Page(p) => self.pages.deleted(p).cloned(),
            DeleteTarget::TableAxis { table, axis, id } => match &self.entities.get(&table)?.body {
                EntityBody::Block(b) => b.table.as_ref()?.axis(axis).deleted(id).cloned(),
                _ => None,
            },
            DeleteTarget::Mark { field, mark } => self.text(field)?.marks.get(&mark).map(|m| m.deleted.clone()),
        }
    }
}
