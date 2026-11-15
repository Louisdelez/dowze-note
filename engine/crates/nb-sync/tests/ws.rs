//! Transport natif réel : client tokio-tungstenite contre un serveur WebSocket local qui
//! applique les règles du serveur de test.
#![cfg(feature = "native-ws")]

mod common;

use std::sync::{Arc, Mutex};

use common::FakeServer;
use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use nb_model::ids::{SiteId, Uuid};
use nb_model::prelude::*;
use nb_store::{MemStore, Store, UploadState};
use nb_sync::native::{run, Command};
use nb_sync::{SyncClient, SyncConfig, SyncEvent};

const NOTE: Uuid = Uuid(77);

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn native_websocket_push_and_ack() {
    use tokio_tungstenite::tungstenite::Message as Ws;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = Arc::new(Mutex::new(FakeServer::new()));
    let srv = server.clone();
    tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        let (mut tx, mut rx) = ws.split();
        while let Some(Ok(msg)) = rx.next().await {
            if let Ws::Binary(b) = msg {
                let replies = srv.lock().unwrap().handle(0, &b);
                for (_, f) in replies {
                    tx.send(Ws::Binary(f.into())).await.unwrap();
                }
            }
        }
    });

    // Ops locales écrites avant toute connexion (journal d'écriture anticipée).
    let mut store = MemStore::new();
    let mut note = Note::new(NoteHeader { note_id: NOTE, ..Default::default() }, SiteId(1));
    let p = note.append_page();
    let b = note.create_text_block(p, Point::default());
    note.insert_text(b, 0, "via WebSocket");
    store.append_ops(NOTE, &note.take_outgoing(usize::MAX), UploadState::Pending).unwrap();

    let mut client = SyncClient::new(SyncConfig::new(Uuid(5), "test/0.1 (1)", "jeton"));
    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    cmd_tx.send(Command::OpenNote(NOTE)).unwrap();
    let events = Arc::new(Mutex::new(Vec::new()));
    let ev = events.clone();
    let stop = cmd_tx.clone();
    let url = format!("ws://{addr}/v1/sync");
    let fut = run(&url, &mut client, &mut store, cmd_rx, move |e| {
        if matches!(e, SyncEvent::Acks { .. }) {
            let _ = stop.send(Command::Shutdown);
        }
        ev.lock().unwrap().push(e);
    }, now_ms);
    tokio::time::timeout(std::time::Duration::from_secs(10), fut).await.expect("délai dépassé").unwrap();
    assert!(store.pending_ops(NOTE).unwrap().is_empty());
    assert_eq!(server.lock().unwrap().notes[&NOTE].log.len(), 3);
    let ev = events.lock().unwrap();
    assert!(ev.iter().any(|e| matches!(e, SyncEvent::Connected)));
    assert!(ev.iter().any(|e| matches!(e, SyncEvent::NoteOpened { replica: 1, .. })));
}
