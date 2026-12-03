//! Protocole de synchronisation (§5) : push / result, livraisons, doublons, `out_of_order`,
//! refus définitif neutralisé, ops transitoires, présence, rattrapage REST, renvoi après 10 s.

mod common;

use std::time::Duration;

use common::*;
use nb_model::prelude::*;
use nb_proto::{DeliveredOp, ErrorCode, Message, OpStatus, WireOp};
use serde_json::json;

fn note_for(replica: u16) -> Note {
    let mut n = Note::new(NoteHeader::default(), SiteId(replica));
    n.set_time(1_700_000_000_000);
    n
}

fn wire(ops: &[Op]) -> Vec<WireOp> {
    ops.iter().map(WireOp::from_op).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn push_deliver_duplicate_out_of_order_and_neutral() {
    let srv = start().await;
    let alice = srv.user("alice@example.com").await;
    let bob = srv.user("bob@example.com").await;
    let note = alice.create_note("Cours").await;
    alice.share(note, "bob@example.com", "editor").await;

    let mut a = alice.ws().await;
    let mut b = bob.ws().await;
    let (ra, role_a, head) = a.open(note, 0).await;
    let (rb, role_b, _) = b.open(note, 0).await;
    assert_eq!(head, 0);
    assert_eq!(role_a, nb_proto::Role::Owner);
    assert_eq!(role_b, nb_proto::Role::Editor);
    assert_ne!(ra, rb);

    // Alice : page + bloc + texte.
    let mut na = note_for(ra);
    let page = na.append_page();
    let block = na.create_text_block(page, Point::new(10.0, 10.0));
    na.insert_text(block, 0, "Bonjour");
    let ops = na.take_outgoing(100);
    assert_eq!(ops.len(), 3);
    a.send(Message::OpsPush { note_id: nb(note), batch_id: 1, ops: wire(&ops) }).await;
    let r = a.wait_for(|m| matches!(m, Message::OpsResult { .. })).await;
    let Message::OpsResult { results, head_seq, .. } = r.body else { unreachable!() };
    assert_eq!(head_seq, 3);
    for (i, res) in results.iter().enumerate() {
        assert!(matches!(res.status, OpStatus::Accepted { server_seq, .. } if server_seq == i as u64 + 1), "{res:?}");
    }

    // Bob reçoit les trois ops et accuse réception.
    let d = b.wait_for(|m| matches!(m, Message::OpsDeliver { .. })).await;
    let Message::OpsDeliver { delivery_id, from_seq, to_seq, ops: delivered, .. } = d.body else { unreachable!() };
    assert_eq!((from_seq, to_seq, delivered.len()), (1, 3, 3));
    let mut nbob = note_for(rb);
    for o in &delivered {
        nbob.receive(o.to_op().unwrap());
    }
    b.send(Message::OpsReceived { note_id: nb(note), delivery_id, up_to_seq: to_seq }).await;
    assert_eq!(nbob.state(), na.state());

    // Doublon : renvoi du même lot.
    a.send(Message::OpsPush { note_id: nb(note), batch_id: 2, ops: wire(&ops) }).await;
    let r = a.wait_for(|m| matches!(m, Message::OpsResult { batch_id: 2, .. })).await;
    let Message::OpsResult { results, .. } = r.body else { unreachable!() };
    assert!(results.iter().all(|r| matches!(r.status, OpStatus::Duplicate { .. })));

    // Trou : l'op 2 sans l'op 1 → out_of_order (expected_seq) ; puis envoi complet.
    na.insert_text(block, 7, " !");
    na.insert_text(block, 9, "?");
    let more = na.take_outgoing(10);
    a.send(Message::OpsPush { note_id: nb(note), batch_id: 3, ops: wire(&more[1..]) }).await;
    let r = a.wait_for(|m| matches!(m, Message::OpsResult { batch_id: 3, .. })).await;
    let Message::OpsResult { results, .. } = r.body else { unreachable!() };
    match &results[0].status {
        OpStatus::Rejected { error, expected_seq } => {
            assert_eq!(error.code, ErrorCode::OutOfOrder);
            assert!(error.retryable);
            assert_eq!(*expected_seq, Some(more[0].seq));
        }
        s => panic!("out_of_order attendu : {s:?}"),
    }
    a.send(Message::OpsPush { note_id: nb(note), batch_id: 4, ops: wire(&more) }).await;
    let r = a.wait_for(|m| matches!(m, Message::OpsResult { batch_id: 4, .. })).await;
    let Message::OpsResult { results, head_seq, .. } = r.body else { unreachable!() };
    assert!(results.iter().all(|r| matches!(r.status, OpStatus::Accepted { .. })));
    assert_eq!(head_seq, 5);

    // Refus définitif : commentaire de plus de 256 caractères → op neutre diffusée.
    let long = "x".repeat(300);
    na.commit(Payload::CreateComment(Box::new(CommentProps { anchor: CommentAnchor::Entities(vec![block]), text: long, resolved: false })));
    na.insert_text(block, 0, "»");
    let bad = na.take_outgoing(10);
    a.send(Message::OpsPush { note_id: nb(note), batch_id: 5, ops: wire(&bad) }).await;
    let r = a.wait_for(|m| matches!(m, Message::OpsResult { batch_id: 5, .. })).await;
    let Message::OpsResult { results, .. } = r.body else { unreachable!() };
    match &results[0].status {
        OpStatus::Rejected { error, .. } => {
            assert_eq!(error.code, ErrorCode::InvalidOp);
            assert!(!error.retryable);
        }
        s => panic!("invalid_op attendu : {s:?}"),
    }
    // L'op suivante du réplica n'est pas bloquée.
    assert!(matches!(results[1].status, OpStatus::Accepted { server_seq: 7, .. }), "{:?}", results[1]);
    // Bob reçoit 4..=7 dont l'op neutre à la place du commentaire.
    let mut got: Vec<DeliveredOp> = Vec::new();
    while got.last().map(|o| o.server_seq) != Some(7) {
        let d = b.wait_for(|m| matches!(m, Message::OpsDeliver { .. })).await;
        let Message::OpsDeliver { delivery_id, to_seq, ops, .. } = d.body else { unreachable!() };
        got.extend(ops);
        b.send(Message::OpsReceived { note_id: nb(note), delivery_id, up_to_seq: to_seq }).await;
    }
    let neutral = got.iter().find(|o| o.server_seq == 6).unwrap().to_op().unwrap();
    assert_eq!(neutral.payload, Payload::Neutralized);
    assert_eq!(neutral.id, bad[0].id);
    for o in &got {
        nbob.receive(o.to_op().unwrap());
    }
    // Alice neutralise localement grâce au résultat.
    for (op, res) in bad.iter().zip(&results) {
        na.on_ack(&to_ack(op, res));
    }
    assert_eq!(nbob.state(), na.state());
    assert_eq!(nbob.state().text(block).unwrap().plain_text(), "»Bonjour !?");

    // Rattrapage REST du journal complet.
    let r = alice.req(reqwest::Method::GET, &format!("/v1/notes/{note}/log?after_seq=0")).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let chunk: nb_proto::LogChunk = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
    assert_eq!((chunk.from_seq, chunk.to_seq, chunk.head_seq, chunk.ops.len()), (1, 7, 7, 7));

    a.close().await;
    b.close().await;
    srv.stop().await;
}

/// Conversion d'un résultat de fil vers l'acquittement du modèle.
pub fn to_ack(op: &Op, r: &nb_proto::OpResult) -> OpAck {
    match &r.status {
        OpStatus::Accepted { server_seq, server_time_ms } => OpAck { id: op.id, server_time: Some(*server_time_ms), server_seq: Some(*server_seq), status: AckStatus::Accepted },
        OpStatus::Duplicate { server_seq, server_time_ms } => OpAck {
            id: op.id,
            server_time: Some(*server_time_ms),
            server_seq: Some(*server_seq),
            status: AckStatus::Duplicate { original_server_time: Some(*server_time_ms) },
        },
        OpStatus::Rejected { error, .. } => OpAck {
            id: op.id,
            server_time: None,
            server_seq: None,
            status: AckStatus::Rejected {
                error: if error.retryable { NakError::ServerDisconnect } else { NakError::ValidationError },
                retryable: error.retryable,
                retry_after_ms: error.retry_after_ms,
            },
        },
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn viewer_is_readonly_transient_and_presence() {
    let srv = start().await;
    let alice = srv.user("alice@example.com").await;
    let vic = srv.user("vic@example.com").await;
    let note = alice.create_note("Partagée").await;
    alice.share(note, "vic@example.com", "viewer").await;
    let mut a = alice.ws().await;
    let mut v = vic.ws().await;
    let (ra, _, _) = a.open(note, 0).await;
    let (rv, role, _) = v.open(note, 0).await;
    assert_eq!(role, nb_proto::Role::Viewer);

    // Un lecteur ne peut pas écrire : refus définitif note_readonly.
    let mut nv = note_for(rv);
    nv.append_page();
    let ops = nv.take_outgoing(10);
    v.send(Message::OpsPush { note_id: nb(note), batch_id: 1, ops: wire(&ops) }).await;
    let r = v.wait_for(|m| matches!(m, Message::OpsResult { .. })).await;
    let Message::OpsResult { results, .. } = r.body else { unreachable!() };
    assert!(matches!(&results[0].status, OpStatus::Rejected { error, .. } if error.code == ErrorCode::NoteReadonly && !error.retryable));

    // Ops transitoires relayées à l'autre abonné, jamais stockées.
    let mut na = note_for(ra);
    let t = na.make_transient(Payload::Presence(Box::default()), None);
    a.send(Message::OpsTransient { note_id: nb(note), ops: vec![WireOp::from_op(&t)] }).await;
    let got = v.wait_for(|m| matches!(m, Message::OpsTransient { .. })).await;
    let Message::OpsTransient { ops, .. } = got.body else { unreachable!() };
    assert_eq!(ops[0].id, t.id);

    // Présence : regroupée et diffusée avec le pair et son rôle.
    a.send(Message::PresenceSet { note_id: nb(note), state: nb_proto::PresenceState { cursor: Some((1.0, 2.0)), ..Default::default() } }).await;
    let p = v
        .wait_for(|m| matches!(m, Message::PresencePeers { peers, .. } if peers.iter().any(|p| p.replica_id == ra && p.state.cursor == Some((1.0, 2.0)))))
        .await;
    let Message::PresencePeers { peers, .. } = p.body else { unreachable!() };
    assert_eq!(peers.len(), 2);
    assert!(peers.iter().all(|p| !p.idle));

    // Fermeture : presence.left.
    a.send(Message::NoteClose { note_id: nb(note) }).await;
    v.wait_for(|m| matches!(m, Message::PresenceLeft { replica_id, .. } if *replica_id == ra)).await;

    // Retrait du partage : note.revoked.
    let (s, _) = alice.status(reqwest::Method::DELETE, &format!("/v1/notes/{note}/members/{}", vic.user_id), None).await;
    assert_eq!(s, 204);
    v.wait_for(|m| matches!(m, Message::NoteRevoked { reason: nb_proto::RevokeReason::AccessRemoved, .. })).await;
    a.close().await;
    v.close().await;
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn redelivery_after_10s_window_and_catch_up_via_rest() {
    let srv = start().await;
    let alice = srv.user("alice@example.com").await;
    let note = alice.create_note("Grosse").await;
    // REST hors ligne : un appareil pousse 5 200 ops par lots (§5.2 `POST /ops`).
    let r: serde_json::Value = alice.post(&format!("/v1/notes/{note}/replica"), json!({})).await;
    let replica = r["replica_id"].as_u64().unwrap() as u16;
    let mut n = note_for(replica);
    let page = n.append_page();
    let block = n.create_text_block(page, Point::new(0.0, 0.0));
    for i in 0..5_200 {
        n.insert_text(block, i, "a");
    }
    let all = n.take_outgoing(10_000);
    for (i, chunk) in all.chunks(1_000).enumerate() {
        let body = nb_proto::encode_value(&nb_proto::OpBatch { batch_id: i as u64, replica_id: replica, ops: wire(chunk) });
        let r = alice.req(reqwest::Method::POST, &format!("/v1/notes/{note}/ops")).header("content-type", "application/vnd.dowze-note.ops").body(body).send().await.unwrap();
        assert_eq!(r.status(), 200);
        let res: nb_proto::OpResults = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
        assert!(res.results.iter().all(|r| matches!(r.status, OpStatus::Accepted { .. })));
    }
    let head = all.len() as u64;

    // Un autre appareil très en retard : catch_up_via_rest.
    let bob = srv.user("bob@example.com").await;
    alice.share(note, "bob@example.com", "viewer").await;
    let mut b = bob.ws().await;
    let (_, _, h) = b.open(note, 0).await;
    assert_eq!(h, head);
    let e = b.wait_for(|m| matches!(m, Message::Error { .. })).await;
    assert!(matches!(e.body, Message::Error { error, .. } if error.code == ErrorCode::CatchUpViaRest));

    // Appareil un peu en retard : livraisons de rattrapage, fenêtre de 8 non accusées, puis renvoi
    // à l'identique après 10 s sans accusé.
    let mut c = bob.ws().await;
    c.open(note, head - 4_000).await;
    let mut ids = Vec::new();
    while let Some(e) = c.recv_timeout(Duration::from_secs(2)).await {
        if let Message::OpsDeliver { delivery_id, .. } = e.body {
            ids.push(delivery_id);
        }
    }
    assert_eq!(ids.len(), nb_proto::DELIVERY_WINDOW, "fenêtre de flux");
    let first = ids[0];
    let again = tokio::time::timeout(Duration::from_secs(15), c.wait_for(|m| matches!(m, Message::OpsDeliver { .. }))).await.expect("renvoi");
    let Message::OpsDeliver { delivery_id, from_seq, .. } = again.body else { unreachable!() };
    assert_eq!(delivery_id, first);
    assert_eq!(from_seq, head - 4_000 + 1);
    b.close().await;
    c.close().await;
    srv.stop().await;
}
