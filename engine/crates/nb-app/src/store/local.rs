//! Stockage mono-fil : même rôle que `nb_store::server` (un écrivain, diffusions entre vues),
//! sans fil. Utilisé par la coquille Web (un `MemStore` par onglet, chargé depuis IndexedDB) et
//! utilisable en natif (tests, outils).
//!
//! * Les requêtes s'exécutent tout de suite dans le fil appelant ([`LocalClient::call`]).
//! * Après chaque requête, le crochet [`LocalServer::set_on_write`] est appelé : la coquille y
//!   programme l'écriture différée (une transaction IndexedDB par lot, ou un `postMessage` vers un
//!   worker), en reprenant les lignes modifiées par [`LocalServer::take_changes`].
//! * Les diffusions locales vont aux autres clients du serveur et au crochet
//!   [`LocalServer::set_on_publish`] (BroadcastChannel vers les autres onglets) ; celles reçues
//!   d'ailleurs entrent par [`LocalServer::deliver`].

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use nb_model::op::Op;
use nb_store::memory::{Change, MemStore};
use nb_store::store::Store;
use nb_store::NoteId;

use super::{StoreAccess, StoreEvent, StoreResult};

/// Stockage tenu par un [`LocalServer`] : un `Store` qui sait rendre ses lignes modifiées.
pub trait HubStore: Store {
    /// Lignes modifiées depuis le dernier appel.
    fn take_changes(&mut self) -> Vec<Change>;
    /// Remet des lignes à écrire (échec de l'écriture).
    fn remark(&mut self, changes: &[Change]);
}

impl HubStore for MemStore {
    fn take_changes(&mut self) -> Vec<Change> {
        MemStore::take_changes(self).unwrap_or_default()
    }
    fn remark(&mut self, changes: &[Change]) {
        MemStore::remark(self, changes)
    }
}

type Hook = Box<dyn Fn()>;
type PublishHook = Box<dyn Fn(&StoreEvent)>;
type Queue = Rc<RefCell<VecDeque<StoreEvent>>>;

struct Hub {
    store: RefCell<Box<dyn HubStore>>,
    clients: RefCell<Vec<(u64, Queue)>>,
    next: Cell<u64>,
    on_write: RefCell<Option<Hook>>,
    on_publish: RefCell<Option<PublishHook>>,
    depth: Cell<u32>,
}

/// Serveur mono-fil (un par onglet).
#[derive(Clone)]
pub struct LocalServer {
    hub: Rc<Hub>,
}

impl LocalServer {
    /// Serveur au-dessus de `store`.
    pub fn spawn<S: HubStore + 'static>(store: S) -> LocalServer {
        LocalServer {
            hub: Rc::new(Hub {
                store: RefCell::new(Box::new(store)),
                clients: RefCell::new(Vec::new()),
                next: Cell::new(0),
                on_write: RefCell::new(None),
                on_publish: RefCell::new(None),
                depth: Cell::new(0),
            }),
        }
    }

    /// Nouveau client (une vue : bibliothèque, éditeur…).
    pub fn client(&self) -> LocalClient {
        let id = self.hub.next.get();
        self.hub.next.set(id + 1);
        let q: Queue = Rc::default();
        self.hub.clients.borrow_mut().push((id, q.clone()));
        LocalClient { id, hub: self.hub.clone(), events: q }
    }

    /// Crochet appelé après chaque requête (écriture différée).
    pub fn set_on_write(&self, f: impl Fn() + 'static) {
        *self.hub.on_write.borrow_mut() = Some(Box::new(f));
    }

    /// Crochet appelé pour chaque diffusion locale (vers les autres onglets).
    pub fn set_on_publish(&self, f: impl Fn(&StoreEvent) + 'static) {
        *self.hub.on_publish.borrow_mut() = Some(Box::new(f));
    }

    /// Lignes modifiées depuis le dernier appel (à écrire dans IndexedDB ou à passer au worker).
    pub fn take_changes(&self) -> Vec<Change> {
        self.hub.store.borrow_mut().take_changes()
    }

    /// Remet des lignes à écrire (échec de la transaction).
    pub fn remark(&self, changes: &[Change]) {
        self.hub.store.borrow_mut().remark(changes)
    }

    /// Remplace tout le contenu (chargement depuis IndexedDB, autre onglet devenu écrivain).
    pub fn replace_store<S: HubStore + 'static>(&self, store: S) {
        *self.hub.store.borrow_mut() = Box::new(store);
    }

    /// Événement venu d'un autre onglet : remis à tous les clients.
    pub fn deliver(&self, e: StoreEvent) {
        for (_, q) in self.hub.clients.borrow().iter() {
            q.borrow_mut().push_back(e.clone());
        }
    }
}

/// Client d'un [`LocalServer`].
pub struct LocalClient {
    id: u64,
    hub: Rc<Hub>,
    events: Queue,
}

impl LocalClient {
    /// Exécute `f` sur le stockage, puis appelle le crochet d'écriture.
    pub fn call<R>(&self, f: impl FnOnce(&mut dyn Store) -> R) -> R {
        let r = {
            let mut s = self.hub.store.borrow_mut();
            let s: &mut dyn HubStore = &mut **s;
            f(s)
        };
        if self.hub.depth.get() == 0 {
            if let Some(h) = self.hub.on_write.borrow().as_ref() {
                self.hub.depth.set(1);
                h();
                self.hub.depth.set(0);
            }
        }
        r
    }

    /// Diffuse un événement aux autres clients et au crochet de diffusion.
    pub fn publish(&self, event: StoreEvent) {
        for (id, q) in self.hub.clients.borrow().iter() {
            if *id != self.id {
                q.borrow_mut().push_back(event.clone());
            }
        }
        if let Some(h) = self.hub.on_publish.borrow().as_ref() {
            h(&event);
        }
    }

    /// Ajoute des ops locales puis les diffuse.
    pub fn append_ops(&self, note: NoteId, ops: Vec<Op>) -> StoreResult<usize> {
        StoreAccess::append_and_publish(self, note, ops)
    }

    /// Événement suivant reçu (non bloquant).
    pub fn try_recv(&self) -> Option<StoreEvent> {
        self.events.borrow_mut().pop_front()
    }
}

impl Drop for LocalClient {
    fn drop(&mut self) {
        let id = self.id;
        self.hub.clients.borrow_mut().retain(|(i, _)| *i != id);
    }
}

impl StoreAccess for LocalClient {
    fn call_store<R: Send + 'static>(&self, f: impl FnOnce(&mut dyn Store) -> R + Send + 'static) -> R {
        self.call(f)
    }
    fn publish_event(&self, e: StoreEvent) {
        self.publish(e)
    }
    fn next_event(&self) -> Option<StoreEvent> {
        self.try_recv()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{LibraryStore, NoteStore};

    #[test]
    fn local_server_broadcasts_and_tracks_changes() {
        let srv = LocalServer::spawn(MemStore::new());
        let writes = Rc::new(Cell::new(0));
        let w = writes.clone();
        srv.set_on_write(move || w.set(w.get() + 1));
        let published = Rc::new(Cell::new(0));
        let p = published.clone();
        srv.set_on_publish(move |_| p.set(p.get() + 1));
        let a = srv.client();
        let b = srv.client();
        let ws = a.private_workspace().unwrap();
        assert_eq!(b.private_workspace().unwrap(), ws);
        assert!(writes.get() >= 2);
        // Une note écrite par `a` arrive chez `b`, pas chez `a`.
        let id = crate::types::new_uuid();
        let mut note = Note::new(nb_model::note::NoteHeader { note_id: id, ..Default::default() }, nb_model::ids::SiteId(3));
        note.add_pages(None, 1, nb_model::entities::PageProps::default());
        let ops: Vec<Op> = note.log().iter().cloned().collect();
        assert!(NoteStore::append_ops(&a, id, ops).unwrap() > 0);
        assert!(matches!(b.poll_events().as_slice(), [StoreEvent::OpsAppended { .. }]));
        assert!(a.poll_events().is_empty());
        assert_eq!(published.get(), 1);
        assert!(!srv.take_changes().is_empty());
        assert!(srv.take_changes().is_empty());
        // Diffusion venue d'un autre onglet.
        srv.deliver(StoreEvent::LibraryChanged);
        assert_eq!(a.poll_events(), vec![StoreEvent::LibraryChanged]);
        // Relecture.
        let n = b.open_note(id, nb_model::ids::SiteId(4)).unwrap();
        assert_eq!(n.state().page_count(), 1);
    }

    use nb_model::note::Note;
}
