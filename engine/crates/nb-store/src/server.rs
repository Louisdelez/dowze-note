//! Coordination multi-fenêtres (natif) : **un seul écrivain**.
//!
//! Comme le « PersistenceWorkerServer » de l'original (`persistance.md` §1, §9), un fil dédié
//! possède la base ; les fenêtres sont des [`StoreClient`] qui lui envoient des requêtes et
//! reçoivent les diffusions des autres fenêtres (ops ajoutées, bibliothèque, vignettes,
//! assets). Les requêtes sont exécutées une à une, dans l'ordre d'arrivée : deux fenêtres sur
//! la même note ne peuvent pas entrelacer leurs écritures.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;

use nb_model::ids::AssetHash;
use nb_model::op::Op;

use crate::store::Store;
use crate::types::{NoteId, Result, UploadState};

/// Diffusion du serveur vers les fenêtres.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Ops ajoutées au journal d'une note par une autre fenêtre (ou reçues du réseau).
    OpsAppended {
        /// Note.
        note: NoteId,
        /// Ops.
        ops: Vec<Op>,
    },
    /// La bibliothèque a changé (notes, organiseurs, espaces).
    LibraryChanged,
    /// Nouvelle vignette.
    ThumbnailUpdated(NoteId),
    /// Asset disponible localement.
    AssetAvailable(AssetHash),
}

type Job = Box<dyn FnOnce(&mut dyn Store) + Send>;

enum Msg {
    Call(Job),
    Subscribe(u64, Sender<Event>),
    Unsubscribe(u64),
    Publish { origin: u64, event: Event },
    Shutdown,
}

/// Serveur de stockage (un par profil).
pub struct StoreServer {
    tx: Sender<Msg>,
    thread: Option<JoinHandle<()>>,
    next_client: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

impl StoreServer {
    /// Démarre le fil écrivain sur `store`.
    pub fn spawn<S: Store + Send + 'static>(mut store: S) -> StoreServer {
        let (tx, rx) = channel::<Msg>();
        let thread = std::thread::Builder::new()
            .name("nb-store".into())
            .spawn(move || {
                let mut subs: Vec<(u64, Sender<Event>)> = Vec::new();
                while let Ok(msg) = rx.recv() {
                    match msg {
                        Msg::Call(job) => job(&mut store),
                        Msg::Subscribe(id, s) => subs.push((id, s)),
                        Msg::Unsubscribe(id) => subs.retain(|(i, _)| *i != id),
                        Msg::Publish { origin, event } => {
                            subs.retain(|(i, s)| *i == origin || s.send(event.clone()).is_ok());
                        }
                        Msg::Shutdown => break,
                    }
                }
            })
            .expect("création du fil nb-store");
        StoreServer { tx, thread: Some(thread), next_client: Default::default() }
    }

    /// Nouveau client (une fenêtre).
    pub fn client(&self) -> StoreClient {
        let id = self.next_client.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (etx, erx) = channel();
        let _ = self.tx.send(Msg::Subscribe(id, etx));
        StoreClient { id, tx: self.tx.clone(), events: erx }
    }

    /// Arrête le serveur après les requêtes déjà reçues.
    pub fn shutdown(mut self) {
        let _ = self.tx.send(Msg::Shutdown);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for StoreServer {
    fn drop(&mut self) {
        let _ = self.tx.send(Msg::Shutdown);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Client du serveur (une fenêtre).
pub struct StoreClient {
    id: u64,
    tx: Sender<Msg>,
    events: Receiver<Event>,
}

impl StoreClient {
    /// Exécute `f` sur le fil écrivain et attend son résultat.
    pub fn call<R: Send + 'static>(&self, f: impl FnOnce(&mut dyn Store) -> R + Send + 'static) -> R {
        let (rtx, rrx) = channel();
        let job: Job = Box::new(move |s| {
            let _ = rtx.send(f(s));
        });
        self.tx.send(Msg::Call(job)).expect("serveur nb-store arrêté");
        rrx.recv().expect("serveur nb-store arrêté")
    }

    /// Diffuse un événement aux autres fenêtres.
    pub fn publish(&self, event: Event) {
        let _ = self.tx.send(Msg::Publish { origin: self.id, event });
    }

    /// Ajoute des ops locales (journal d'écriture anticipée) et les diffuse aux autres fenêtres.
    pub fn append_ops(&self, note: NoteId, ops: Vec<Op>) -> Result<usize> {
        let copy = ops.clone();
        let n = self.call(move |s| s.append_ops(note, &copy, UploadState::Pending))?;
        if n > 0 {
            self.publish(Event::OpsAppended { note, ops });
        }
        Ok(n)
    }

    /// Diffusions reçues.
    pub fn events(&self) -> &Receiver<Event> {
        &self.events
    }
}

impl Drop for StoreClient {
    fn drop(&mut self) {
        let _ = self.tx.send(Msg::Unsubscribe(self.id));
    }
}
