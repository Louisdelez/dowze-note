//! Extensions Dowze Note sans équivalent `.ntb` conservées dans l'archive.
//!
//! Le format `.ntb` (`docs/specs/format-ntb.md`) n'a pas d'objet « graphe de fonctions » : les
//! ops `CreateGraph` / `ModifyGraphs`, ainsi que les ops génériques qui visent un graphe
//! (`SetDeleted`, `ModifyPlacements`), sont écrites **en entier** dans l'entrée ZIP
//! `dowze-note/ext-ops` (§1.1 : les entrées inconnues sont conservées par les lecteurs). Le bundle
//! ne garde que la partie exprimable de ces ops génériques (cibles hors graphes). À la
//! lecture, Dowze Note réinjecte les ops d'extension (une op d'extension remplace l'op du bundle de
//! même identifiant) : l'aller-retour Dowze Note → `.ntb` → Dowze Note est exact ; un autre lecteur voit
//! la note sans ses graphes.
//!
//! Contenu de l'entrée : `b"ENX1"` puis `Vec<Op>` en postcard (format gelé de `nb-model`).

use std::collections::BTreeMap;

use nb_model::entities::EntityBody;
use nb_model::ids::OpId;
use nb_model::op::{DeleteTarget, Op, Payload};
use nb_model::state::NoteState;

/// Nom de l'entrée ZIP.
pub const ENTRY: &str = "dowze-note/ext-ops";
const MAGIC: &[u8; 4] = b"ENX1";

/// Vrai si `id` est un graphe dans `st`.
pub fn is_graph(st: &NoteState, id: OpId) -> bool {
    st.entity(id).is_some_and(|e| matches!(e.body, EntityBody::Graph(_)))
}

/// Ops à conserver dans l'extension (ordre du journal).
pub fn extension_ops(ops: &[Op]) -> Vec<Op> {
    let mut st = NoteState::new();
    let mut out = Vec::new();
    for op in ops {
        let ext = match &op.payload {
            Payload::CreateGraph { .. } | Payload::ModifyGraphs { .. } => true,
            Payload::SetDeleted { delete, revive } => delete.iter().chain(revive).any(|t| matches!(t, DeleteTarget::Entity(e) if is_graph(&st, *e))),
            Payload::ModifyPlacements(changes) => changes.iter().any(|c| is_graph(&st, c.target)),
            _ => false,
        };
        st.apply(op);
        if ext && !op.is_transient() {
            out.push(op.clone());
        }
    }
    out
}

/// Encode l'entrée.
pub fn encode(ops: &[Op]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend(postcard::to_allocvec(ops).unwrap_or_default());
    out
}

/// Décode l'entrée (`None` : version inconnue ou contenu illisible).
pub fn decode(bytes: &[u8]) -> Option<Vec<Op>> {
    let body = bytes.strip_prefix(MAGIC.as_slice())?;
    postcard::from_bytes(body).ok()
}

/// Réinjecte les ops d'extension dans les ops lues du bundle (même identifiant : l'extension
/// l'emporte), ordre des identifiants de Lamport (compatible avec la causalité).
pub fn merge(bundle: Vec<Op>, ext: Vec<Op>) -> Vec<Op> {
    let mut by_id: BTreeMap<OpId, Op> = bundle.into_iter().map(|o| (o.id, o)).collect();
    for o in ext {
        by_id.insert(o.id, o);
    }
    // Rangs denses par site recalculés sur l'ensemble.
    nb_model::log::normalize_foreign_ops(by_id.into_values().collect())
}
