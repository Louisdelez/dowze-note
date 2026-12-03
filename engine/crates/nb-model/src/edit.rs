//! Aides d'édition : construisent les charges utiles à partir de positions visibles (rangs de
//! page, rangs de caractère) puis les émettent avec [`Note::commit`].
//!
//! Elles encodent les conventions de `format-ntb.md` §6.5 : marques de caractère extensibles à
//! droite (bornes `Before`), sauf les liens (`Before` … `After`) ; styles de paragraphe et cases
//! adressés par le saut de ligne qui précède le paragraphe ; ordre Z implicite (`client_time`).

use core::ops::Range;

use crate::entities::*;
use crate::ids::{EntityId, OpId, PageId};
use crate::note::Note;
use crate::op::{DeleteTarget, MoveTarget, Payload, PlacementChange};
use crate::text::{Boundary, CharStylePatch, ParagraphStylePatch};
use crate::values::{BlockKind, Point, TableInit};

impl Note {
    /// Ajoute `count` pages après la page de rang `after` (`None` = au début) ; renvoie la
    /// première.
    pub fn add_pages(&mut self, after: Option<usize>, count: u32, props: PageProps) -> PageId {
        let anchor = after.and_then(|i| self.state().pages.nth_slot(i));
        self.commit(Payload::CreatePages { after: anchor, count, props: props.into() }).item(0)
    }

    /// Ajoute une page à la fin avec le fond par défaut de la note.
    pub fn append_page(&mut self) -> PageId {
        let props = PageProps { background: self.state().metadata.page_background.value.clone(), bookmarked: false };
        let after = self.state().page_count().checked_sub(1);
        self.add_pages(after, 1, props)
    }

    /// Déplace la page de rang `from` pour qu'elle occupe le rang `to`.
    pub fn move_page(&mut self, from: usize, to: usize) -> Option<OpId> {
        let pages = &self.state().pages;
        let page = pages.nth(from)?;
        if from == to {
            return None;
        }
        // Ancre : l'élément qui précédera la page une fois déplacée.
        let anchor = if to == 0 {
            None
        } else if to > from {
            Some(pages.nth_slot(to)?)
        } else {
            Some(pages.nth_slot(to - 1)?)
        };
        Some(self.commit(Payload::ModifyPages {
            pages: vec![page],
            patch: Default::default(),
            move_to: Some(MoveTarget::After(anchor)),
        }))
    }

    /// Supprime (ou ressuscite) des cibles.
    pub fn set_deleted(&mut self, targets: Vec<DeleteTarget>, deleted: bool) -> OpId {
        let (delete, revive) = if deleted { (targets, Vec::new()) } else { (Vec::new(), targets) };
        self.commit(Payload::SetDeleted { delete, revive })
    }

    /// Crée un trait sur `page` à `origin`.
    pub fn create_ink(&mut self, page: PageId, origin: Point, props: InkProps) -> EntityId {
        // Ordre Z implicite : le `client_time` de la création (une entité récente passe devant).
        let placement = PlacementProps { page, origin, ..Default::default() };
        self.commit(Payload::CreateInk { placement, props: props.into() })
    }

    /// Ajoute des éléments de chemin à un trait en cours.
    pub fn append_ink_path(&mut self, ink: EntityId, elements: Vec<u8>, estimated: Vec<u8>) -> OpId {
        self.commit(Payload::AppendInkPath { ink, elements, estimated })
    }

    /// Crée un bloc (texte, image, maths, tableau).
    pub fn create_block(&mut self, page: PageId, origin: Point, props: BlockProps, table: Option<TableInit>) -> EntityId {
        // Ordre Z implicite : le `client_time` de la création (une entité récente passe devant).
        let placement = PlacementProps { page, origin, ..Default::default() };
        self.commit(Payload::CreateBlock { placement, props: props.into(), table: table.map(Box::new) })
    }

    /// Crée un graphe de fonctions (extension Dowze Note) sur `page` à `origin`.
    pub fn create_graph(&mut self, page: PageId, origin: Point, props: GraphProps) -> EntityId {
        let placement = PlacementProps { page, origin, ..Default::default() };
        self.commit(Payload::CreateGraph { placement, props: props.into() })
    }

    /// Modifie les paramètres d'un graphe.
    pub fn modify_graph(&mut self, graph: EntityId, patch: GraphPatch) -> OpId {
        self.commit(Payload::ModifyGraphs { graphs: vec![graph], placement: Box::default(), patch: patch.into() })
    }

    /// Crée un bloc de texte vide.
    pub fn create_text_block(&mut self, page: PageId, origin: Point) -> EntityId {
        self.create_block(page, origin, BlockProps { kind: BlockKind::Text, ..Default::default() }, None)
    }

    /// Déplace des entités de `(dx, dy)`. Page et origine sont écrites ensemble, comme l'exige
    /// `ModifyPositions` en `.ntb`.
    pub fn translate(&mut self, ids: &[EntityId], dx: f32, dy: f32) -> OpId {
        let changes = ids
            .iter()
            .filter_map(|id| {
                let p = self.state().entity(*id)?.placement.as_ref()?;
                let o = p.origin.value;
                Some(PlacementChange {
                    target: *id,
                    patch: PlacementPatch {
                        page: Some(p.page.value),
                        origin: Some(Point::new(o.x + dx, o.y + dy)),
                        ..Default::default()
                    },
                })
            })
            .collect();
        self.commit(Payload::ModifyPlacements(changes))
    }

    /// Met des entités au premier plan de leur page.
    pub fn bring_to_front(&mut self, ids: &[EntityId]) -> OpId {
        let mut next: std::collections::BTreeMap<PageId, i64> = Default::default();
        let mut changes = Vec::new();
        for id in ids {
            let Some(page) = self.state().entity(*id).and_then(|e| e.page()) else { continue };
            let z = next.entry(page).or_insert_with(|| self.state().max_z(page));
            *z += 1;
            changes.push(PlacementChange { target: *id, patch: PlacementPatch { z: Some(Some(*z)), ..Default::default() } });
        }
        self.commit(Payload::ModifyPlacements(changes))
    }

    /// Insère `text` au rang visible `index` du champ (borné à la fin du texte ; le champ du
    /// corps de la note est [`BODY_TEXT`](crate::op::BODY_TEXT)).
    pub fn insert_text(&mut self, field: EntityId, index: usize, text: &str) -> Option<OpId> {
        if text.is_empty() {
            return None;
        }
        let index = index.min(self.state().text(field).map_or(0, |t| t.len()));
        let after = if index == 0 { None } else { self.state().text(field)?.chars.nth_slot(index - 1) };
        Some(self.commit(Payload::InsertText { field, after, text: text.to_owned() }))
    }

    /// Supprime les caractères visibles `range`.
    pub fn delete_text(&mut self, field: EntityId, range: Range<usize>) -> Option<OpId> {
        let chars = self.state().text(field)?.char_range(range.start, range.end);
        if chars.is_empty() {
            return None;
        }
        Some(self.commit(Payload::RemoveText { field, chars }))
    }

    /// Applique des attributs de caractère sur `range`. Les marques sont extensibles à droite
    /// (le texte tapé à la fin hérite du style), sauf pour les liens ; une même op ne mélange
    /// donc pas un lien et d'autres attributs.
    pub fn set_char_style(&mut self, field: EntityId, range: Range<usize>, style: CharStylePatch) -> Option<OpId> {
        let t = self.state().text(field)?;
        if range.is_empty() {
            return None;
        }
        let first = t.chars.nth(range.start)?;
        let last = t.chars.nth(range.end - 1)?;
        let expand = style.link.is_none();
        let end = match (expand, t.chars.nth(range.end)) {
            (true, Some(next)) => Boundary::Before(next),
            (true, None) => Boundary::End,
            (false, _) => Boundary::After(last),
        };
        Some(self.commit(Payload::SetCharStyle { field, start: Boundary::Before(first), end, style: style.into() }))
    }

    /// Applique des attributs de paragraphe aux paragraphes qui intersectent `range`.
    pub fn set_paragraph_style(&mut self, field: EntityId, range: Range<usize>, style: ParagraphStylePatch) -> Option<OpId> {
        let (start, end) = self.state().text(field)?.paragraph_range(range.start, range.end);
        Some(self.commit(Payload::SetParagraphStyle { field, start, end, style: style.into() }))
    }

    /// Efface les styles de caractère sur `range`.
    pub fn clear_char_style(&mut self, field: EntityId, range: Range<usize>) -> Option<OpId> {
        let t = self.state().text(field)?;
        let first = t.chars.nth(range.start)?;
        let last = t.chars.nth(range.end.checked_sub(1)?)?;
        Some(self.commit(Payload::ClearStyle { field, start: Boundary::Before(first), end: Boundary::After(last), paragraph: false }))
    }

    /// Coche ou décoche la case du paragraphe contenant le caractère de rang `index`.
    pub fn set_checkbox(&mut self, field: EntityId, index: usize, checked: bool) -> Option<OpId> {
        let paragraph = self.state().text(field)?.paragraph_key_at(index);
        Some(self.commit(Payload::SetCheckbox { field, paragraph, checked }))
    }
}
