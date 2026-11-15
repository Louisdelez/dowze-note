//! Transport natif : WebSocket tokio-tungstenite, boucle de connexion et de reconnexion.

use futures_util::{SinkExt, StreamExt};
use nb_model::op::Op;
use nb_proto::{LibraryMutation, NoteId, PresenceState};
use nb_store::Store;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio_tungstenite::tungstenite::Message as WsMessage;

use crate::client::{Output, SyncClient, SyncEvent};

/// Commande de l'application vers la boucle de synchronisation.
#[derive(Clone, Debug)]
pub enum Command {
    /// Des ops locales ont été écrites dans le stockage : les pousser.
    Flush,
    /// Ouvrir la synchronisation d'une note.
    OpenNote(NoteId),
    /// Fermer la synchronisation d'une note.
    CloseNote(NoteId),
    /// Ops transitoires à diffuser.
    Transient(NoteId, Vec<Op>),
    /// Présence locale.
    Presence(NoteId, PresenceState),
    /// Mutation de bibliothèque.
    Mutation(LibraryMutation),
    /// Arrêter la boucle.
    Shutdown,
}

/// Fait tourner la synchronisation sur `url` (`wss://…/v1/sync`) jusqu'à `Command::Shutdown`
/// ou un abandon (jeton expiré, client trop ancien). `clock` donne l'heure en ms.
pub async fn run<S: Store>(
    url: &str,
    client: &mut SyncClient,
    store: &mut S,
    mut commands: UnboundedReceiver<Command>,
    mut on_event: impl FnMut(SyncEvent),
    clock: impl Fn() -> i64,
) -> Result<(), String> {
    loop {
        let Some(at) = client.reconnect_at() else { return Ok(()) };
        let wait = (at - clock()).max(0) as u64;
        tokio::select! {
            _ = tokio::time::sleep(std::time::Duration::from_millis(wait)) => {}
            cmd = commands.recv() => {
                match cmd {
                    None | Some(Command::Shutdown) => return Ok(()),
                    Some(c) => apply_offline(client, store, c, &clock, &mut on_event)?,
                }
                continue;
            }
        }
        let (ws, _) = match tokio_tungstenite::connect_async(url).await {
            Ok(x) => x,
            Err(e) => {
                on_event(SyncEvent::Error(format!("connexion : {e}")));
                client.on_disconnected(clock());
                continue;
            }
        };
        let (mut tx, mut rx) = ws.split();
        let mut pending = client.on_connected(clock());
        let mut ticker = tokio::time::interval(std::time::Duration::from_millis(500));
        let mut shutdown = false;
        'session: loop {
            for o in pending.drain(..) {
                match o {
                    Output::Send(b) => {
                        if tx.send(WsMessage::Binary(b.into())).await.is_err() {
                            break 'session;
                        }
                    }
                    Output::Close => {
                        let _ = tx.close().await;
                        break 'session;
                    }
                    Output::Event(e) => on_event(e),
                }
            }
            if shutdown {
                let _ = tx.close().await;
                return Ok(());
            }
            tokio::select! {
                msg = rx.next() => match msg {
                    Some(Ok(WsMessage::Binary(b))) => pending = client.on_frame(&b, clock(), store).map_err(|e| e.to_string())?,
                    Some(Ok(WsMessage::Close(_))) | None | Some(Err(_)) => break 'session,
                    Some(Ok(_)) => {}
                },
                cmd = commands.recv() => match cmd {
                    None | Some(Command::Shutdown) => shutdown = true,
                    Some(c) => pending = apply(client, store, c, &clock).map_err(|e| e.to_string())?,
                },
                _ = ticker.tick() => pending = client.tick(clock(), store).map_err(|e| e.to_string())?,
            }
        }
        client.on_disconnected(clock());
    }
}

fn apply<S: Store>(client: &mut SyncClient, store: &mut S, c: Command, clock: &impl Fn() -> i64) -> Result<Vec<Output>, nb_store::StoreError> {
    let now = clock();
    Ok(match c {
        Command::Flush => client.flush(now, store)?,
        Command::OpenNote(n) => client.open_note(n, store)?,
        Command::CloseNote(n) => client.close_note(n),
        Command::Transient(n, ops) => client.send_transient(n, &ops),
        Command::Presence(n, s) => client.set_presence(n, s, now),
        Command::Mutation(m) => client.enqueue_mutation(m, now, store)?,
        Command::Shutdown => Vec::new(),
    })
}

fn apply_offline<S: Store>(
    client: &mut SyncClient,
    store: &mut S,
    c: Command,
    clock: &impl Fn() -> i64,
    on_event: &mut impl FnMut(SyncEvent),
) -> Result<(), String> {
    for o in apply(client, store, c, clock).map_err(|e| e.to_string())? {
        if let Output::Event(e) = o {
            on_event(e);
        }
    }
    Ok(())
}
