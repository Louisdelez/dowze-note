//! Persistance : `MemStore` de nb-store chargé depuis IndexedDB (`IdbStore::open`), écritures
//! différées (une transaction IndexedDB par lot, comme `IdbStore::flush`), stockage persistant
//! demandé (`navigator.storage.persist`), et sûreté multi-onglets.
//!
//! **Un seul écrivain** (`persistance.md` §1, §9) : un verrou Web Locks « dowze-note-writer » désigne
//! l'onglet qui écrit. Les autres onglets sont en lecture : ils relisent IndexedDB quand
//! l'écrivain annonce une écriture (BroadcastChannel « dowze-note »), et peuvent demander la main
//! (« Utiliser ici ») : l'écrivain écrit ce qui reste, rend le verrou et passe en lecture.
//!
//! Pourquoi pas un SharedWorker hôte du stockage (README de nb-store) : l'interface `Store` de
//! nb-store et les traits de nb-app sont **synchrones**, alors qu'un SharedWorker ne répond que
//! par messages asynchrones. Le modèle « un écrivain + lecteurs » garde la même garantie (jamais
//! deux écrivains sur la base) sans changer ces interfaces.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::{Array, Promise, Uint8Array};
use nb_store::memory::{Change, MemStore, Table};
use nb_app::store::{Server as StoreServer, StoreEvent as Event};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{IdbDatabase, IdbOpenDbRequest, IdbRequest, IdbTransaction, IdbTransactionMode};

pub const DB_NAME: &str = "dowze-note";

#[wasm_bindgen(inline_js = r#"
export function acquire_writer(name, wait) {
  if (!navigator.locks) return Promise.resolve(true);
  return new Promise((res) => {
    navigator.locks.request(name, wait ? {} : { ifAvailable: true }, (lock) => {
      if (!lock) { res(false); return; }
      res(true);
      return new Promise((release) => { globalThis.__dowzeNoteRelease = release; });
    }).catch(() => res(false));
  });
}
export function release_writer() {
  if (globalThis.__dowzeNoteRelease) { globalThis.__dowzeNoteRelease(); globalThis.__dowzeNoteRelease = null; }
}
export function persist_storage() {
  if (!navigator.storage || !navigator.storage.persist) return Promise.resolve(false);
  return navigator.storage.persisted().then((p) => p || navigator.storage.persist()).catch(() => false);
}
export function storage_estimate() {
  if (!navigator.storage || !navigator.storage.estimate) return Promise.resolve(null);
  return navigator.storage.estimate().catch(() => null);
}
"#)]
extern "C" {
    fn acquire_writer(name: &str, wait: bool) -> Promise;
    fn release_writer();
    fn persist_storage() -> Promise;
    pub fn storage_estimate() -> Promise;
}

fn js_err(e: JsValue) -> String {
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

async fn request(req: &IdbRequest) -> Result<JsValue, String> {
    let r = req.clone();
    let promise = Promise::new(&mut |resolve, reject| {
        let r2 = r.clone();
        let ok = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = resolve.call1(&JsValue::NULL, &r2.result().unwrap_or(JsValue::UNDEFINED));
        });
        let ko = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = reject.call1(&JsValue::NULL, &JsValue::from_str(&{crate::util::t("web-persist-echec-requete-indexeddb")}));
        });
        r.set_onsuccess(Some(ok.unchecked_ref()));
        r.set_onerror(Some(ko.unchecked_ref()));
    });
    JsFuture::from(promise).await.map_err(js_err)
}

async fn complete(tx: &IdbTransaction) -> Result<(), String> {
    let t = tx.clone();
    let promise = Promise::new(&mut |resolve, reject| {
        let ok = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = resolve.call0(&JsValue::NULL);
        });
        let reject2 = reject.clone();
        let ko = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = reject.call1(&JsValue::NULL, &JsValue::from_str(&{crate::util::t("web-persist-transaction-indexeddb-echec")}));
        });
        let abort = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = reject2.call1(&JsValue::NULL, &JsValue::from_str(&{crate::util::t("web-persist-transaction-indexeddb-annulee-quota")}));
        });
        t.set_oncomplete(Some(ok.unchecked_ref()));
        t.set_onerror(Some(ko.unchecked_ref()));
        t.set_onabort(Some(abort.unchecked_ref()));
    });
    JsFuture::from(promise).await.map(|_| ()).map_err(js_err)
}

/// Ouvre la base (créée par `IdbStore::open` au besoin) pour nos écritures.
async fn open_db() -> Result<IdbDatabase, String> {
    let f = crate::util::window().indexed_db().map_err(js_err)?.ok_or(crate::util::t("web-persist-indexeddb-indisponible"))?;
    let req: IdbOpenDbRequest = f.open_with_u32(DB_NAME, nb_store::idb::IDB_VERSION).map_err(js_err)?;
    let db: IdbDatabase = request(&req).await?.dyn_into().map_err(js_err)?;
    Ok(db)
}

/// Charge toute la base (lignes de toutes les tables) dans un `MemStore`.
async fn load() -> Result<MemStore, String> {
    let mut idb = nb_store::IdbStore::open(DB_NAME).await.map_err(|e| e.to_string())?;
    Ok(std::mem::take(idb.store()))
}

/// État de la persistance de l'onglet.
pub struct Persist {
    pub server: StoreServer,
    db: IdbDatabase,
    channel: Option<web_sys::BroadcastChannel>,
    pub writer: Cell<bool>,
    scheduled: Cell<bool>,
    flushing: Cell<bool>,
    again: Cell<bool>,
    reload_scheduled: Cell<bool>,
    /// Durée de la dernière écriture (ms) et nombre de lignes.
    pub last_flush: Cell<(f64, usize)>,
    pub persisted: Cell<bool>,
    pub error: RefCell<Option<String>>,
    tab: String,
    on_change: RefCell<Option<Box<dyn Fn()>>>,
}

thread_local! {
    static PERSIST: RefCell<Option<Rc<Persist>>> = const { RefCell::new(None) };
}

pub fn get() -> Option<Rc<Persist>> {
    PERSIST.with(|p| p.borrow().clone())
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Msg {
    t: String,
    from: String,
}

impl Persist {
    /// Ouvre le stockage de l'onglet.
    pub async fn open() -> Result<Rc<Persist>, String> {
        let writer = JsFuture::from(acquire_writer("dowze-note-writer", false)).await.map(|v| v.as_bool().unwrap_or(true)).unwrap_or(true);
        let mem = load().await?;
        let db = open_db().await?;
        let server = StoreServer::spawn(mem);
        let tab = format!("{:x}", (js_sys::Math::random() * 1e12) as u64);
        let channel = web_sys::BroadcastChannel::new("dowze-note").ok();
        let p = Rc::new(Persist {
            server,
            db,
            channel,
            writer: Cell::new(writer),
            scheduled: Cell::new(false),
            flushing: Cell::new(false),
            again: Cell::new(false),
            reload_scheduled: Cell::new(false),
            last_flush: Cell::new((0.0, 0)),
            persisted: Cell::new(false),
            error: RefCell::new(None),
            tab,
            on_change: RefCell::new(None),
        });
        {
            let w = Rc::downgrade(&p);
            p.server.set_on_write(move || {
                if let Some(p) = w.upgrade() {
                    p.schedule_flush();
                }
            });
            let w = Rc::downgrade(&p);
            p.server.set_on_publish(move |e| {
                if let (Some(p), Event::LibraryChanged | Event::ThumbnailUpdated(_)) = (w.upgrade(), e) {
                    p.post("library");
                }
            });
        }
        if let Some(ch) = &p.channel {
            let w = Rc::downgrade(&p);
            let cb = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
                let Some(p) = w.upgrade() else { return };
                let Some(s) = e.data().as_string() else { return };
                let Ok(m) = serde_json::from_str::<Msg>(&s) else { return };
                if m.from == p.tab {
                    return;
                }
                p.on_message(&m.t);
            });
            ch.set_onmessage(Some(cb.as_ref().unchecked_ref()));
            cb.forget();
        }
        // Stockage persistant (pas d'éviction silencieuse) : demandé une fois.
        {
            let p2 = p.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let ok = JsFuture::from(persist_storage()).await.map(|v| v.as_bool().unwrap_or(false)).unwrap_or(false);
                p2.persisted.set(ok);
                log::info!("stockage persistant : {ok}");
            });
        }
        // Écriture au masquage de l'onglet (fermeture, mise en arrière-plan).
        {
            let w = Rc::downgrade(&p);
            let cb = Closure::<dyn FnMut()>::new(move || {
                if let Some(p) = w.upgrade() {
                    crate::core::before_hide();
                    p.flush_now();
                }
            });
            let doc = crate::util::document();
            let _ = doc.add_event_listener_with_callback("visibilitychange", cb.as_ref().unchecked_ref());
            let _ = crate::util::window().add_event_listener_with_callback("pagehide", cb.as_ref().unchecked_ref());
            cb.forget();
        }
        PERSIST.with(|s| *s.borrow_mut() = Some(p.clone()));
        Ok(p)
    }

    /// Rappel « le contenu a été relu depuis IndexedDB » (onglet lecteur).
    pub fn set_on_change(&self, f: impl Fn() + 'static) {
        *self.on_change.borrow_mut() = Some(Box::new(f));
    }

    fn post(&self, t: &str) {
        if let Some(ch) = &self.channel {
            let s = serde_json::to_string(&Msg { t: t.into(), from: self.tab.clone() }).unwrap_or_default();
            let _ = ch.post_message(&JsValue::from_str(&s));
        }
    }

    fn on_message(self: &Rc<Self>, t: &str) {
        match t {
            "flushed" | "library" if !self.writer.get() => self.schedule_reload(),
            "handoff-request" if self.writer.get() => {
                let p = self.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    crate::core::before_hide();
                    p.flush().await;
                    p.writer.set(false);
                    release_writer();
                    p.post("handoff-done");
                    if let Some(f) = p.on_change.borrow().as_ref() {
                        f();
                    }
                });
            }
            _ => {}
        }
    }

    /// Demande la main (onglet lecteur) : attend le verrou, relit tout, devient écrivain.
    pub fn take_over(self: &Rc<Self>) {
        if self.writer.get() {
            return;
        }
        self.post("handoff-request");
        let p = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let ok = JsFuture::from(acquire_writer("dowze-note-writer", true)).await.map(|v| v.as_bool().unwrap_or(false)).unwrap_or(false);
            if ok {
                p.reload().await;
                p.writer.set(true);
                if let Some(f) = p.on_change.borrow().as_ref() {
                    f();
                }
            }
        });
    }

    fn schedule_reload(self: &Rc<Self>) {
        if self.reload_scheduled.replace(true) {
            return;
        }
        let p = self.clone();
        crate::util::set_timeout(150, move || {
            wasm_bindgen_futures::spawn_local(async move {
                p.reload_scheduled.set(false);
                p.reload().await;
            });
        });
    }

    async fn reload(&self) {
        match load().await {
            Ok(mem) => {
                self.server.replace_store(mem);
                self.server.deliver(Event::LibraryChanged);
                if let Some(f) = self.on_change.borrow().as_ref() {
                    f();
                }
            }
            Err(e) => log::warn!("relecture IndexedDB : {e}"),
        }
    }

    /// Programme une écriture (fin de la tâche courante).
    pub fn schedule_flush(self: &Rc<Self>) {
        if self.scheduled.replace(true) {
            return;
        }
        let p = self.clone();
        crate::util::set_timeout(0, move || {
            p.scheduled.set(false);
            p.flush_now();
        });
    }

    /// Lance l'écriture sans attendre.
    pub fn flush_now(self: &Rc<Self>) {
        let p = self.clone();
        wasm_bindgen_futures::spawn_local(async move { p.flush().await });
    }

    /// Écrit les lignes modifiées dans une transaction.
    pub async fn flush(&self) {
        if self.flushing.get() {
            self.again.set(true);
            return;
        }
        self.flushing.set(true);
        loop {
            self.again.set(false);
            let changes = self.server.take_changes();
            if !changes.is_empty() {
                if !self.writer.get() {
                    // Onglet lecteur : rien n'est écrit (l'interface est en lecture seule).
                    log::warn!("onglet en lecture : {} lignes non écrites", changes.len());
                } else {
                    let t0 = crate::util::perf_now();
                    match self.write(&changes).await {
                        Ok(()) => {
                            self.last_flush.set((crate::util::perf_now() - t0, changes.len()));
                            *self.error.borrow_mut() = None;
                            self.post("flushed");
                        }
                        Err(e) => {
                            log::error!("écriture IndexedDB : {e}");
                            self.server.remark(&changes);
                            *self.error.borrow_mut() = Some(e);
                            crate::core::refresh();
                            break;
                        }
                    }
                }
            }
            if !self.again.get() {
                break;
            }
        }
        self.flushing.set(false);
    }

    async fn write(&self, changes: &[Change]) -> Result<(), String> {
        let names = Array::new();
        for t in Table::ALL {
            names.push(&JsValue::from_str(t.name()));
        }
        let tx = self.db.transaction_with_str_sequence_and_mode(&names, IdbTransactionMode::Readwrite).map_err(js_err)?;
        for c in changes {
            let store = tx.object_store(c.table.name()).map_err(js_err)?;
            let key = Uint8Array::from(c.key.as_slice());
            match &c.value {
                Some(v) => {
                    store.put_with_key(&Uint8Array::from(v.as_slice()), &key).map_err(js_err)?;
                }
                None => {
                    store.delete(&key).map_err(js_err)?;
                }
            }
        }
        complete(&tx).await
    }
}
