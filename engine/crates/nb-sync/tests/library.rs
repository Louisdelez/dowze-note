//! Bibliothèque : deltas et état complet du serveur appliqués à `nb-store`, espace privé,
//! mutations locales calculées par différence.

mod common;

use common::*;
use nb_model::ids::Uuid;
use nb_proto::*;
use nb_store::{MemStore, NoteSummary, Organizer, OrganizerKind, Store, TrashFilter};
use nb_sync::library::{apply_delta, diff_mutations, sort_key_of, LibrarySnapshot};
use nb_sync::{Output, SyncEvent};

const LOCAL_WS: Uuid = Uuid(0x10CA1);

fn folder(id: u128, parent: Option<u128>, title: &str) -> LibraryItem {
    LibraryItem::Folder {
        folder_id: Uuid(id),
        workspace_id: PRIVATE_WS,
        parent_id: parent.map(Uuid),
        title: title.into(),
        color: None,
        emoji: None,
        locked: false,
        sort_key: sort_key_of(id as f64),
        kind: FolderKind::Folder,
    }
}

fn note(id: u128, folder: Option<u128>, title: &str, trashed: Option<i64>) -> LibraryItem {
    LibraryItem::Note {
        note_id: Uuid(id),
        workspace_id: PRIVATE_WS,
        folder_id: folder.map(Uuid),
        title: title.into(),
        created_at_ms: 5,
        updated_at_ms: 6,
        trashed_at_ms: trashed,
        favorite: false,
        last_opened_at_ms: None,
        has_audio: false,
        owner_id: Uuid(1),
        my_role: Role::Owner,
        link: None,
        thumbnail_rev: 0,
    }
}

fn local_library() -> MemStore {
    let mut s = MemStore::new();
    s.put_workspace(&nb_store::Workspace { id: LOCAL_WS, kind: nb_store::WorkspaceKind::Private, name: "Ma bibliothèque".into(), updated_at: 0 }).unwrap();
    let mut st = s.library_state().unwrap();
    st.private_workspace = Some(LOCAL_WS);
    s.set_library_state(&st).unwrap();
    s
}

#[test]
fn deltas_create_rename_move_trash_and_remove() {
    let mut s = local_library();
    // Une note locale créée hors ligne, et sa mutation en file sur l'espace local.
    s.put_note(&NoteSummary::new(Uuid(50), LOCAL_WS, "hors ligne", 1)).unwrap();
    let m = LibraryMutation { mutation_id: Uuid(9), issued_at_ms: 1, kind: MutationKind::NoteCreate { note_id: Uuid(50), workspace_id: LOCAL_WS, folder_id: None, title: "hors ligne".into(), created_at_ms: 1 } };
    s.enqueue_mutation(&nb_store::Mutation { key: Uuid(9), timestamp: 1, kind: "note.create".into(), payload: postcard::to_allocvec(&m).unwrap() }).unwrap();

    // Premier delta : espace privé du serveur, un dossier, une note dedans.
    let ws = LibraryItem::Workspace { workspace_id: PRIVATE_WS, private: true, name: "Privé".into() };
    let r = apply_delta(&mut s, &[ws, folder(7, None, "Bio"), note(60, Some(7), "Cellule", None)], &[], 10).unwrap();
    assert!(r.private_remapped);
    assert_eq!(s.library_state().unwrap().private_workspace, Some(PRIVATE_WS));
    assert!(s.workspaces().unwrap().iter().all(|w| w.id != LOCAL_WS), "espace local remplacé");
    assert_eq!(s.note(Uuid(50)).unwrap().unwrap().workspace, PRIVATE_WS, "note locale rattachée");
    let queued: LibraryMutation = postcard::from_bytes(&s.pending_mutations().unwrap()[0].payload).unwrap();
    assert!(matches!(queued.kind, MutationKind::NoteCreate { workspace_id, .. } if workspace_id == PRIVATE_WS), "mutation en file réécrite");
    assert_eq!(s.organizer(Uuid(7)).unwrap().unwrap().title, "Bio");
    assert_eq!(s.note(Uuid(60)).unwrap().unwrap().organizer, Some(Uuid(7)));

    // Renommage, déplacement, corbeille, puis suppression.
    apply_delta(&mut s, &[folder(7, None, "Biologie"), folder(8, Some(7), "Cours"), note(60, Some(8), "Cellule animale", None)], &[], 11).unwrap();
    assert_eq!(s.organizer(Uuid(7)).unwrap().unwrap().title, "Biologie");
    let n = s.note(Uuid(60)).unwrap().unwrap();
    assert_eq!((n.title.as_str(), n.organizer), ("Cellule animale", Some(Uuid(8))));
    apply_delta(&mut s, &[note(60, Some(8), "Cellule animale", Some(12))], &[], 12).unwrap();
    assert!(s.note(Uuid(60)).unwrap().unwrap().deleted_at.is_some());
    apply_delta(&mut s, &[], &[LibraryRemoval::Note(Uuid(60)), LibraryRemoval::Folder(Uuid(8))], 13).unwrap();
    assert!(s.note(Uuid(60)).unwrap().is_none());
    assert!(s.organizer(Uuid(8)).unwrap().is_none());
}

#[test]
fn full_state_removes_what_the_server_forgot_but_keeps_local_creations() {
    let mut s = local_library();
    apply_delta(&mut s, &[LibraryItem::Workspace { workspace_id: PRIVATE_WS, private: true, name: "Privé".into() }, folder(7, None, "Bio"), note(60, None, "A", None), note(61, None, "B", None)], &[], 1).unwrap();
    s.put_note(&NoteSummary::new(Uuid(70), PRIVATE_WS, "pas encore envoyée", 1)).unwrap();
    let m = LibraryMutation { mutation_id: Uuid(9), issued_at_ms: 1, kind: MutationKind::NoteCreate { note_id: Uuid(70), workspace_id: PRIVATE_WS, folder_id: None, title: "x".into(), created_at_ms: 1 } };
    s.enqueue_mutation(&nb_store::Mutation { key: Uuid(9), timestamp: 1, kind: "note.create".into(), payload: postcard::to_allocvec(&m).unwrap() }).unwrap();
    let json = serde_json::json!({
        "seq": 42,
        "workspaces": [{ "workspace_id": "00000000-0000-0000-0000-0000aaaa0000", "kind": "private", "name": "Privé" }],
        "folders": [],
        "notes": [{ "note_id": "00000000-0000-0000-0000-00000000003c", "workspace_id": "00000000-0000-0000-0000-0000aaaa0000", "title": "A renommée", "created_at_ms": 5, "updated_at_ms": 9, "my_role": "owner" }],
    });
    let mut net = Net::new(1, Uuid(0x5EED));
    net.connect(0);
    let d = &mut net.devices[0];
    d.store = s;
    let out = d.client.apply_library_snapshot(json.to_string().as_bytes(), 50, &mut d.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Event(SyncEvent::LibraryDelta { .. }))));
    let s = &d.store;
    assert_eq!(s.library_state().unwrap().sequence_id, 42);
    assert_eq!(s.note(Uuid(60)).unwrap().unwrap().title, "A renommée");
    assert!(s.note(Uuid(61)).unwrap().is_none(), "oubliée par le serveur");
    assert!(s.organizer(Uuid(7)).unwrap().is_none());
    assert!(s.note(Uuid(70)).unwrap().is_some(), "création locale en file conservée");
}

#[test]
fn local_changes_become_ordered_mutations() {
    let o = |id: u128, parent: Option<u128>, title: &str| Organizer {
        id: Uuid(id),
        kind: OrganizerKind::Folder,
        title: title.into(),
        parent: parent.map(Uuid),
        workspace: PRIVATE_WS,
        color: None,
        emoji: None,
        locked: false,
        sibling_order: 1.0,
        updated_at: 0,
    };
    let n = |id: u128, folder: Option<u128>, title: &str| {
        let mut x = NoteSummary::new(Uuid(id), PRIVATE_WS, title, 1);
        x.organizer = folder.map(Uuid);
        x
    };
    let before = LibrarySnapshot { organizers: vec![o(1, None, "A"), o(9, None, "Vieux")], notes: vec![n(50, None, "x"), n(51, None, "y")] };
    let mut trashed = n(51, None, "y");
    trashed.deleted_at = Some(3);
    // Enfant créé avant son parent dans la liste : l'ordre des mutations doit corriger.
    let after = LibrarySnapshot { organizers: vec![o(1, None, "A2"), o(3, Some(2), "Enfant"), o(2, Some(1), "Parent")], notes: vec![n(50, Some(3), "x"), trashed, n(52, Some(2), "z")] };
    let kinds: Vec<&str> = diff_mutations(&before, &after).iter().map(|m| m.name()).collect();
    assert_eq!(kinds, vec!["folder.create", "folder.create", "folder.update", "note.move", "note.trash", "note.create", "folder.delete"]);
    let ms = diff_mutations(&before, &after);
    assert!(matches!(&ms[0], MutationKind::FolderCreate { folder_id, .. } if *folder_id == Uuid(2)), "parent d'abord");
    let _ = TrashFilter::All;
}
