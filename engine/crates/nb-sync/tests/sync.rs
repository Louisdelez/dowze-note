//! Client de synchronisation contre un serveur de test qui applique les règles de
//! `api-serveur.md` §5.5.

mod common;

use common::*;
use nb_model::ids::{SiteId, Uuid};
use nb_model::prelude::*;
use nb_proto::*;
use nb_store::{OpReceipt, Store, UploadState};
use nb_sync::{Output, SyncClient, SyncConfig, SyncEvent};

const NOTE: Uuid = Uuid(0x5EED);

fn text(n: &Note) -> String {
    let s = n.state();
    s.live_entities().filter_map(|e| s.text(e.id)).map(|t| t.plain_text()).collect()
}

fn setup(n: usize) -> Net {
    let mut net = Net::new(n, NOTE);
    for i in 0..n {
        net.connect(i);
    }
    net
}

fn block(net: &Net, i: usize) -> EntityId {
    let s = net.devices[i].note.as_ref().unwrap().state();
    s.live_entities().find(|e| s.text(e.id).is_some()).unwrap().id
}

#[test]
fn push_ack_and_peer_delivery_converge() {
    let mut net = setup(2);
    net.commit(0, |n| {
        let p = n.append_page();
        n.create_text_block(p, Point::default());
    });
    let b = block(&net, 1);
    net.commit(0, |n| {
        n.insert_text(b, 0, "Bonjour");
    });
    net.commit(1, |n| {
        n.insert_text(b, 7, " !");
    });
    let (a, c) = (&net.devices[0], &net.devices[1]);
    assert!(a.store.pending_ops(NOTE).unwrap().is_empty());
    assert!(c.store.pending_ops(NOTE).unwrap().is_empty());
    assert_eq!(text(a.note.as_ref().unwrap()), "Bonjour !");
    assert_eq!(a.note.as_ref().unwrap().state(), c.note.as_ref().unwrap().state());
    assert_eq!(a.note.as_ref().unwrap().state(), &net.server_state(NOTE));
    // Tout `server_seq` est connu, sans trou, des deux côtés.
    let head = net.server.notes[&NOTE].log.len() as u64;
    assert_eq!(a.client.known_seq(NOTE), head);
    assert_eq!(c.client.known_seq(NOTE), head);
    // Les ops reçues ont leur horodatage serveur.
    assert!(c.store.ops_after(NOTE, 0).unwrap().iter().all(|s| s.op.server_time.is_some()));
    // Les acquittements ont vidé la file mémoire de la note.
    assert!(a.note.as_ref().unwrap().clone().take_outgoing(10).is_empty());
}

#[test]
fn delivery_is_acknowledged_only_after_durable_write() {
    let mut net = setup(2);
    net.commit(0, |n| {
        n.append_page();
    });
    let (conn, note, up_to) = *net.server.received_acks.last().expect("accusé de livraison");
    assert_eq!((conn, note), (1, NOTE));
    // L'accusé porte sur des ops déjà présentes dans le stockage du destinataire.
    let stored = net.devices[1].store.ops_after(NOTE, 0).unwrap();
    assert!(stored.iter().any(|s| s.server_seq == Some(up_to)));
    // Dans les sorties du client, l'événement (écriture faite) précède l'envoi de l'accusé.
    let mut d = Device::new(5, NOTE);
    let hello = d.client.on_connected(0);
    let _ = d.process(hello);
    let welcome = encode(&Envelope { msg_id: 1, reply_to: None, body: Message::Welcome { session_id: Uuid(1), heartbeat_ms: 25_000, max_frame_bytes: 1 << 20, server_time_ms: 0 } });
    d.client.on_frame(&welcome, 0, &mut d.store).unwrap();
    let mut src = Note::new(NoteHeader::default(), SiteId(3));
    src.append_page();
    let op = src.take_outgoing(1).remove(0);
    let deliver = encode(&Envelope {
        msg_id: 2,
        reply_to: None,
        body: Message::OpsDeliver { note_id: NOTE, delivery_id: 9, from_seq: 1, to_seq: 1, ops: vec![DeliveredOp { server_seq: 1, server_time_ms: 5, op: WireOp::from_op(&op) }] },
    });
    let outs = d.client.on_frame(&deliver, 0, &mut d.store).unwrap();
    assert!(matches!(outs[0], Output::Event(SyncEvent::RemoteOps { .. })));
    assert!(matches!(outs[1], Output::Send(_)));
    assert_eq!(d.store.ops_after(NOTE, 0).unwrap().len(), 1);
    // Livraison renvoyée (même identifiant) : idempotente.
    let again = d.client.on_frame(&deliver, 0, &mut d.store).unwrap();
    assert!(again.iter().any(|o| matches!(o, Output::Send(_))));
    assert_eq!(d.store.ops_after(NOTE, 0).unwrap().len(), 1);
}

#[test]
fn lost_results_then_reconnect_yields_duplicates_not_double_ops() {
    let mut net = setup(1);
    net.commit(0, |n| {
        n.append_page();
    });
    net.server.drop_results = true;
    net.commit(0, |n| {
        n.append_page();
    });
    assert_eq!(net.devices[0].store.pending_ops(NOTE).unwrap().len(), 1);
    net.disconnect(0);
    net.server.drop_results = false;
    net.connect(0);
    assert!(net.devices[0].store.pending_ops(NOTE).unwrap().is_empty());
    assert_eq!(net.server.notes[&NOTE].log.len(), 2, "pas de double op côté serveur");
    assert_eq!(net.devices[0].note.as_ref().unwrap().state(), &net.server_state(NOTE));
}

#[test]
fn permanent_rejection_neutralizes_without_blocking_followers() {
    let mut net = setup(2);
    net.commit(0, |n| {
        n.append_page();
    });
    let bad = OpId::new(SiteId(net.devices[0].client.replica(NOTE).unwrap()), 0);
    let _ = bad;
    // On refuse la prochaine op du site 1.
    let next = {
        let n = net.devices[0].note.as_ref().unwrap();
        OpId::new(n.site(), n.version().max_counter() + 1)
    };
    net.server.reject.insert(next);
    net.commit(0, |n| {
        n.append_page();
    });
    net.commit(0, |n| {
        n.append_page();
    });
    let a = &net.devices[0];
    assert!(a.store.pending_ops(NOTE).unwrap().is_empty(), "ni bloquée ni en file");
    assert!(a.events.iter().any(|e| matches!(e, SyncEvent::Acks { acks, .. } if acks.iter().any(|x| matches!(x.status, nb_model::sync::AckStatus::Rejected { retryable: false, .. })))));
    let neutral = a.store.ops_after(NOTE, 0).unwrap().into_iter().find(|s| s.op.id == next).unwrap();
    assert_eq!(neutral.op.payload, Payload::Neutralized);
    assert_eq!(a.note.as_ref().unwrap().state().page_count(), 2);
    assert_eq!(a.note.as_ref().unwrap().state(), net.devices[1].note.as_ref().unwrap().state());
    assert_eq!(a.note.as_ref().unwrap().state(), &net.server_state(NOTE));
}

#[test]
fn retryable_rejection_waits_then_resends() {
    let mut net = setup(1);
    net.commit(0, |n| {
        n.append_page();
    });
    let next = {
        let n = net.devices[0].note.as_ref().unwrap();
        OpId::new(n.site(), n.version().max_counter() + 1)
    };
    net.server.retry_once.insert(next, Some(5_000));
    net.commit(0, |n| {
        n.append_page();
    });
    assert_eq!(net.devices[0].store.pending_ops(NOTE).unwrap().len(), 1);
    net.tick(0, 3_000);
    assert_eq!(net.devices[0].store.pending_ops(NOTE).unwrap().len(), 1, "pas avant retry_after_ms");
    net.tick(0, 7_000);
    assert!(net.devices[0].store.pending_ops(NOTE).unwrap().is_empty());
    assert_eq!(net.server.notes[&NOTE].log.len(), 2);
}

#[test]
fn out_of_order_resends_from_expected_seq() {
    let mut net = setup(1);
    net.commit(0, |n| {
        n.append_page();
    });
    // Le client croit l'op 2 envoyée alors que le serveur ne l'a jamais reçue.
    let d = &mut net.devices[0];
    let lost = {
        let n = d.note.as_mut().unwrap();
        n.append_page();
        n.take_outgoing(usize::MAX).remove(0)
    };
    d.store.append_ops(NOTE, std::slice::from_ref(&lost), nb_store::UploadState::Pending).unwrap();
    d.store.mark_uploaded(NOTE, &[OpReceipt { id: lost.id, server_seq: None, server_time: None }]).unwrap();
    net.commit(0, |n| {
        n.append_page();
    });
    // Rejet out_of_order (expected_seq = 2), puis renvoi depuis le rang 2.
    net.tick(0, 2_000);
    assert_eq!(net.server.notes[&NOTE].log.len(), 3);
    assert!(net.devices[0].store.pending_ops(NOTE).unwrap().is_empty());
    assert_eq!(net.devices[0].note.as_ref().unwrap().state(), &net.server_state(NOTE));
}

#[test]
fn reconnect_with_known_seq_receives_only_missing_ops() {
    let mut net = setup(2);
    net.commit(0, |n| {
        n.append_page();
    });
    net.disconnect(1);
    for _ in 0..3 {
        net.commit(0, |n| {
            n.append_page();
        });
    }
    let before = net.devices[1].store.ops_after(NOTE, 0).unwrap().len();
    assert_eq!(net.devices[1].client.known_seq(NOTE), 1);
    net.connect(1);
    let after = net.devices[1].store.ops_after(NOTE, 0).unwrap().len();
    assert_eq!(after - before, 3);
    assert_eq!(net.devices[1].note.as_ref().unwrap().state().page_count(), 4);
    // Le curseur est persisté : un client neuf sur le même stockage repart de là.
    let mut fresh = SyncClient::new(SyncConfig::new(Uuid(1001), "t", "j"));
    fresh.open_note(NOTE, &net.devices[1].store).unwrap();
    assert_eq!(fresh.known_seq(NOTE), 4);
    assert_eq!(fresh.replica(NOTE), net.devices[1].client.replica(NOTE));
}

#[test]
fn large_gap_catches_up_via_rest() {
    let mut net = setup(2);
    net.server.catch_up_threshold = 2;
    net.disconnect(1);
    for _ in 0..5 {
        net.commit(0, |n| {
            n.append_page();
        });
    }
    net.connect(1);
    let ev = net.devices[1].events.iter().find_map(|e| match e {
        SyncEvent::CatchUpViaRest { note, known_seq } => Some((*note, *known_seq)),
        _ => None,
    });
    let (note, known) = ev.expect("rattrapage REST demandé");
    let chunk = net.server.log_chunk(note, known);
    let d = &mut net.devices[1];
    let out = d.client.apply_log_chunk(&chunk, &mut d.store).unwrap();
    let frames = d.process(out);
    net.server.catch_up_threshold = u64::MAX;
    net.deliver(1, frames);
    assert_eq!(net.devices[1].client.known_seq(NOTE), 5);
    assert_eq!(net.devices[1].note.as_ref().unwrap().state(), &net.server_state(NOTE));
}

#[test]
fn rest_catch_up_from_server_snapshot_after_log_pruning() {
    let mut net = setup(2);
    net.disconnect(1);
    // Le second appareil a des ops locales jamais envoyées.
    net.devices[1].commit(|n| {
        n.append_page();
    });
    for _ in 0..5 {
        net.commit(0, |n| {
            n.append_page();
        });
    }
    // Le serveur a supprimé les ops 1..=3 : le morceau porte l'instantané à 3, puis 4..=5.
    let log: Vec<Op> = net.server.notes[&NOTE].log.iter().map(|d| d.to_op().unwrap()).collect();
    let mut base = Note::new(NoteHeader::default(), SiteId(9999));
    base.receive_all(log[..3].iter().cloned());
    let mut chunk = net.server.log_chunk(NOTE, 3);
    chunk.from_seq = 4;
    chunk.snapshot = Some(nb_proto::LogSnapshot { up_to_seq: 3, bytes: base.snapshot_bytes() });
    let d = &mut net.devices[1];
    let out = d.client.apply_log_chunk(&chunk, &mut d.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Event(SyncEvent::SnapshotLoaded { up_to_seq: 3, .. }))), "{out:?}");
    d.process(out);
    assert_eq!(d.client.known_seq(NOTE), 5);
    // Reconnexion : l'op locale part, tout converge.
    net.connect(1);

    let server = net.server_state(NOTE);
    assert_eq!(net.devices[0].note.as_ref().unwrap().state(), &server);
    assert_eq!(net.devices[1].note.as_ref().unwrap().state(), &server);
    assert_eq!(server.page_count(), 5 + 1);

    // Un instantané qui ne couvre pas l'instantané local est refusé.
    let d = &mut net.devices[1];
    let local = d.note.as_ref().unwrap();
    d.store.put_snapshot(NOTE, &nb_store::SnapshotRecord { covered: 1, created_at: 0, bytes: local.snapshot_bytes() }, 2).unwrap();
    let mut chunk = net.server.log_chunk(NOTE, 0);
    chunk.snapshot = Some(nb_proto::LogSnapshot { up_to_seq: 99, bytes: base.snapshot_bytes() });
    let out = d.client.apply_log_chunk(&chunk, &mut d.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Event(SyncEvent::Error(_)))));
}

#[test]
fn provisional_site_ops_are_resited_on_first_open() {
    let mut net = setup(2);
    net.commit(0, |n| {
        let p = n.append_page();
        n.create_text_block(p, Point::new(1.0, 1.0));
    });
    let block_a = net.devices[0].note.as_ref().unwrap().state().live_entities().next().unwrap().id;
    net.disconnect(1);
    // Nouvel appareil : la note est éditée hors ligne sous un site provisoire qui coïncide avec
    // le réplica de l'appareil 0 (pire cas : mêmes identifiants possibles).
    let mut fresh = Device::new(7, NOTE);
    let site0 = SiteId(net.devices[0].client.replica(NOTE).unwrap());
    let mut local = Note::new(NoteHeader::default(), site0);
    let p = local.append_page();
    let b = local.create_text_block(p, Point::new(5.0, 5.0));
    local.insert_text(b, 0, "hors ligne");
    let provisional = local.take_outgoing(usize::MAX);
    fresh.store.append_ops(NOTE, &provisional, nb_store::UploadState::Pending).unwrap();
    net.devices.push(fresh);
    let i = net.devices.len() - 1;
    net.connect(i);
    let d = &net.devices[i];
    let replica = d.client.replica(NOTE).unwrap();
    assert_ne!(replica, site0.0);
    assert!(d.store.pending_ops(NOTE).unwrap().is_empty(), "ops réécrites puis envoyées");
    assert!(d.events.iter().any(|e| matches!(e, SyncEvent::Resited { count: 3, .. })), "{:?}", d.events);
    let server = net.server_state(NOTE);
    assert_eq!(d.note.as_ref().unwrap().state(), &server);
    assert_eq!(net.devices[0].note.as_ref().unwrap().state(), &server);
    // Les deux blocs existent : aucune collision d'identifiants.
    let texts: Vec<String> = server.live_entities().filter_map(|e| server.text(e.id)).map(|t| t.plain_text()).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts.contains(&"hors ligne".to_string()));
    assert!(server.live_entity(block_a).is_some());
}

/// Ancienne panne : un appareil sans réplica édite sous un site qui est le réplica d'un autre
/// appareil (l'ancien allocateur prenait 1, 2…), donc avec les **mêmes identifiants**. S'il
/// intégrait des ops distantes avant de réécrire les siennes (rattrapage REST avant l'ouverture),
/// `append_ops` ignorait l'op distante (identifiant déjà présent) et l'accusé marquait l'op
/// locale comme envoyée : les deux éditions étaient perdues. Désormais les ops distantes sont
/// différées tant que le réplica n'est pas attribué, puis tout converge.
#[test]
fn provisional_ids_never_swallow_remote_ops() {
    let mut net = setup(1);
    net.commit(0, |n| {
        let p = n.append_page();
        let b = n.create_text_block(p, Point::new(1.0, 1.0));
        n.insert_text(b, 0, "distant");
    });
    let site_x = SiteId(net.devices[0].client.replica(NOTE).unwrap());
    let mut y = Device::new(5, NOTE);
    let mut local = Note::new(NoteHeader::default(), site_x);
    let p = local.append_page();
    let b = local.create_text_block(p, Point::new(9.0, 9.0));
    local.insert_text(b, 0, "local");
    let mine = local.take_outgoing(usize::MAX);
    y.store.append_ops(NOTE, &mine, UploadState::Pending).unwrap();
    let chunk = net.server.log_chunk(NOTE, 0);
    // Mêmes identifiants des deux côtés : c'est la collision.
    assert!(chunk.ops.iter().all(|d| mine.iter().any(|m| m.id == d.op.id)));
    // Ce que faisait l'ancien code : l'op distante est avalée par l'op locale de même identifiant.
    let mut old = y.store.clone();
    let remote: Vec<Op> = chunk.ops.iter().map(|d| d.to_op().unwrap()).collect();
    assert_eq!(old.append_ops(NOTE, &remote, UploadState::Uploaded).unwrap(), 0, "ancien comportement : ops distantes perdues");

    // Nouveau : rattrapage différé tant que le réplica n'est pas attribué.
    let out = y.client.apply_log_chunk(&chunk, &mut y.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Event(SyncEvent::Error(_)))));
    assert_eq!(y.client.known_seq(NOTE), 0);
    assert_eq!(y.store.pending_ops(NOTE).unwrap().len(), mine.len(), "ops locales intactes et toujours à envoyer");
    // Connexion : réplica attribué, ops locales réécrites, ops distantes reçues.
    net.devices.push(y);
    let i = net.devices.len() - 1;
    net.connect(i);
    let server = net.server_state(NOTE);
    let texts: Vec<String> = server.live_entities().filter_map(|e| server.text(e.id)).map(|t| t.plain_text()).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts.contains(&"distant".to_string()) && texts.contains(&"local".to_string()));
    assert_eq!(net.devices[i].note.as_ref().unwrap().state(), &server);
    net.tick(0, 5_000);
    assert_eq!(net.devices[0].note.as_ref().unwrap().state(), &server);
}

/// Une op livrée sous un site provisoire (jamais émise par un client conforme) est refusée.
#[test]
fn delivered_provisional_site_is_refused() {
    let mut net = setup(1);
    let d = &mut net.devices[0];
    let mut bogus = Note::new(NoteHeader::default(), SiteId::provisional(3));
    bogus.append_page();
    let op = bogus.take_outgoing(1).remove(0);
    let frame = encode(&Envelope {
        msg_id: 99,
        reply_to: None,
        body: Message::OpsDeliver { note_id: NOTE, delivery_id: 1, from_seq: 1, to_seq: 1, ops: vec![DeliveredOp { server_seq: 1, server_time_ms: 1, op: WireOp::from_op(&op) }] },
    });
    let out = d.client.on_frame(&frame, d.now, &mut d.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Event(SyncEvent::Error(m)) if m.contains("provisoire"))));
    assert!(d.store.ops_after(NOTE, 0).unwrap().iter().all(|s| !s.op.id.site.is_provisional()));
}

/// Une note que l'application n'a pas ouverte (copie, import) mais qui a des ops en attente est
/// envoyée en arrière-plan, puis désabonnée.
#[test]
fn notes_not_open_are_sent_in_background() {
    const COPY: Uuid = Uuid(0xC0B1);
    let mut net = setup(1);
    // Journal copié d'une autre note : ops de plusieurs sites, jamais envoyées pour cette note.
    // Pire cas : le texte vient du site 1, qui sera aussi le réplica attribué pour la copie, et
    // dépend du bloc créé par le site 4 (une réécriture partielle casserait l'ordre causal).
    let mut a = Note::new(NoteHeader::default(), SiteId(4));
    let p = a.append_page();
    let b = a.create_text_block(p, Point::new(1.0, 1.0));
    let mut other = Note::new(NoteHeader::default(), SiteId(1));
    other.receive_all(a.take_outgoing(usize::MAX).into_iter().inspect(|o| {
        net.devices[0].store.append_ops(COPY, std::slice::from_ref(o), UploadState::Pending).unwrap();
    }));
    other.insert_text(b, 0, "copie");
    let late = other.take_outgoing(usize::MAX);
    net.devices[0].store.append_ops(COPY, &late, UploadState::Pending).unwrap();
    // Recherche périodique : abonnement d'arrière-plan, envoi, désabonnement.
    net.tick(0, 1_500);
    let d = &net.devices[0];
    assert!(d.store.pending_ops(COPY).unwrap().is_empty(), "tout envoyé");
    assert!(d.client.background_notes().is_empty(), "désabonnée une fois vide");
    assert!(d.events.iter().any(|e| matches!(e, SyncEvent::Resited { note, .. } if *note == COPY)));
    // Le serveur reconstruit la copie complète, sous le seul réplica de l'appareil.
    let st = net.server_state(COPY);
    let texts: Vec<String> = st.live_entities().filter_map(|e| st.text(e.id)).map(|t| t.plain_text()).collect();
    assert_eq!(texts, vec!["copie".to_string()]);
    let sites: std::collections::BTreeSet<u16> = net.server.notes[&COPY].log.iter().map(|o| o.op.id.site.0).collect();
    assert_eq!(sites.len(), 1, "un seul réplica : {sites:?}");
    assert!(!sites.contains(&4));
}

/// Une note créée localement n'est ouverte côté serveur qu'après l'application de sa
/// `note.create` (sinon `NotFound`), quel que soit l'ordre des appels de l'application.
#[test]
fn note_open_waits_for_its_creation() {
    let mut d = Device::new(0, NOTE);
    let create = LibraryMutation {
        mutation_id: Uuid(77),
        issued_at_ms: 1,
        kind: MutationKind::NoteCreate { note_id: NOTE, workspace_id: PRIVATE_WS, folder_id: None, title: "n".into(), created_at_ms: 1 },
    };
    assert!(d.client.enqueue_mutation(create, 0, &mut d.store).unwrap().is_empty(), "hors ligne : en file");
    assert!(d.client.open_note(NOTE, &d.store).unwrap().is_empty());
    let frame = |m: Message| encode(&Envelope { msg_id: 1, reply_to: None, body: m });
    let bodies = |out: &[Output]| -> Vec<Message> {
        out.iter().filter_map(|o| match o {
            Output::Send(b) => Some(decode(b).unwrap().body),
            _ => None,
        }).collect()
    };
    let _ = d.client.on_connected(0);
    let out = d.client.on_frame(&frame(Message::Welcome { session_id: Uuid(1), heartbeat_ms: 25_000, max_frame_bytes: 1 << 20, server_time_ms: 0 }), 0, &mut d.store).unwrap();
    assert!(!bodies(&out).iter().any(|m| matches!(m, Message::NoteOpen { .. })), "pas d'ouverture avant la création");
    let delta = Message::LibraryDelta { from_seq: 1, to_seq: 1, upserts: vec![LibraryItem::Workspace { workspace_id: PRIVATE_WS, private: true, name: "P".into() }], removals: vec![] };
    let out = d.client.on_frame(&frame(delta), 0, &mut d.store).unwrap();
    let sent = bodies(&out);
    assert!(sent.iter().any(|m| matches!(m, Message::LibraryMutate { .. })), "{sent:?}");
    assert!(!sent.iter().any(|m| matches!(m, Message::NoteOpen { .. })));
    let res = Message::LibraryMutateResult { results: vec![MutationResult { mutation_id: Uuid(77), status: MutationStatus::Applied }], seq: 2 };
    let out = d.client.on_frame(&frame(res), 0, &mut d.store).unwrap();
    assert!(bodies(&out).iter().any(|m| matches!(m, Message::NoteOpen { note_id, .. } if *note_id == NOTE)), "ouverture après la création");
    // Erreur propre à une note : signalée avec sa note (l'application l'efface à la réussite).
    let err = Message::Error { error: WireError { code: ErrorCode::NotFound, retryable: false, retry_after_ms: None }, note_id: Some(NOTE) };
    let out = d.client.on_frame(&frame(err), 0, &mut d.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Event(SyncEvent::NoteError { note, code: ErrorCode::NotFound }) if *note == NOTE)));
}

/// `notify` et `entitlements.changed` sont transmis à l'application (aucun n'est perdu).
#[test]
fn server_notify_and_entitlements_pass_through() {
    let mut net = setup(1);
    let d = &mut net.devices[0];
    let frame = |m: Message| encode(&Envelope { msg_id: 9, reply_to: None, body: m });
    let n = r#"{"type":"calendar_changed","seq":3}"#;
    let out = d.client.on_frame(&frame(Message::Notify { json: n.into() }), d.now, &mut d.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Event(SyncEvent::Notify { json }) if json == n)));
    let e = r#"{"plan":"study"}"#;
    let out = d.client.on_frame(&frame(Message::EntitlementsChanged { json: e.into() }), d.now, &mut d.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Event(SyncEvent::EntitlementsChanged { json }) if json == e)));
}

#[test]
fn transient_ops_and_presence() {
    let mut net = setup(2);
    net.commit(0, |n| {
        n.append_page();
    });
    let op = {
        let n = net.devices[0].note.as_mut().unwrap();
        n.make_transient(Payload::Presence(PresenceInfo::default().into()), None)
    };
    let d = &mut net.devices[0];
    let out = d.client.send_transient(NOTE, &[op]);
    let frames = d.process(out);
    net.deliver(0, frames);
    assert!(net.devices[1].events.iter().any(|e| matches!(e, SyncEvent::Transient { ops, .. } if ops.len() == 1)));
    assert!(net.devices[1].store.ops_after(NOTE, 0).unwrap().iter().all(|s| !s.op.is_transient()), "jamais stockées");
    // Présence : au plus une trame par 100 ms, la dernière valeur gagne.
    let d = &mut net.devices[0];
    let s = |x: f32| PresenceState { cursor: Some((x, 0.0)), ..Default::default() };
    let mut frames = Vec::new();
    let now = d.now;
    for i in 0..5 {
        let o = d.client.set_presence(NOTE, s(i as f32), now + i);
        frames.extend(d.process(o));
    }
    assert_eq!(frames.len(), 1);
    net.deliver(0, frames);
    net.tick(0, now + 150);
    let last = net.devices[1].events.iter().rev().find_map(|e| match e {
        SyncEvent::Peers { peers, .. } => peers[0].state.cursor,
        _ => None,
    });
    assert_eq!(last, Some((4.0, 0.0)));
}

#[test]
fn library_mutations_are_idempotent_and_retried() {
    let mut net = setup(1);
    let m = |id: u128, fav: bool| LibraryMutation { mutation_id: Uuid(id), issued_at_ms: id as i64, kind: MutationKind::NoteFavorite { note_id: NOTE, favorite: fav } };
    net.server.reject_mutation.insert(Uuid(2));
    net.server.retry_mutation_once.insert(Uuid(3));
    net.server.mutations.insert(Uuid(4)); // déjà appliquée (rejeu)
    // Hors ligne : mise en file.
    net.disconnect(0);
    let d = &mut net.devices[0];
    for (id, fav) in [(1, true), (2, true), (3, false), (4, true)] {
        let out = d.client.enqueue_mutation(m(id, fav), d.now, &mut d.store).unwrap();
        assert!(out.is_empty());
    }
    assert_eq!(d.store.pending_mutations().unwrap().len(), 4);
    net.connect(0);
    let d = &net.devices[0];
    let left: Vec<u128> = d.store.pending_mutations().unwrap().iter().map(|m| m.key.0).collect();
    assert_eq!(left, vec![3], "appliquée, déjà appliquée et refusée retirées ; réessayable gardée");
    assert!(d.events.iter().any(|e| matches!(e, SyncEvent::MutationRejected { mutation, .. } if *mutation == Uuid(2))));
    net.tick(0, 2_000);
    assert_eq!(net.devices[0].store.pending_mutations().unwrap().len(), 1, "pas avant le délai");
    net.tick(0, 4_000);
    assert!(net.devices[0].store.pending_mutations().unwrap().is_empty());
}

#[test]
fn heartbeat_timeout_and_reconnect_backoff() {
    let mut d = Device::new(0, NOTE);
    let _ = d.client.on_connected(0);
    let welcome = encode(&Envelope { msg_id: 1, reply_to: None, body: Message::Welcome { session_id: Uuid(1), heartbeat_ms: 25_000, max_frame_bytes: 1 << 20, server_time_ms: 0 } });
    d.client.on_frame(&welcome, 0, &mut d.store).unwrap();
    let out = d.client.tick(25_000, &mut d.store).unwrap();
    assert!(out.iter().any(|o| matches!(o, Output::Send(b) if decode(b).unwrap().body == Message::Ping)));
    let out = d.client.tick(80_000, &mut d.store).unwrap();
    assert!(out.contains(&Output::Close), "trois battements manqués");
    // Reconnexion : 0,5 s → 30 s, ±20 %.
    let mut delays = Vec::new();
    let mut now = 80_000;
    delays.push(d.client.reconnect_at().unwrap() - now);
    for _ in 0..10 {
        now += 1;
        let _ = d.client.on_connected(now);
        d.client.on_disconnected(now);
        delays.push(d.client.reconnect_at().unwrap() - now);
    }
    assert!((400..=600).contains(&delays[0]), "{delays:?}");
    assert!(delays.iter().all(|d| *d <= 36_000));
    assert!((24_000..=36_000).contains(delays.last().unwrap()));
    // Arrêt progressif : reprise à l'instant indiqué avec le jeton.
    let _ = d.client.on_connected(now);
    let bye = encode(&Envelope { msg_id: 2, reply_to: None, body: Message::Goodbye { reason: GoodbyeReason::Draining, resume_token: Some("r1".into()), reconnect_after_ms: Some(100) } });
    d.client.on_frame(&bye, now, &mut d.store).unwrap();
    assert_eq!(d.client.reconnect_at(), Some(now + 100));
    let hello = d.client.on_connected(now + 100);
    let Output::Send(b) = &hello[0] else { panic!() };
    assert!(matches!(decode(b).unwrap().body, Message::Hello { resume_token: Some(ref t), .. } if t == "r1"));
    // Jeton expiré : plus de reconnexion automatique.
    let bye = encode(&Envelope { msg_id: 3, reply_to: None, body: Message::Goodbye { reason: GoodbyeReason::AuthExpired, resume_token: None, reconnect_after_ms: None } });
    let out = d.client.on_frame(&bye, now, &mut d.store).unwrap();
    assert!(out.contains(&Output::Event(SyncEvent::AuthExpired)));
    assert_eq!(d.client.reconnect_at(), None);
}

#[test]
fn random_sessions_converge() {
    // Trois appareils, éditions, coupures et pertes de résultats pseudo-aléatoires.
    let mut seed = 0x9E37_79B9u64;
    let mut rnd = move |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let mut net = setup(3);
    net.commit(0, |n| {
        let p = n.append_page();
        n.create_text_block(p, Point::default());
    });
    for step in 0..300 {
        let i = rnd(3) as usize;
        match rnd(10) {
            0 => {
                if net.devices[i].online {
                    net.disconnect(i);
                } else {
                    net.connect(i);
                }
            }
            1 => net.server.drop_results = rnd(4) == 0,
            2 => net.tick(i, 1_000 + step * 1_000),
            _ => {
                if net.devices[i].note.is_none() {
                    continue;
                }
                let b = block(&net, i);
                let len = net.devices[i].note.as_ref().unwrap().state().text(b).map_or(0, |t| t.len());
                let at = rnd(len as u64 + 1) as usize;
                net.commit(i, |n| {
                    n.insert_text(b, at, "x");
                });
            }
        }
    }
    net.server.drop_results = false;
    let t0 = 2_000_000;
    for i in 0..3 {
        if net.devices[i].online {
            net.disconnect(i);
        }
        net.devices[i].now = t0;
        net.connect(i);
    }
    // Lots sans résultat : renvoyés après IN_FLIGHT_TIMEOUT_MS (les pings gardent la session).
    for round in 1..=3 {
        for i in 0..3 {
            net.tick(i, t0 + round * 31_000);
        }
    }
    let reference = net.server_state(NOTE);
    for d in &net.devices {
        let p = d.store.pending_ops(NOTE).unwrap();
        if !p.is_empty() {
            eprintln!("appareil {} en ligne {} replica {:?} pending {:?} events {:?}", d.conn, d.online, d.client.replica(NOTE), p.iter().map(|o| (o.id, o.seq)).collect::<Vec<_>>(), d.events.iter().rev().take(6).collect::<Vec<_>>());
        }
        assert!(p.is_empty());
        assert_eq!(d.note.as_ref().unwrap().state(), &reference);
    }
}
