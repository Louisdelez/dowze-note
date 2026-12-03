//! Passage entre le journal Dowze Note et le journal `.ntb`.
//!
//! * [`to_ntb_ops`] rend un journal Dowze Note exprimable en `.ntb` :
//!   - ancres de pages (emplacements de séquence) → identifiants de pages ;
//!   - déplacement de pages par restauration (annulation) → `MoveTo` après la page qui précède ;
//!   - `MoveText` (extension) → `InsertString` à la destination (mêmes identifiants que nos
//!     emplacements de déplacement) + `RemoveChars` des anciens caractères, avec renvoi des
//!     références ultérieures ;
//!   - marques de style supprimées à la fin du journal (annulation d'un style) → omises, ainsi que
//!     les suppressions / résurrections de marques ;
//!   - `Page` / `Origin` complétés l'un par l'autre dans les ops de placement (`.ntb` les exige
//!     ensemble) ;
//!   - ops neutralisées et transitoires → omises, ainsi que les ops d'étude (paquets, cartes :
//!     sans équivalent `.ntb`) et les suppressions qui ne visent qu'elles.
//! * [`from_ntb_ops`] fait l'inverse : tri, déduplication, rangs (`normalize_foreign_ops`), puis
//!   résolution des fonds de page absents (fond par défaut de la note), des ancres de pages
//!   (page → emplacement courant) et de la page des connecteurs (absente en `.ntb`).

use std::collections::{BTreeMap, BTreeSet};

use nb_model::entities::{EntityBody, PlacementPatch};
use nb_model::ids::{CharId, ItemId, OpId, PageId, SiteId};
use nb_model::log::normalize_foreign_ops;
use nb_model::op::{DeleteTarget, MoveTarget, Op, Payload};
use nb_model::state::NoteState;
use nb_model::text::Boundary;
use nb_model::values::{CommentAnchor, Endpoint};

/// Site réservé aux ops ajoutées par la conversion (réécriture de `MoveText`).
pub const CONVERTER_SITE: SiteId = SiteId(65534);

struct Ids(BTreeSet<OpId>);

impl Ids {
    fn fresh(&mut self, counter: u32) -> OpId {
        let mut c = counter;
        loop {
            let id = OpId::new(CONVERTER_SITE, c);
            if self.0.insert(id) {
                return id;
            }
            c += 1;
        }
    }
}

fn remap_char(map: &BTreeMap<CharId, CharId>, c: CharId) -> CharId {
    map.get(&c).copied().unwrap_or(c)
}

fn remap_boundary(map: &BTreeMap<CharId, CharId>, b: Boundary) -> Boundary {
    match b {
        Boundary::Before(c) => Boundary::Before(remap_char(map, c)),
        Boundary::After(c) => Boundary::After(remap_char(map, c)),
        other => other,
    }
}

/// Renvoie les références à des caractères déplacés vers leurs identifiants `.ntb` courants.
fn remap_payload(map: &BTreeMap<CharId, CharId>, p: &mut Payload) {
    if map.is_empty() {
        return;
    }
    match p {
        Payload::RemoveText { chars, .. } | Payload::ReviveText { chars, .. } => {
            for c in chars.iter_mut() {
                *c = remap_char(map, *c);
            }
        }
        Payload::SetCharStyle { start, end, .. } | Payload::ClearStyle { start, end, .. } => {
            *start = remap_boundary(map, *start);
            *end = remap_boundary(map, *end);
        }
        Payload::SetParagraphStyle { start, end, .. } => {
            *start = start.map(|c| remap_char(map, c));
            *end = end.map(|c| remap_char(map, c));
        }
        Payload::SetCheckbox { paragraph, .. } => *paragraph = paragraph.map(|c| remap_char(map, c)),
        Payload::CreateComment(c) => {
            if let CommentAnchor::Text { anchor, focus, .. } = &mut c.anchor {
                *anchor = remap_char(map, *anchor);
                *focus = remap_char(map, *focus);
            }
        }
        _ => {}
    }
}

fn is_mark_op(p: &Payload) -> Option<OpId> {
    match p {
        Payload::SetCharStyle { field, .. }
        | Payload::SetParagraphStyle { field, .. }
        | Payload::ClearStyle { field, .. }
        | Payload::SetCheckbox { field, .. } => Some(*field),
        _ => None,
    }
}

/// Complète `page` / `origin` d'un patch de placement à partir de l'état courant de `target`,
/// et remplace un retour à l'ordre Z implicite (`Some(None)`, inexprimable) par sa valeur
/// effective (`client_time` de la création).
fn complete_placement(st: &NoteState, target: OpId, p: &mut PlacementPatch) {
    if p.z == Some(None) {
        if let Some(e) = st.entity(target) {
            p.z = Some(Some(e.created_at));
        }
    }
    if p.page.is_some() == p.origin.is_some() {
        return;
    }
    let Some(cur) = st.entity(target).and_then(|e| e.placement.as_ref()) else { return };
    p.page.get_or_insert(cur.page.value);
    p.origin.get_or_insert(cur.origin.value);
}

fn complete_multi(st: &NoteState, targets: &[OpId], p: &mut PlacementPatch) {
    // Une seule valeur pour toutes les cibles : on ne complète que si elles partagent la page /
    // l'origine manquante.
    if targets.len() == 1 {
        return complete_placement(st, targets[0], p);
    }
    if p.page.is_some() == p.origin.is_some() || targets.is_empty() {
        return;
    }
    let mut probe = p.clone();
    complete_placement(st, targets[0], &mut probe);
    let same = targets.iter().all(|t| {
        let mut q = p.clone();
        complete_placement(st, *t, &mut q);
        q == probe
    });
    if same {
        *p = probe;
    }
}

fn page_anchor(st: &NoteState, slot: Option<ItemId>) -> Option<PageId> {
    slot.map(|s| st.pages.elem_of_slot(s).unwrap_or(s))
}

/// Rend un journal Dowze Note (ordre causal, par exemple `Note::log()`) exprimable en `.ntb`.
pub fn to_ntb_ops(ops: &[Op]) -> Vec<Op> {
    // Passe 1 : état final, pour savoir quelles marques sont supprimées à la fin.
    let mut fin = NoteState::new();
    for op in ops {
        fin.apply(op);
    }
    let mark_deleted = |field: OpId, mark: OpId| -> bool {
        fin.text(field).and_then(|t| t.marks.get(&mark)).is_some_and(|m| m.deleted.value)
    };

    let mut used = Ids(ops.iter().map(|o| o.id).collect());
    let mut st = NoteState::new();
    let mut remap: BTreeMap<CharId, CharId> = BTreeMap::new();
    let mut out = Vec::with_capacity(ops.len());

    for op in ops {
        if op.is_transient() || matches!(op.payload, Payload::Neutralized | Payload::Study(_) | Payload::CreateGraph { .. } | Payload::ModifyGraphs { .. }) {
            st.apply(op);
            continue;
        }
        let mut o = op.clone();
        let mut extra: Vec<Op> = Vec::new();
        let mut keep = true;
        if let Some(field) = is_mark_op(&o.payload) {
            keep = !mark_deleted(field, o.id);
        }
        match &mut o.payload {
            Payload::CreatePages { after, .. } => *after = page_anchor(&st, *after),
            Payload::ModifyPages { pages, move_to, .. } => match move_to {
                Some(MoveTarget::After(a)) => *a = page_anchor(&st, *a),
                Some(MoveTarget::Restore(_)) => {
                    // Position atteinte après restauration : juste après la page visible qui
                    // précède la première page restaurée.
                    let mut after = st.clone();
                    after.apply(op);
                    let pred = pages.first().and_then(|p| after.pages.visible_predecessor(*p));
                    *move_to = Some(MoveTarget::After(page_anchor(&after, pred)));
                }
                None => {}
            },
            Payload::ModifyInks { inks: t, placement, .. }
            | Payload::ModifyShapes { shapes: t, placement, .. }
            | Payload::ModifyBlocks { blocks: t, placement, .. } => complete_multi(&st, t, placement),
            Payload::ModifyPlacements(changes) => {
                // Graphes (extension, voir `crate::ext`) : placements écrits dans l'entrée
                // d'extension, pas dans le bundle.
                changes.retain(|c| !crate::ext::is_graph(&st, c.target));
                keep = !changes.is_empty();
                for c in changes.iter_mut() {
                    complete_placement(&st, c.target, &mut c.patch);
                }
            }
            Payload::SetDeleted { delete, revive } => {
                let study = |e: &OpId| {
                    st.entity(*e).is_some_and(|x| matches!(x.body, EntityBody::Deck(_) | EntityBody::Card(_) | EntityBody::Graph(_)))
                };
                let drop = |t: &DeleteTarget| match t {
                    DeleteTarget::Mark { .. } => true,
                    DeleteTarget::Entity(e) => study(e),
                    _ => false,
                };
                delete.retain(|t| !drop(t));
                revive.retain(|t| !drop(t));
                keep = !(delete.is_empty() && revive.is_empty());
            }
            Payload::MoveText { field, chars, to } => {
                keep = false;
                let field = *field;
                let current: Vec<CharId> = chars.iter().map(|c| remap_char(&remap, *c)).collect();
                match to {
                    MoveTarget::After(anchor) => {
                        let text: String = st
                            .text(field)
                            .map(|t| chars.iter().filter_map(|c| t.chars.get(*c)).collect())
                            .unwrap_or_default();
                        extra.push(Op { payload: Payload::InsertText { field, after: *anchor, text }, ..op.clone() });
                        for (i, c) in chars.iter().enumerate() {
                            remap.insert(*c, op.id.item(i as u32));
                        }
                    }
                    MoveTarget::Restore(slots) => {
                        extra.push(Op { payload: Payload::ReviveText { field, chars: slots.clone() }, ..op.clone() });
                        for (c, s) in chars.iter().zip(slots.iter()) {
                            remap.insert(*c, *s);
                        }
                    }
                }
                let rm_id = used.fresh(op.id.counter);
                extra.push(Op { id: rm_id, payload: Payload::RemoveText { field, chars: current }, ..op.clone() });
            }
            _ => {}
        }
        remap_payload(&remap, &mut o.payload);
        st.apply(op);
        if keep {
            out.push(o);
        }
        out.extend(extra);
    }
    out
}

/// Prépare des ops lues dans un `.ntb` pour Dowze Note : tri par `Id`, dédoublonnage, rangs, puis
/// résolution des valeurs que `.ntb` laisse implicites.
pub fn from_ntb_ops(ops: Vec<Op>) -> Vec<Op> {
    let ops = normalize_foreign_ops(ops);
    let missing = crate::codec::missing_background();
    let mut st = NoteState::new();
    let mut out = Vec::with_capacity(ops.len());
    for mut op in ops {
        match &mut op.payload {
            Payload::CreatePages { after, props, .. } => {
                if props.background == missing {
                    props.background = st.metadata.page_background.value.clone();
                }
                *after = after.map(|p| st.pages.slot_of(p));
            }
            Payload::ModifyPages { move_to: Some(MoveTarget::After(a)), .. } => {
                *a = a.map(|p| st.pages.slot_of(p));
            }
            Payload::CreateConnector { placement, props } => {
                let page_of = |e: &Endpoint| match e {
                    Endpoint::Free { page, .. } => Some(*page),
                    Endpoint::Attached { entity, .. } | Endpoint::Fractional { entity, .. } => {
                        st.entity(*entity).and_then(|x| x.page())
                    }
                };
                if let Some(p) = page_of(&props.start).or_else(|| page_of(&props.end)).or_else(|| st.page_at(0)) {
                    placement.page = p;
                }
            }
            _ => {}
        }
        st.apply(&op);
        out.push(op);
    }
    out
}

/// Vrai si l'entité est un connecteur (utilitaire de tests).
pub fn is_connector(st: &NoteState, id: OpId) -> bool {
    matches!(st.entity(id).map(|e| &e.body), Some(EntityBody::Connector(_)))
}
