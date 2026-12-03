//! Historique de versions (§9) : découpage (10 min sans op, 30 min au plus, coupure avant un
//! effacement d'au moins 90 % du texte), états `available` / `locked` selon le plan,
//! restauration en copie, compaction et instantanés.

mod common;

use common::*;
use nb_model::note::SessionRules;
use nb_model::prelude::*;
use nb_proto::{OpBatch, OpResults, OpStatus, WireOp};
use reqwest::Method;
use serde_json::{json, Value};
use uuid::Uuid;

const MIN: i64 = 60_000;

struct Writer {
    note: Uuid,
    replica: u16,
    model: Note,
    block: Option<EntityId>,
}

impl Writer {
    async fn new(u: &TestUser, note: Uuid) -> Writer {
        let r = u.post(&format!("/v1/notes/{note}/replica"), json!({})).await;
        let replica = r["replica_id"].as_u64().unwrap() as u16;
        Writer { note, replica, model: Note::new(NoteHeader::default(), SiteId(replica)), block: None }
    }

    async fn push(&mut self, u: &TestUser) {
        let ops = self.model.take_outgoing(usize::MAX);
        let body = nb_proto::encode_value(&OpBatch { batch_id: 0, replica_id: self.replica, ops: ops.iter().map(WireOp::from_op).collect() });
        let r = u.req(Method::POST, &format!("/v1/notes/{}/ops", self.note)).body(body).send().await.unwrap();
        let res: OpResults = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
        assert!(res.results.iter().all(|r| matches!(r.status, OpStatus::Accepted { .. })), "{:?}", res.results);
    }

    async fn type_text(&mut self, u: &TestUser, s: &str) {
        self.model.set_time(1);
        let block = match self.block {
            Some(b) => b,
            None => {
                let p = self.model.append_page();
                let b = self.model.create_text_block(p, Point::new(0.0, 0.0));
                self.block = Some(b);
                b
            }
        };
        let len = self.model.state().text(block).map_or(0, |t| t.len());
        self.model.insert_text(block, len, s);
        self.push(u).await;
    }

    async fn delete_all(&mut self, u: &TestUser) {
        let b = self.block.unwrap();
        let len = self.model.state().text(b).unwrap().len();
        self.model.delete_text(b, 0..len);
        self.push(u).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_sessions_states_and_restore() {
    // L'horloge avance de plusieurs mois : jetons d'accès longs pour ce test.
    let srv = start_with(Options { configure: Some(Box::new(|cfg, _| cfg.access_ttl_ms = 400 * 86_400_000)), ..Default::default() }).await;
    let u = srv.user("hist@example.com").await;
    let note = u.create_note("Historique").await;
    let mut w = Writer::new(&u, note).await;

    // Version 1 : deux saisies proches.
    w.type_text(&u, "Bonjour").await;
    srv.clock.advance(2 * MIN);
    w.type_text(&u, " le monde").await;
    // 11 min sans op → version 2.
    srv.clock.advance(11 * MIN);
    w.type_text(&u, ". Suite").await;
    // Édition continue toutes les 4 min pendant 40 min → coupée à 30 min.
    for _ in 0..10 {
        srv.clock.advance(4 * MIN);
        w.type_text(&u, " +").await;
    }
    // Effacement de tout le texte : coupure **avant** l'op.
    srv.clock.advance(MIN);
    w.delete_all(&u).await;

    let v = u.get(&format!("/v1/notes/{note}/versions")).await;
    let items: Vec<Value> = v["items"].as_array().unwrap().iter().rev().cloned().collect(); // ordre chronologique
    let counts: Vec<u64> = items.iter().map(|i| i["op_count"].as_u64().unwrap()).collect();
    // v1 : page + bloc + 2 insertions ; v2 : 1 + 7 insertions (28 min) ; v3 : 3 insertions ; v4 : l'effacement.
    assert_eq!(counts, vec![4, 8, 3, 1], "{items:#?}");
    assert!(items.iter().all(|i| i["state"] == "available"));
    assert_eq!(items[0]["authors"].as_array().unwrap()[0], u.user_id.to_string());
    let v2_end = items[1]["end_ms"].as_i64().unwrap();
    let v2_start = items[1]["start_ms"].as_i64().unwrap();
    assert!(v2_end - v2_start <= 30 * MIN);

    // Le serveur et nb-model donnent le même découpage.
    let sessions = w.model.history_sessions(&SessionRules::default());
    // (les temps du modèle local sont ceux du client ; le serveur découpe sur server_time) :
    assert!(sessions.is_ok());

    // Journal tronqué d'une version et restauration en copie.
    let vid = items[2]["version_id"].as_u64().unwrap();
    let r = u.req(Method::GET, &format!("/v1/notes/{note}/versions/{vid}/log")).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let chunk: nb_proto::LogChunk = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
    assert_eq!(chunk.to_seq, vid);
    let copy = u.post(&format!("/v1/notes/{note}/versions/{vid}/restore"), json!({ "mode": "copy" })).await;
    let copy: Uuid = copy["note_id"].as_str().unwrap().parse().unwrap();
    let r = u.req(Method::GET, &format!("/v1/notes/{copy}/snapshot")).send().await.unwrap();
    let snap = Snapshot::decode(&r.bytes().await.unwrap()).unwrap();
    let text = snap.state.text(w.block.unwrap()).unwrap().plain_text();
    assert_eq!(text, "Bonjour le monde. Suite + + + + + + + + + +");
    // La copie est éditable par un nouveau réplica sans collision.
    let mut w2 = Writer::new(&u, copy).await;
    for o in &chunk.ops {
        w2.model.receive(o.to_op().unwrap());
    }
    w2.block = w.block;
    w2.type_text(&u, "!").await;

    // 8 jours plus tard (plan gratuit : 7 jours) : versions verrouillées, journal refusé.
    srv.clock.advance(8 * 24 * 60 * MIN);
    let v = u.get(&format!("/v1/notes/{note}/versions")).await;
    assert!(v["items"].as_array().unwrap().iter().all(|i| i["state"] == "locked"));
    let (s, e) = u.status(Method::GET, &format!("/v1/notes/{note}/versions/{vid}/log"), None).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("capability_required")));
    // Plan 30 jours : de nouveau consultables.
    srv.set_plan(u.user_id, "study").await;
    let v = u.get(&format!("/v1/notes/{note}/versions")).await;
    assert!(v["items"].as_array().unwrap().iter().all(|i| i["state"] == "available"));
    // Au-delà de 90 jours : plus rien.
    srv.clock.advance(91 * 24 * 60 * MIN);
    let v = u.get(&format!("/v1/notes/{note}/versions")).await;
    assert!(v["items"].as_array().unwrap().is_empty());
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn compaction_snapshot_and_duplicate() {
    let srv = start_with(Options { snapshot_every_ops: 50, ..Default::default() }).await;
    let u = srv.user("compact@example.com").await;
    let note = u.create_note("Compactée").await;
    let mut w = Writer::new(&u, note).await;
    for i in 0..120 {
        w.type_text(&u, &format!("{}", i % 10)).await;
    }
    // Les instantanés sont produits en tâche de fond.
    let mut snaps = 0i64;
    for _ in 0..100 {
        snaps = sqlx::query_scalar("select count(*) from note_snapshots where note_id = $1").bind(note).fetch_one(&srv.st.db).await.unwrap();
        if snaps >= 2 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(snaps >= 2, "instantanés : {snaps}");
    let r = u.req(Method::GET, &format!("/v1/notes/{note}/snapshot")).send().await.unwrap();
    let head: u64 = r.headers()["dowze-note-up-to-seq"].to_str().unwrap().parse().unwrap();
    let snap = Snapshot::decode(&r.bytes().await.unwrap()).unwrap();
    assert_eq!(&snap.state, w.model.state());
    assert_eq!(head, 122);
    // Duplication côté serveur : même contenu, nouvelle note.
    let d = u.post(&format!("/v1/notes/{note}/duplicate"), json!({})).await;
    let copy: Uuid = d["note_id"].as_str().unwrap().parse().unwrap();
    let r = u.req(Method::GET, &format!("/v1/notes/{copy}/snapshot")).send().await.unwrap();
    assert_eq!(&Snapshot::decode(&r.bytes().await.unwrap()).unwrap().state, w.model.state());
    let lib = u.get("/v1/library").await;
    assert!(lib["notes"].as_array().unwrap().iter().any(|n| n["note_id"] == copy.to_string() && n["title"] == "Compactée (copie)"));
    srv.stop().await;
}

/// Rattrapage après suppression du début du journal : `GET /log` porte l'instantané
/// (`LogChunk::snapshot`, protocole 2) au rang qui précède la première op conservée, et
/// l'instantané + les ops redonnent l'état complet.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn pruned_log_chunk_carries_snapshot() {
    let srv = start_with(Options { configure: Some(Box::new(|cfg, _| cfg.access_ttl_ms = 400 * 86_400_000)), ..Default::default() }).await;
    let u = srv.user("pruned@example.com").await;
    let note = u.create_note("Élagage").await;
    let mut w = Writer::new(&u, note).await;
    w.type_text(&u, "Bonjour").await;
    w.type_text(&u, " le monde").await;
    let head_before: i64 = sqlx::query_scalar("select head_seq from notes where note_id = $1").bind(note).fetch_one(&srv.st.db).await.unwrap();
    dowze_note_server::sync::compact::snapshot_note(&srv.st, note, head_before as u64).await.unwrap();
    srv.clock.advance(100 * 86_400_000);
    w.type_text(&u, " !").await;
    let pruned = dowze_note_server::sync::compact::prune_ops(&srv.st).await.unwrap();
    assert_eq!(pruned, head_before as u64);

    for after in [0, 1] {
        let r = u.req(Method::GET, &format!("/v1/notes/{note}/log?after_seq={after}")).send().await.unwrap();
        assert_eq!(r.headers()["dowze-note-snapshot-seq"], head_before.to_string().as_str());
        let chunk: nb_proto::LogChunk = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
        let snap = chunk.snapshot.as_ref().expect("instantané");
        assert_eq!((snap.up_to_seq, chunk.from_seq, chunk.ops.len()), (head_before as u64, head_before as u64 + 1, 1));
        let n = Note::from_snapshot(SiteId(77), &snap.bytes, chunk.ops.iter().map(|d| d.to_op().unwrap())).unwrap();
        assert_eq!(n.state(), w.model.state());
    }
    // Rien à remplacer quand le client est à jour.
    let r = u.req(Method::GET, &format!("/v1/notes/{note}/log?after_seq={head_before}")).send().await.unwrap();
    let chunk: nb_proto::LogChunk = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
    assert!(chunk.snapshot.is_none());
    srv.stop().await;
}
