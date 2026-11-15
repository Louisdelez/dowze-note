//! Synchronisation de la bibliothèque (`api-serveur.md` §4) vers `nb-store` : application des
//! deltas (`library.delta`) et de l'état complet (`GET /v1/library`, après `library.resync`),
//! correspondance des espaces, dossiers et notes, et production des mutations locales.
//!
//! * L'espace privé local (créé avant toute connexion) prend l'identifiant de l'espace privé du
//!   serveur à la première synchronisation : dossiers, notes et mutations en file sont réécrits.
//! * `sort_key` (chaîne d'ordre fractionnaire du serveur) ↔ `sibling_order` (flottant local) :
//!   16 chiffres hexadécimaux qui conservent l'ordre des flottants ; une clé étrangère garde son
//!   ordre relatif par interpolation.
//! * Dossier `section` ↔ séparateur ; dossier avec couleur ou émoji ↔ sujet.

use std::collections::BTreeSet;

use nb_model::ids::Uuid;
use nb_proto::{FolderKind, LibraryItem, LibraryMutation, LibraryRemoval, MutationKind, Role};
use nb_store::{Mutation, NoteFilter, NoteSort, NoteSummary, Organizer, OrganizerKind, Store, StoreError, TrashFilter, Workspace, WorkspaceKind};

/// Clé d'ordre du serveur pour un rang local (ordre des chaînes = ordre des flottants).
pub fn sort_key_of(order: f64) -> String {
    let b = order.to_bits();
    let k = if order.is_sign_negative() { !b } else { b | (1 << 63) };
    format!("{k:016x}")
}

/// Rang local d'une clé d'ordre (inverse de [`sort_key_of`]). Une clé étrangère (autre client)
/// est projetée sur ses 8 premiers octets, ce qui conserve l'ordre lexicographique.
pub fn order_of_key(key: &str) -> f64 {
    if key.len() == 16 {
        if let Ok(k) = u64::from_str_radix(key, 16) {
            let b = if k >> 63 == 1 { k & !(1 << 63) } else { !k };
            let f = f64::from_bits(b);
            if f.is_finite() {
                return f;
            }
        }
    }
    let mut v = 0u64;
    for (i, c) in key.bytes().take(8).enumerate() {
        v |= (c as u64) << (56 - 8 * i);
    }
    v as f64
}

fn note_filter_all(workspace: Option<Uuid>) -> NoteFilter {
    NoteFilter { workspace, trash: TrashFilter::All, ..Default::default() }
}

/// Ce que l'application d'un delta a changé.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryApplied {
    /// L'espace privé local a pris l'identifiant du serveur.
    pub private_remapped: bool,
    /// Éléments écrits ou retirés.
    pub changed: usize,
}

fn ws_ids(m: &mut MutationKind) -> Vec<&mut Uuid> {
    match m {
        MutationKind::FolderCreate { workspace_id, .. } | MutationKind::NoteCreate { workspace_id, .. } | MutationKind::NoteMove { workspace_id, .. } => {
            vec![workspace_id]
        }
        _ => Vec::new(),
    }
}

/// L'espace privé local devient `new` (identifiant du serveur).
fn remap_private(store: &mut dyn Store, old: Uuid, new: Uuid, name: &str, now: i64) -> Result<(), StoreError> {
    store.put_workspace(&Workspace { id: new, kind: WorkspaceKind::Private, name: name.to_owned(), updated_at: now })?;
    for mut o in store.organizers(Some(old))? {
        o.workspace = new;
        store.put_organizer(&o)?;
    }
    for mut n in store.list_notes(&note_filter_all(Some(old)), NoteSort::default())? {
        n.workspace = new;
        store.put_note(&n)?;
    }
    // Mutations en file : même ordre, espace réécrit.
    let pending = store.pending_mutations()?;
    let mut rewritten = Vec::new();
    for m in &pending {
        if let Ok(mut lm) = postcard::from_bytes::<LibraryMutation>(&m.payload) {
            let mut hit = false;
            for w in ws_ids(&mut lm.kind) {
                if *w == old {
                    *w = new;
                    hit = true;
                }
            }
            if hit {
                let payload = postcard::to_allocvec(&lm).map_err(|e| StoreError::Corrupt(e.to_string()))?;
                rewritten.push(Mutation { payload, ..m.clone() });
            }
        }
    }
    store.remove_mutations(&rewritten.iter().map(|m| m.key).collect::<Vec<_>>())?;
    for m in &rewritten {
        store.enqueue_mutation(m)?;
    }
    if old != new {
        store.delete_workspace(old)?;
    }
    let mut st = store.library_state()?;
    st.private_workspace = Some(new);
    store.set_library_state(&st)
}

fn ensure_workspace(store: &mut dyn Store, id: Uuid, known: &mut BTreeSet<Uuid>, now: i64) -> Result<(), StoreError> {
    if known.insert(id) {
        // Espace d'une note partagée par un autre compte.
        store.put_workspace(&Workspace { id, kind: WorkspaceKind::SharedWithMe, name: "Partagées avec moi".into(), updated_at: now })?;
    }
    Ok(())
}

/// Applique un delta (ou un état complet sans les suppressions) à la bibliothèque locale.
pub fn apply_delta(store: &mut dyn Store, upserts: &[LibraryItem], removals: &[LibraryRemoval], now: i64) -> Result<LibraryApplied, StoreError> {
    let mut out = LibraryApplied::default();
    let mut known: BTreeSet<Uuid> = store.workspaces()?.into_iter().map(|w| w.id).collect();
    // Espaces d'abord (les dossiers et notes y renvoient).
    for it in upserts {
        if let LibraryItem::Workspace { workspace_id, private, name } = it {
            if *private {
                let local = store.library_state()?.private_workspace;
                match local {
                    Some(old) if old != *workspace_id => {
                        remap_private(store, old, *workspace_id, name, now)?;
                        out.private_remapped = true;
                    }
                    Some(_) => store.put_workspace(&Workspace { id: *workspace_id, kind: WorkspaceKind::Private, name: name.clone(), updated_at: now })?,
                    None => {
                        remap_private(store, *workspace_id, *workspace_id, name, now)?;
                        out.private_remapped = true;
                    }
                }
            } else {
                store.put_workspace(&Workspace { id: *workspace_id, kind: WorkspaceKind::Team, name: name.clone(), updated_at: now })?;
            }
            known.insert(*workspace_id);
            out.changed += 1;
        }
    }
    for it in upserts {
        match it {
            LibraryItem::Workspace { .. } => {}
            LibraryItem::Folder { folder_id, workspace_id, parent_id, title, color, emoji, locked, sort_key, kind } => {
                ensure_workspace(store, *workspace_id, &mut known, now)?;
                let kind = match kind {
                    FolderKind::Section => OrganizerKind::Divider,
                    FolderKind::Folder if color.is_some() || emoji.is_some() => OrganizerKind::Subject,
                    FolderKind::Folder => OrganizerKind::Folder,
                };
                store.put_organizer(&Organizer {
                    id: *folder_id,
                    kind,
                    title: title.clone(),
                    parent: *parent_id,
                    workspace: *workspace_id,
                    color: color.clone(),
                    emoji: emoji.clone(),
                    locked: *locked,
                    sibling_order: order_of_key(sort_key),
                    updated_at: now,
                })?;
                out.changed += 1;
            }
            LibraryItem::Note {
                note_id, workspace_id, folder_id, title, created_at_ms, updated_at_ms, trashed_at_ms, favorite, last_opened_at_ms, has_audio, ..
            } => {
                ensure_workspace(store, *workspace_id, &mut known, now)?;
                let mut n = store.note(*note_id)?.unwrap_or_else(|| NoteSummary::new(*note_id, *workspace_id, title.clone(), *created_at_ms));
                n.workspace = *workspace_id;
                n.organizer = *folder_id;
                n.title = title.clone();
                n.created_at = *created_at_ms;
                n.updated_at = n.updated_at.max(*updated_at_ms);
                n.deleted_at = *trashed_at_ms;
                n.favorite = *favorite;
                n.last_opened = match (n.last_opened, *last_opened_at_ms) {
                    (Some(a), Some(b)) => Some(a.max(b)),
                    (a, b) => a.or(b),
                };
                n.has_recordings |= *has_audio;
                store.put_note(&n)?;
                out.changed += 1;
            }
        }
    }
    for r in removals {
        match r {
            LibraryRemoval::Workspace(w) => {
                if store.library_state()?.private_workspace != Some(*w) {
                    store.delete_workspace(*w)?;
                }
            }
            LibraryRemoval::Folder(f) => store.delete_organizer(*f, now)?,
            LibraryRemoval::Note(n) => store.purge_note(*n)?,
        }
        out.changed += 1;
    }
    Ok(out)
}

/// Identifiants créés localement et pas encore confirmés par le serveur (à ne pas retirer lors
/// d'une relecture complète).
fn pending_creations(store: &dyn Store) -> Result<BTreeSet<Uuid>, StoreError> {
    let mut out = BTreeSet::new();
    for m in store.pending_mutations()? {
        if let Ok(lm) = postcard::from_bytes::<LibraryMutation>(&m.payload) {
            match lm.kind {
                MutationKind::FolderCreate { folder_id, .. } => {
                    out.insert(folder_id);
                }
                MutationKind::NoteCreate { note_id, .. } => {
                    out.insert(note_id);
                }
                _ => {}
            }
        }
    }
    Ok(out)
}

/// Applique l'état complet (`GET /v1/library`) : écritures, puis retrait de ce que le serveur ne
/// connaît plus (sauf les créations locales encore en file).
pub fn apply_full(store: &mut dyn Store, items: &[LibraryItem], now: i64) -> Result<LibraryApplied, StoreError> {
    let mut applied = apply_delta(store, items, &[], now)?;
    let keep = pending_creations(store)?;
    let mut present = BTreeSet::new();
    for it in items {
        match it {
            LibraryItem::Workspace { workspace_id, .. } => present.insert(*workspace_id),
            LibraryItem::Folder { folder_id, .. } => present.insert(*folder_id),
            LibraryItem::Note { note_id, .. } => present.insert(*note_id),
        };
    }
    let gone = |id: &Uuid| !present.contains(id) && !keep.contains(id);
    let mut removals = Vec::new();
    removals.extend(store.organizers(None)?.into_iter().map(|o| o.id).filter(gone).map(LibraryRemoval::Folder));
    removals.extend(store.list_notes(&note_filter_all(None), NoteSort::default())?.into_iter().map(|n| n.id).filter(gone).map(LibraryRemoval::Note));
    let r = apply_delta(store, &[], &removals, now)?;
    applied.changed += r.changed;
    Ok(applied)
}

fn uuid(v: &serde_json::Value) -> Option<Uuid> {
    let s = v.as_str()?.replace('-', "");
    (s.len() == 32).then(|| u128::from_str_radix(&s, 16).ok().map(Uuid)).flatten()
}

fn role(v: &serde_json::Value) -> Role {
    match v.as_str() {
        Some("owner") => Role::Owner,
        Some("editor") => Role::Editor,
        _ => Role::Viewer,
    }
}

/// Lit l'état complet `GET /v1/library` (`{seq, workspaces, folders, notes}`).
pub fn parse_library_json(bytes: &[u8]) -> Result<(u64, Vec<LibraryItem>), String> {
    let v: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let seq = v["seq"].as_u64().ok_or("seq absent")?;
    let mut items = Vec::new();
    let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    for w in list("workspaces") {
        let Some(id) = uuid(&w["workspace_id"]) else { continue };
        items.push(LibraryItem::Workspace { workspace_id: id, private: w["kind"] == "private", name: w["name"].as_str().unwrap_or("").into() });
    }
    for f in list("folders") {
        // Dossier à la corbeille : absent pour le client (retiré localement).
        if f["trashed_at_ms"].as_i64().is_some() {
            continue;
        }
        let (Some(id), Some(ws)) = (uuid(&f["folder_id"]), uuid(&f["workspace_id"])) else { continue };
        items.push(LibraryItem::Folder {
            folder_id: id,
            workspace_id: ws,
            parent_id: uuid(&f["parent_id"]),
            title: f["title"].as_str().unwrap_or("").into(),
            color: f["color"].as_str().map(String::from),
            emoji: f["emoji"].as_str().map(String::from),
            locked: f["locked"].as_bool().unwrap_or(false),
            sort_key: f["sort_key"].as_str().unwrap_or("").into(),
            kind: if f["kind"] == "section" { FolderKind::Section } else { FolderKind::Folder },
        });
    }
    for n in list("notes") {
        let (Some(id), Some(ws)) = (uuid(&n["note_id"]), uuid(&n["workspace_id"])) else { continue };
        items.push(LibraryItem::Note {
            note_id: id,
            workspace_id: ws,
            folder_id: uuid(&n["folder_id"]),
            title: n["title"].as_str().unwrap_or("").into(),
            created_at_ms: n["created_at_ms"].as_i64().unwrap_or(0),
            updated_at_ms: n["updated_at_ms"].as_i64().unwrap_or(0),
            trashed_at_ms: n["trashed_at_ms"].as_i64(),
            favorite: n["favorite"].as_bool().unwrap_or(false),
            last_opened_at_ms: n["last_opened_at_ms"].as_i64(),
            has_audio: n["has_audio"].as_bool().unwrap_or(false),
            owner_id: uuid(&n["owner_id"]).unwrap_or_default(),
            my_role: role(&n["my_role"]),
            link: None,
            thumbnail_rev: n["thumbnail_rev"].as_u64().unwrap_or(0),
        });
    }
    Ok((seq, items))
}

// ---------------------------------------------------------------------------------------------
// Mutations locales

/// Vue de la bibliothèque locale servant à calculer les mutations d'une commande.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LibrarySnapshot {
    /// Dossiers, sujets, séparateurs.
    pub organizers: Vec<Organizer>,
    /// Notes (corbeille comprise).
    pub notes: Vec<NoteSummary>,
}

impl LibrarySnapshot {
    /// Lit la bibliothèque.
    pub fn read(store: &dyn Store) -> Result<Self, StoreError> {
        Ok(LibrarySnapshot { organizers: store.organizers(None)?, notes: store.list_notes(&note_filter_all(None), NoteSort::default())? })
    }
}

/// Mutations qui font passer le serveur de `before` à `after` (dans un ordre sûr : créations de
/// dossiers parents d'abord, puis notes, puis suppressions).
pub fn diff_mutations(before: &LibrarySnapshot, after: &LibrarySnapshot) -> Vec<MutationKind> {
    let mut out = Vec::new();
    let old_o: std::collections::BTreeMap<Uuid, &Organizer> = before.organizers.iter().map(|o| (o.id, o)).collect();
    let new_o: std::collections::BTreeMap<Uuid, &Organizer> = after.organizers.iter().map(|o| (o.id, o)).collect();
    // Créations : parents avant enfants.
    let mut created: Vec<&Organizer> = after.organizers.iter().filter(|o| !old_o.contains_key(&o.id)).collect();
    let depth = |o: &Organizer| {
        let mut d = 0;
        let mut p = o.parent;
        while let Some(id) = p {
            d += 1;
            p = new_o.get(&id).and_then(|x| x.parent);
            if d > 16 {
                break;
            }
        }
        d
    };
    created.sort_by_key(|o| depth(o));
    for o in created {
        out.push(MutationKind::FolderCreate {
            folder_id: o.id,
            workspace_id: o.workspace,
            parent_id: o.parent,
            title: o.title.clone(),
            color: o.color.clone(),
            emoji: o.emoji.clone(),
            locked: o.locked,
            sort_key: sort_key_of(o.sibling_order),
            kind: if o.kind == OrganizerKind::Divider { FolderKind::Section } else { FolderKind::Folder },
        });
    }
    for o in &after.organizers {
        let Some(p) = old_o.get(&o.id) else { continue };
        if p.title != o.title || p.color != o.color || p.emoji != o.emoji || p.locked != o.locked {
            out.push(MutationKind::FolderUpdate {
                folder_id: o.id,
                title: (p.title != o.title).then(|| o.title.clone()),
                color: (p.color != o.color).then(|| o.color.clone()),
                emoji: (p.emoji != o.emoji).then(|| o.emoji.clone()),
                locked: (p.locked != o.locked).then_some(o.locked),
            });
        }
        if p.parent != o.parent || p.sibling_order != o.sibling_order {
            out.push(MutationKind::FolderMove { folder_id: o.id, parent_id: o.parent, sort_key: sort_key_of(o.sibling_order) });
        }
    }
    let old_n: std::collections::BTreeMap<Uuid, &NoteSummary> = before.notes.iter().map(|n| (n.id, n)).collect();
    let new_n: BTreeSet<Uuid> = after.notes.iter().map(|n| n.id).collect();
    for n in &after.notes {
        match old_n.get(&n.id) {
            None => {
                out.push(MutationKind::NoteCreate { note_id: n.id, workspace_id: n.workspace, folder_id: n.organizer, title: n.title.clone(), created_at_ms: n.created_at });
                if n.deleted_at.is_some() {
                    out.push(MutationKind::NoteTrash { note_id: n.id });
                }
                if n.favorite {
                    out.push(MutationKind::NoteFavorite { note_id: n.id, favorite: true });
                }
            }
            Some(p) => {
                if p.title != n.title {
                    out.push(MutationKind::NoteRename { note_id: n.id, title: n.title.clone() });
                }
                if p.organizer != n.organizer || p.workspace != n.workspace {
                    out.push(MutationKind::NoteMove { note_id: n.id, workspace_id: n.workspace, folder_id: n.organizer });
                }
                if p.favorite != n.favorite {
                    out.push(MutationKind::NoteFavorite { note_id: n.id, favorite: n.favorite });
                }
                match (p.deleted_at, n.deleted_at) {
                    (None, Some(_)) => out.push(MutationKind::NoteTrash { note_id: n.id }),
                    (Some(_), None) => out.push(MutationKind::NoteRestore { note_id: n.id }),
                    _ => {}
                }
                if let Some(t) = n.last_opened.filter(|t| p.last_opened.is_none_or(|q| q < *t)) {
                    out.push(MutationKind::NoteOpened { note_id: n.id, at_ms: t });
                }
            }
        }
    }
    for n in &before.notes {
        if !new_n.contains(&n.id) {
            out.push(MutationKind::NotePurge { note_id: n.id });
        }
    }
    // Dossiers supprimés : les plus profonds d'abord.
    let mut deleted: Vec<&Organizer> = before.organizers.iter().filter(|o| !new_o.contains_key(&o.id)).collect();
    deleted.reverse();
    for o in deleted {
        out.push(MutationKind::FolderDelete { folder_id: o.id });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_keys_preserve_order() {
        let xs = [-1e9, -2.5, -0.0, 0.0, 0.5, 1.0, 500.0, 1e12];
        let keys: Vec<String> = xs.iter().map(|x| sort_key_of(*x)).collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted);
        for x in xs {
            assert_eq!(order_of_key(&sort_key_of(x)), x);
        }
        assert!(order_of_key("a0") < order_of_key("b"));
    }
}
