//! Instantanés, compaction, historique de versions et relecture audio ; synchronisation.

mod common;

use common::*;
use nb_model::codec;
use nb_model::prelude::*;
use nb_model::sync::AckOutcome;

fn timeline() -> (Note, EntityId) {
    let mut n = note(1);
    n.set_time(1_000);
    let p = n.append_page();
    let b = n.create_text_block(p, Point::default());
    n.set_time(2_000);
    n.insert_text(b, 0, "v1");
    n.set_time(3_000);
    n.insert_text(b, 2, " v2");
    n.set_time(4_000);
    n.delete_text(b, 0..2);
    (n, b)
}

#[test]
fn state_at_any_past_time() {
    let (n, b) = timeline();
    let at = |t| n.state_at(t).unwrap().text(b).map(|x| x.plain_text());
    assert_eq!(at(500), None);
    assert_eq!(at(1_000).as_deref(), Some(""));
    assert_eq!(at(2_500).as_deref(), Some("v1"));
    assert_eq!(at(3_000).as_deref(), Some("v1 v2"));
    assert_eq!(at(9_999).as_deref(), Some(" v2"));
    assert_eq!(n.history_times(), vec![1_000, 2_000, 3_000, 4_000]);
}

#[test]
fn compaction_preserves_state_and_later_history() {
    let (mut n, b) = timeline();
    let before = n.state().clone();
    assert_eq!(n.compact(3_000).unwrap(), 3);
    assert_eq!(n.state(), &before);
    assert_eq!(n.log().len(), 2);
    assert_eq!(n.history_start(), 2_000);
    assert!(n.state_at(1_500).is_err());
    assert_eq!(n.state_at(2_000).unwrap().text(b).unwrap().plain_text(), "v1");
    assert_eq!(n.state_at(3_500).unwrap().text(b).unwrap().plain_text(), "v1 v2");
    // Un pair en retard au-delà de la base doit repartir d'un instantané.
    assert!(n.ops_since(&VersionVector::new()).is_err());
    // Le pair repart de l'instantané, puis ne reçoit plus que les ops manquantes.
    let mut peer = Note::from_snapshot(SiteId(2), &n.snapshot_bytes(), []).unwrap();
    n.insert_text(b, 0, ">");
    let missing: Vec<Op> = n.ops_since(peer.version()).unwrap().into_iter().cloned().collect();
    assert_eq!(missing.len(), 1);
    peer.receive_all(missing);
    assert_eq!(peer.state(), n.state());
    let fresh = peer;
    assert_eq!(fresh.state(), n.state());
}

#[test]
fn snapshot_reload_with_tail_and_pending() {
    let mut a = note(1);
    let p = a.append_page();
    let b = a.create_text_block(p, Point::default());
    a.insert_text(b, 0, "hello");
    // Une op distante en attente (sa dépendance manque) est conservée dans l'instantané.
    let mut c = note(3);
    pull(&mut c, &a);
    c.insert_text(b, 5, " world");
    let c_op1 = c.log().iter().last().unwrap().clone();
    c.insert_text(b, 11, "!");
    let c_op2 = c.log().iter().last().unwrap().clone();
    a.receive(c_op2.clone());
    assert_eq!(a.pending_len(), 1);
    let bytes = a.snapshot_bytes();
    let snap = Snapshot::decode(&bytes).unwrap();
    assert_eq!(snap.pending.len(), 1);
    // Rechargement + queue (contient un doublon et l'op manquante).
    let tail = vec![a.log().iter().last().unwrap().clone(), c_op1];
    let r = Note::from_snapshot(SiteId(1), &bytes, tail).unwrap();
    assert_eq!(r.pending_len(), 0);
    assert_eq!(text(&r, b), "hello world!");
    // L'horloge de Lamport repart au-dessus de tout ce qui est connu.
    let mut r = r;
    let id = r.insert_text(b, 0, ">").unwrap();
    assert!(id.counter > c_op2.id.counter);
}

#[test]
fn audio_replay_state() {
    let mut n = note(1);
    let p = n.append_page();
    let mut inks = Vec::new();
    for t in [0i64, 1_000, 2_000, 3_000] {
        n.set_audio_time(Some(t));
        inks.push(n.create_ink(p, Point::new(t as f32, 0.0), InkProps::default()));
    }
    n.set_audio_time(None);
    n.create_ink(p, Point::default(), InkProps::default()); // hors enregistrement
    let s = n.state_at_audio_time(1_500).unwrap();
    assert_eq!(s.entities_on_page(p).len(), 3); // t=0, t=1000 et l'encre hors enregistrement
    assert_eq!(n.state().entities_on_page_at_audio_time(p, 1_500).len(), 3);
    assert_eq!(n.state().entities_on_page_at_audio_time(p, 5_000).len(), 5);
}

#[test]
fn outbox_ack_sets_server_time_and_sync_since_vector() {
    let mut a = note(1);
    let p = a.append_page();
    a.create_ink(p, Point::default(), InkProps::default());
    let batch = a.take_outgoing(10);
    assert_eq!(batch.len(), 2);
    let out = a.on_ack(&OpAck { id: batch[0].id, server_time: Some(77), server_seq: Some(1), status: AckStatus::Accepted });
    assert_eq!(out, AckOutcome::Confirmed { server_time: Some(77), server_seq: Some(1) });
    assert_eq!(a.log().get(batch[0].id).unwrap().server_time, Some(77));
    assert_eq!(a.history_times()[0], 77);
    // Vecteurs de version : B ne reçoit que ce qui lui manque.
    let mut b = note(2);
    pull(&mut b, &a);
    a.create_ink(p, Point::default(), InkProps::default());
    let missing = a.ops_since(b.version()).unwrap();
    assert_eq!(missing.len(), 1);
    let bytes = codec::encode_ops(missing);
    b.receive_all(codec::decode_ops(&bytes).unwrap());
    assert_eq!(a.state(), b.state());
    assert!(b.version().dominates(a.version()) && a.version().dominates(b.version()));
}

#[test]
fn version_sessions_idle_cap_and_mass_delete() {
    use nb_model::note::SessionRules;
    let mut n = note(1);
    let min = 60_000;
    n.set_time(0);
    let p = n.append_page();
    let b = n.create_text_block(p, Point::default());
    n.set_time(min);
    n.insert_text(b, 0, "un texte assez long");
    // Pause de 11 min → nouvelle version.
    n.set_time(12 * min);
    n.insert_text(b, 0, ">");
    // Édition continue pendant plus de 30 min (une op toutes les 5 min) → coupure au plafond.
    for k in 1..=8 {
        n.set_time(12 * min + k * 5 * min);
        n.insert_text(b, 0, "+");
    }
    // Effacement de tout le texte : coupure juste avant, même sans pause.
    let len = n.state().text(b).unwrap().len();
    n.set_time(52 * min + 1_000);
    n.delete_text(b, 0..len);
    let sessions = n.history_sessions(&SessionRules::default()).unwrap();
    let shape: Vec<(i64, usize)> = sessions.iter().map(|s| (s.start / min, s.op_count)).collect();
    assert_eq!(shape, vec![(0, 3), (12, 7), (47, 2), (52, 1)]);
    // Contenu d'une version : état juste après sa dernière op.
    let v1 = n.state_through(sessions[0].last_op).unwrap();
    assert_eq!(v1.text(b).unwrap().plain_text(), "un texte assez long");
    assert_eq!(sessions[3].sites, vec![SiteId(1)]);
}

#[test]
fn rejected_op_is_neutralized_and_reverted_locally() {
    let mut a = note(1);
    let p = a.append_page();
    let ink = a.create_ink(p, Point::default(), InkProps::default());
    let batch = a.take_outgoing(10);
    for op in &batch {
        a.on_ack(&OpAck { id: op.id, server_time: Some(5), server_seq: None, status: AckStatus::Accepted });
    }
    let bad = a.commit(Payload::ModifyInks { inks: vec![ink], placement: Default::default(), patch: InkPatch { color: Some(Color::rgb(9, 9, 9)), ..Default::default() }.into() });
    let follow = a.create_ink(p, Point::default(), InkProps::default());
    a.take_outgoing(10);
    let out = a.on_ack(&OpAck {
        id: bad,
        server_time: None,
        server_seq: None,
        status: AckStatus::Rejected { error: NakError::ValidationError, retryable: false, retry_after_ms: None },
    });
    assert_eq!(out, AckOutcome::Failed(NakError::ValidationError));
    assert_eq!(a.state().ink(ink).unwrap().state.color.value, Color::BLACK);
    assert!(a.state().live_entity(follow).is_some());
    assert!(a.rejected_ops().contains(&bad));
    let mut b = note(2);
    pull(&mut b, &a);
    // Le pair reçoit l'op neutralisée : la suite des rangs reste continue.
    assert_eq!(b.log().get(bad).unwrap().payload, Payload::Neutralized);
    assert_eq!(b.pending_len(), 0);
    assert_eq!(b.state(), a.state());
}
