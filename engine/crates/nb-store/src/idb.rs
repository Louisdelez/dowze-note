//! Backend web : [`MemStore`] persisté dans IndexedDB (un object store par [`Table`]).
//!
//! IndexedDB est asynchrone ; l'interface [`Store`](crate::Store) est synchrone. Le modèle est
//! donc celui d'un cache en écriture différée : toutes les lignes sont chargées à l'ouverture,
//! les écritures se font en mémoire, et [`IdbStore::flush`] écrit les lignes modifiées dans
//! **une seule transaction** IndexedDB (atomique). L'hôte appelle `flush` après chaque lot
//! d'ops (avant tout envoi réseau, pour garder l'invariant « op écrite avant envoi ») et à la
//! fermeture. Fonctionne dans une fenêtre, un Worker ou un SharedWorker (`indexedDB` global).

use js_sys::{Array, Promise, Reflect, Uint8Array};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{IdbDatabase, IdbFactory, IdbOpenDbRequest, IdbRequest, IdbTransaction, IdbTransactionMode};

use crate::memory::{MemStore, Table};
use crate::types::{Result, StoreError};

/// Version de la base IndexedDB.
pub const IDB_VERSION: u32 = 1;

fn js_err(e: JsValue) -> StoreError {
    StoreError::Backend(e.as_string().unwrap_or_else(|| format!("{e:?}")))
}

/// Attend la fin d'une requête IndexedDB et renvoie son résultat.
async fn request(req: &IdbRequest) -> Result<JsValue> {
    let r = req.clone();
    let promise = Promise::new(&mut |resolve, reject| {
        let r2 = r.clone();
        let ok = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = resolve.call1(&JsValue::NULL, &r2.result().unwrap_or(JsValue::UNDEFINED));
        });
        let ko = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = reject.call1(&JsValue::NULL, &JsValue::from_str("échec d'une requête IndexedDB"));
        });
        r.set_onsuccess(Some(ok.unchecked_ref()));
        r.set_onerror(Some(ko.unchecked_ref()));
    });
    JsFuture::from(promise).await.map_err(js_err)
}

/// Attend la fin (validée) d'une transaction.
async fn complete(tx: &IdbTransaction) -> Result<()> {
    let t = tx.clone();
    let promise = Promise::new(&mut |resolve, reject| {
        let ok = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = resolve.call0(&JsValue::NULL);
        });
        let reject2 = reject.clone();
        let ko = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = reject.call1(&JsValue::NULL, &JsValue::from_str("transaction IndexedDB en échec"));
        });
        let abort = Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = reject2.call1(&JsValue::NULL, &JsValue::from_str("transaction IndexedDB annulée"));
        });
        t.set_oncomplete(Some(ok.unchecked_ref()));
        t.set_onerror(Some(ko.unchecked_ref()));
        t.set_onabort(Some(abort.unchecked_ref()));
    });
    JsFuture::from(promise).await.map(|_| ()).map_err(js_err)
}

fn factory() -> Result<IdbFactory> {
    let f = Reflect::get(&js_sys::global(), &JsValue::from_str("indexedDB")).map_err(js_err)?;
    f.dyn_into::<IdbFactory>().map_err(|_| StoreError::Backend("IndexedDB indisponible".into()))
}

/// Stockage web : mémoire + IndexedDB.
pub struct IdbStore {
    mem: MemStore,
    db: IdbDatabase,
}

impl IdbStore {
    /// Ouvre (ou crée) la base `name` et charge toutes ses lignes.
    pub async fn open(name: &str) -> Result<IdbStore> {
        let req: IdbOpenDbRequest = factory()?.open_with_u32(name, IDB_VERSION).map_err(js_err)?;
        let upgrade = Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
            let Some(target) = e.target() else { return };
            let Ok(r) = target.dyn_into::<IdbOpenDbRequest>() else { return };
            let Ok(db) = r.result().and_then(|d| d.dyn_into::<IdbDatabase>()) else { return };
            for t in Table::ALL {
                if !db.object_store_names().contains(t.name()) {
                    let _ = db.create_object_store(t.name());
                }
            }
        });
        req.set_onupgradeneeded(Some(upgrade.as_ref().unchecked_ref()));
        let db: IdbDatabase = request(&req).await?.dyn_into().map_err(js_err)?;
        drop(upgrade);
        let names = Array::new();
        for t in Table::ALL {
            names.push(&JsValue::from_str(t.name()));
        }
        let tx = db.transaction_with_str_sequence(&names).map_err(js_err)?;
        let mut records = Vec::new();
        for t in Table::ALL {
            let store = tx.object_store(t.name()).map_err(js_err)?;
            let keys: Array = request(&store.get_all_keys().map_err(js_err)?).await?.dyn_into().map_err(js_err)?;
            let values: Array = request(&store.get_all().map_err(js_err)?).await?.dyn_into().map_err(js_err)?;
            for (k, v) in keys.iter().zip(values.iter()) {
                let k = Uint8Array::new(&k).to_vec();
                let v = Uint8Array::new(&v).to_vec();
                records.push((t, k, v));
            }
        }
        Ok(IdbStore { mem: MemStore::from_records(records)?, db })
    }

    /// Stockage (lecture et écriture en mémoire).
    pub fn store(&mut self) -> &mut MemStore {
        &mut self.mem
    }

    /// Écrit les lignes modifiées dans une seule transaction et attend sa validation. Renvoie
    /// le nombre de lignes écrites ou effacées.
    pub async fn flush(&mut self) -> Result<usize> {
        let changes = self.mem.take_changes()?;
        if changes.is_empty() {
            return Ok(0);
        }
        let names = Array::new();
        for t in Table::ALL {
            names.push(&JsValue::from_str(t.name()));
        }
        match self.write(&names, &changes).await {
            Ok(()) => Ok(changes.len()),
            Err(e) => {
                self.mem.remark(&changes);
                Err(e)
            }
        }
    }

    async fn write(&self, names: &Array, changes: &[crate::memory::Change]) -> Result<()> {
        let tx = self.db.transaction_with_str_sequence_and_mode(names, IdbTransactionMode::Readwrite).map_err(js_err)?;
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
