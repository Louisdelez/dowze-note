//! Matrice des permissions (§7, §8) : propriétaire, éditeur et lecteur invités, membres d'un
//! espace partagé, visiteurs d'un lien public, inconnu ; héritage, commentaires des lecteurs,
//! contrôle d'organisation sur les liens.

mod common;

use common::*;
use nb_model::prelude::*;
use nb_proto::{ErrorCode, OpBatch, OpResults, OpStatus, WireOp};
use reqwest::Method;
use serde_json::json;
use uuid::Uuid;

/// Pousse une op par REST (`POST /ops`) ; renvoie le statut de la première op.
async fn push(u: &TestUser, note: Uuid, payload: Option<Payload>) -> Result<OpStatus, u16> {
    let r = u.req(Method::POST, &format!("/v1/notes/{note}/replica")).json(&json!({})).send().await.unwrap();
    if !r.status().is_success() {
        return Err(r.status().as_u16());
    }
    let replica = r.json::<serde_json::Value>().await.unwrap()["replica_id"].as_u64().unwrap() as u16;
    // Rang suivant : relu depuis le serveur (les tests poussent une op à la fois).
    let log = u.req(Method::GET, &format!("/v1/notes/{note}/log")).send().await.unwrap();
    let chunk: nb_proto::LogChunk = nb_proto::decode_value(&log.bytes().await.unwrap()).unwrap();
    let mut n = Note::new(NoteHeader::default(), SiteId(replica));
    for o in &chunk.ops {
        n.receive(o.to_op().unwrap());
    }
    n.set_time(1);
    match payload {
        Some(p) => {
            n.commit(p);
        }
        None => {
            n.append_page();
        }
    }
    let op = n.take_outgoing(1).remove(0);
    let body = nb_proto::encode_value(&OpBatch { batch_id: 1, replica_id: replica, ops: vec![WireOp::from_op(&op)] });
    let r = u.req(Method::POST, &format!("/v1/notes/{note}/ops")).body(body).send().await.unwrap();
    if !r.status().is_success() {
        return Err(r.status().as_u16());
    }
    let res: OpResults = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
    Ok(res.results[0].status.clone())
}

fn accepted(s: &Result<OpStatus, u16>) -> bool {
    matches!(s, Ok(OpStatus::Accepted { .. }))
}

fn rejected(s: &Result<OpStatus, u16>, code: ErrorCode) -> bool {
    matches!(s, Ok(OpStatus::Rejected { error, .. }) if error.code == code)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn permission_matrix() {
    let srv = start().await;
    let owner = srv.user("owner@example.com").await;
    let editor = srv.user("editor@example.com").await;
    let viewer = srv.user("viewer@example.com").await;
    let wsm = srv.user("wsmember@example.com").await;
    let visitor = srv.user("visitor@example.com").await;
    let stranger = srv.user("stranger@example.com").await;
    srv.set_plan(owner.user_id, "team").await;

    let note = owner.create_note("Matrice").await;
    owner.share(note, "editor@example.com", "editor").await;
    owner.share(note, "viewer@example.com", "viewer").await;

    // Lecture : tous sauf l'inconnu (404, l'existence n'est pas révélée).
    for (u, ok) in [(&owner, true), (&editor, true), (&viewer, true), (&stranger, false)] {
        let (s, _) = u.status(Method::GET, &format!("/v1/notes/{note}"), None).await;
        assert_eq!(s, if ok { 200 } else { 404 }, "{}", u.email);
    }
    // Écriture d'ops.
    assert!(accepted(&push(&owner, note, None).await));
    assert!(accepted(&push(&editor, note, None).await));
    assert!(rejected(&push(&viewer, note, None).await, ErrorCode::NoteReadonly));
    assert_eq!(push(&stranger, note, None).await.err(), Some(404));

    // Commentaires d'un lecteur : permis si `viewers_can_comment`.
    let comment = || Payload::CreateComment(Box::new(CommentProps { anchor: CommentAnchor::Entities(vec![]), text: "remarque".into(), resolved: false }));
    assert!(accepted(&push(&viewer, note, Some(comment())).await));
    let (s, _) = owner.status(Method::PUT, &format!("/v1/notes/{note}/sharing/options"), Some(json!({ "viewers_can_comment": false }))).await;
    assert_eq!(s, 204);
    assert!(rejected(&push(&viewer, note, Some(comment())).await, ErrorCode::NoteReadonly));
    let comments = owner.get(&format!("/v1/notes/{note}/comments?state=all")).await;
    assert_eq!(comments["items"].as_array().unwrap().len(), 1);

    // Partage : éditeur oui, lecteur non ; transfert et purge réservés au propriétaire.
    let (s, _) = editor.status(Method::PUT, &format!("/v1/notes/{note}/sharing/link"), Some(json!({ "scope": "public", "role": "viewer" }))).await;
    assert_eq!(s, 200);
    let (s, _) = viewer.status(Method::PUT, &format!("/v1/notes/{note}/sharing/link"), Some(json!({ "scope": "public", "role": "editor" }))).await;
    assert_eq!(s, 403);
    let (s, _) = viewer.status(Method::POST, &format!("/v1/notes/{note}/members"), Some(json!({ "invites": [{ "email": "x@example.com", "role": "viewer" }] }))).await;
    assert_eq!(s, 403);
    let (s, _) = editor.status(Method::POST, &format!("/v1/notes/{note}/transfer"), Some(json!({ "new_owner_id": editor.user_id }))).await;
    assert_eq!(s, 403);
    let purge = |n: Uuid| json!({ "mutations": [{ "mutation_id": Uuid::now_v7(), "issued_at_ms": 0, "type": "note.purge", "args": { "note_id": n } }] });
    let r = editor.post("/v1/library/mutations", purge(note)).await;
    assert_eq!(r["results"][0]["status"], "rejected");
    assert_eq!(r["results"][0]["error"]["code"], "forbidden");

    // Lien public : le visiteur l'ouvre et devient lecteur ; écriture refusée.
    let sharing = owner.get(&format!("/v1/notes/{note}/sharing")).await;
    let token = sharing["link"]["token"].as_str().unwrap().to_string();
    assert!(viewer.get(&format!("/v1/notes/{note}/sharing")).await["link"]["token"].is_null(), "jeton caché aux lecteurs");
    let (s, _) = visitor.status(Method::GET, &format!("/v1/notes/{note}"), None).await;
    assert_eq!(s, 404, "pas d'accès avant l'ouverture du lien");
    let l = visitor.get(&format!("/v1/links/{token}")).await;
    assert_eq!(l["role"], "viewer");
    let (s, _) = visitor.status(Method::GET, &format!("/v1/notes/{note}"), None).await;
    assert_eq!(s, 200);
    assert!(rejected(&push(&visitor, note, None).await, ErrorCode::NoteReadonly));
    let swm = visitor.get("/v1/shared-with-me").await;
    assert_eq!(swm["items"].as_array().unwrap().len(), 1);
    // Lecture anonyme de l'instantané.
    let r = srv.http.get(srv.url(&format!("/v1/links/{token}/note"))).send().await.unwrap();
    assert_eq!(r.status(), 200);
    assert!(Snapshot::decode(&r.bytes().await.unwrap()).is_ok());
    // Lien en édition : le visiteur peut écrire (maximum des rôles).
    owner.status(Method::PUT, &format!("/v1/notes/{note}/sharing/link"), Some(json!({ "scope": "public", "role": "editor" }))).await;
    assert!(accepted(&push(&visitor, note, None).await));
    // Rotation : l'ancien jeton et les visites ne donnent plus accès.
    owner.post(&format!("/v1/notes/{note}/sharing/link/rotate"), json!({})).await;
    let (s, _) = visitor.status(Method::GET, &format!("/v1/links/{token}"), None).await;
    assert_eq!(s, 404);
    let (s, _) = visitor.status(Method::GET, &format!("/v1/notes/{note}"), None).await;
    assert_eq!(s, 404);
    // Lien restreint : rien pour un inconnu.
    owner.status(Method::PUT, &format!("/v1/notes/{note}/sharing/link"), Some(json!({ "scope": "restricted", "role": "viewer" }))).await;

    // Espace partagé : le rôle d'espace s'applique à ses notes.
    let ws = owner.post("/v1/workspaces", json!({ "name": "Équipe", "default_role": "viewer" })).await["workspace_id"].as_str().unwrap().parse::<Uuid>().unwrap();
    let (s, _) = owner.status(Method::POST, &format!("/v1/workspaces/{ws}/members"), Some(json!({ "email": "wsmember@example.com" }))).await;
    assert_eq!(s, 204);
    let wnote = Uuid::now_v7();
    let r = owner
        .post("/v1/library/mutations", json!({ "mutations": [{ "mutation_id": Uuid::now_v7(), "issued_at_ms": 0, "type": "note.create", "args": { "note_id": wnote, "workspace_id": ws, "title": "Espace" } }] }))
        .await;
    assert_eq!(r["results"][0]["status"], "applied");
    assert!(rejected(&push(&wsm, wnote, None).await, ErrorCode::NoteReadonly), "lecteur hérité de l'espace");
    let (s, _) = owner.status(Method::PATCH, &format!("/v1/workspaces/{ws}/members/{}", wsm.user_id), Some(json!({ "role": "editor" }))).await;
    assert_eq!(s, 204);
    assert!(accepted(&push(&wsm, wnote, None).await), "éditeur hérité");
    let lib = wsm.get("/v1/library").await;
    assert!(lib["notes"].as_array().unwrap().iter().any(|n| n["note_id"] == wnote.to_string() && n["my_role"] == "editor"));
    // Un éditeur de note isolée ne voit pas l'espace.
    let (s, _) = editor.status(Method::GET, &format!("/v1/notes/{wnote}"), None).await;
    assert_eq!(s, 404);
    // Retrait de l'espace : plus d'accès.
    owner.status(Method::DELETE, &format!("/v1/workspaces/{ws}/members/{}", wsm.user_id), None).await;
    let (s, _) = wsm.status(Method::GET, &format!("/v1/notes/{wnote}"), None).await;
    assert_eq!(s, 404);

    // Transfert : l'éditeur devient propriétaire, l'ancien propriétaire reste éditeur.
    let (s, _) = owner.status(Method::POST, &format!("/v1/notes/{note}/transfer"), Some(json!({ "new_owner_id": editor.user_id }))).await;
    assert_eq!(s, 204);
    let n = editor.get(&format!("/v1/notes/{note}")).await;
    assert_eq!(n["my_role"], "owner");
    let n = owner.get(&format!("/v1/notes/{note}")).await;
    assert_eq!(n["my_role"], "editor");
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn org_control_disables_links_and_limits() {
    let srv = start().await;
    let owner = srv.user("boss@example.com").await;
    let other = srv.user("ext@example.com").await;
    // Plan gratuit : 10 notes partagées par lien au plus, 5 notes au plus.
    let mut notes = Vec::new();
    for i in 0..5 {
        notes.push(owner.create_note(&format!("n{i}")).await);
    }
    let ws = owner.private_workspace().await;
    let r = owner
        .post("/v1/library/mutations", json!({ "mutations": [{ "mutation_id": Uuid::now_v7(), "issued_at_ms": 0, "type": "note.create", "args": { "note_id": Uuid::now_v7(), "workspace_id": ws, "title": "6e" } }] }))
        .await;
    assert_eq!(r["results"][0]["error"]["code"], "note_limit_reached");

    // Organisation qui coupe le partage par lien : les liens existants cessent de fonctionner.
    owner.status(Method::PUT, &format!("/v1/notes/{}/sharing/link", notes[0]), Some(json!({ "scope": "public", "role": "viewer" }))).await;
    let token = owner.get(&format!("/v1/notes/{}/sharing", notes[0])).await["link"]["token"].as_str().unwrap().to_string();
    other.get(&format!("/v1/links/{token}")).await;
    let org = owner.post("/v1/orgs", json!({ "name": "ACME" })).await["org_id"].as_str().unwrap().to_string();
    let (s, _) = owner.status(Method::PUT, &format!("/v1/orgs/{org}/controls"), Some(json!({ "link_sharing": false }))).await;
    assert_eq!(s, 200);
    let (s, _) = other.status(Method::GET, &format!("/v1/links/{token}"), None).await;
    assert_eq!(s, 404);
    let (s, _) = other.status(Method::GET, &format!("/v1/notes/{}", notes[0]), None).await;
    assert_eq!(s, 404);
    let (s, v) = owner.status(Method::PUT, &format!("/v1/notes/{}/sharing/link", notes[1]), Some(json!({ "scope": "public", "role": "viewer" }))).await;
    assert_eq!((s, v["error"]["code"].as_str()), (403, Some("blocked_by_org")));
    // Plan d'organisation (team) : notes illimitées.
    let r = owner
        .post("/v1/library/mutations", json!({ "mutations": [{ "mutation_id": Uuid::now_v7(), "issued_at_ms": 0, "type": "note.create", "args": { "note_id": Uuid::now_v7(), "workspace_id": ws, "title": "6e" } }] }))
        .await;
    assert_eq!(r["results"][0]["status"], "applied");
    let audit = owner.get(&format!("/v1/orgs/{org}/audit")).await;
    assert!(audit["items"].as_array().unwrap().iter().any(|e| e["type"] == "controls.updated"));
    srv.stop().await;
}
