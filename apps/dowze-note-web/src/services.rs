//! Module des services chargé à la demande (`pkg-services`, crate `dowze-note-services`) :
//! calendrier (nb-calendar, fuseaux chrono-tz) et Learn / chat (`nb_app::learn`), hors du module
//! principal. Chargé au repos après le démarrage (compte connecté) ou à la première ouverture
//! du calendrier ou de Learn.
//!
//! * La page appelle ses fonctions de façon synchrone ([`call`]) une fois chargé ;
//! * le module atteint la bibliothèque de la page par `globalThis.__dowzeNoteHost(méthode, octets)`
//!   ([`host`] : magasin de la page, postcard aller et retour) ; après des écritures, la
//!   bibliothèque de la page est relue ;
//! * les réponses réseau de Learn réveillent la page par `globalThis.__dowzeNoteWake()`.

use std::cell::{Cell, RefCell};

use nb_app::store::{LibraryStore, NoteStore};
use serde::de::DeserializeOwned;
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::core;

#[wasm_bindgen(inline_js = r#"
let svc = null, loading = null;
export function svc_ready() { return svc !== null; }
export async function svc_load() {
  if (svc) return true;
  if (!loading) loading = (async () => {
    const base = document.baseURI;
    const m = await import(new URL("pkg-services/dowze_note_services.js", base).href);
    await m.default({ module_or_path: new URL("pkg-services/dowze_note_services_bg.wasm", base) });
    svc = m;
  })();
  await loading;
  return true;
}
export function svc_call(name, args) { return svc[name](...args); }
export function svc_set_host(f, w) { globalThis.__dowzeNoteHost = f; globalThis.__dowzeNoteWake = w; }
"#)]
extern "C" {
    fn svc_ready() -> bool;
    #[wasm_bindgen(catch)]
    async fn svc_load() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    fn svc_call(name: &str, args: js_sys::Array) -> Result<JsValue, JsValue>;
    fn svc_set_host(f: &js_sys::Function, w: &js_sys::Function);
}

thread_local! {
    static WROTE: Cell<bool> = const { Cell::new(false) };
    static WAITERS: RefCell<Vec<Box<dyn FnOnce()>>> = RefCell::new(Vec::new());
    static WAKERS: RefCell<Vec<fn()>> = const { RefCell::new(Vec::new()) };
    static WAKE_SCHEDULED: Cell<bool> = const { Cell::new(false) };
}

/// Module chargé.
pub fn ready() -> bool {
    svc_ready()
}

/// Fonction à appeler quand le module a reçu des réponses du réseau (une fois par tâche).
pub fn on_wake(f: fn()) {
    WAKERS.with(|w| w.borrow_mut().push(f));
}

/// Charge le module (une fois) puis exécute `then`.
pub fn ensure(then: impl FnOnce() + 'static) {
    if ready() {
        then();
        return;
    }
    let first = WAITERS.with(|w| {
        let mut w = w.borrow_mut();
        w.push(Box::new(then));
        w.len() == 1
    });
    if !first {
        return;
    }
    install_host();
    wasm_bindgen_futures::spawn_local(async {
        let t0 = crate::util::perf_now();
        match svc_load().await {
            Ok(_) => log::info!("module des services chargé en {:.0} ms", crate::util::perf_now() - t0),
            Err(e) => {
                log::error!("module des services : {e:?}");
                WAITERS.with(|w| w.borrow_mut().clear());
                core::toast(crate::util::t("web-services-services-indisponibles-module-non"));
                return;
            }
        }
        locale_changed();
        for f in WAITERS.with(|w| std::mem::take(&mut *w.borrow_mut())) {
            f();
        }
    });
}

/// Langue de l'interface : le module (nb-app `i18n-runtime`, sans catalogue intégré) reçoit
/// les catalogues déjà chargés par la page (`catalog_text`, sans second téléchargement), puis
/// la langue.
pub fn locale_changed() {
    if !ready() {
        return;
    }
    for (l, ns) in nb_app::i18n::loaded_catalogs() {
        if let Some(text) = nb_app::i18n::catalog_text(l, ns) {
            if let Err(e) = call("svc_add_catalog", &[JsValue::from_str(l), JsValue::from_str(ns), JsValue::from_str(text)]) {
                log::warn!("services : catalogue {ns}/{l} refusé : {e}");
            }
        }
    }
    let _ = call("svc_set_locale", &[JsValue::from_str(nb_app::i18n::locale())]);
}

/// Appel synchrone d'une fonction du module (chargé). Les écritures du module dans la
/// bibliothèque sont reprises par la page ensuite.
pub fn call(name: &str, args: &[JsValue]) -> Result<JsValue, String> {
    if !ready() {
        return Err({crate::util::t("web-services-module-services-non-charge")}.into());
    }
    let a: js_sys::Array = args.iter().collect();
    let r = svc_call(name, a).map_err(|e| e.as_string().unwrap_or_else(|| format!("{e:?}")));
    if WROTE.with(|w| w.replace(false)) {
        let _ = core::try_with(|c| {
            let _ = c.lib.reload();
            c.lib.search.library_changed();
        });
        core::refresh();
    }
    r
}

/// Appel renvoyant une chaîne (JSON).
pub fn call_str(name: &str, args: &[JsValue]) -> Result<String, String> {
    call(name, args).map(|v| v.as_string().unwrap_or_default())
}

fn enc<T: Serialize>(r: Result<T, String>) -> Vec<u8> {
    postcard::to_allocvec(&r).unwrap_or_default()
}

fn dec<T: DeserializeOwned>(a: &[u8]) -> Result<T, String> {
    postcard::from_bytes(a).map_err(|e| e.to_string())
}

/// Magasin de la page servi au module (méthodes de `LibraryStore` / `NoteStore` utilisées par
/// le calendrier).
fn serve(c: &mut core::Core, m: &str, a: &[u8]) -> Vec<u8> {
    let s = &c.lib.store;
    let e = |x: nb_store::StoreError| x.to_string();
    match m {
        "private_workspace" => enc(s.private_workspace().map_err(e)),
        "organizers" => enc(s.organizers().map_err(e)),
        "put_organizer" => {
            WROTE.with(|w| w.set(true));
            enc(dec::<nb_store::Organizer>(a).and_then(|o| s.put_organizer(&o).map_err(e)))
        }
        "notes" => enc(s.notes(&nb_store::NoteFilter { workspace: Some(c.lib.workspace), ..Default::default() }, Default::default()).map_err(e)),
        "note" => enc(dec::<nb_model::ids::Uuid>(a).and_then(|id| s.note(id).map_err(e))),
        "put_note" => {
            WROTE.with(|w| w.set(true));
            enc(dec::<nb_store::NoteSummary>(a).and_then(|n| s.put_note(&n).map_err(e)))
        }
        "setting" => enc(dec::<String>(a).and_then(|k| s.setting(&k).map_err(e))),
        "set_setting" => enc(dec::<(String, Vec<u8>)>(a).and_then(|(k, v)| s.set_setting(&k, &v).map_err(e))),
        "settings_with_prefix" => enc(dec::<String>(a).and_then(|k| s.settings_with_prefix(&k).map_err(e))),
        "delete_setting" => enc(dec::<String>(a).and_then(|k| s.delete_setting(&k).map_err(e))),
        "append_ops" => {
            WROTE.with(|w| w.set(true));
            enc(dec::<(nb_model::ids::Uuid, Vec<nb_model::op::Op>)>(a).and_then(|(id, ops)| s.append_ops(id, ops).map_err(e)))
        }
        "shared_workspaces" => enc(s.shared_workspaces().map_err(e)),
        "allocate_site" => enc(Ok::<_, String>(s.allocate_site())),
        "announce" => {
            s.announce_library_changed();
            enc(Ok::<_, String>(()))
        }
        other => enc(Err::<(), String>(format!("méthode {other} non servie"))),
    }
}

fn host(m: String, a: js_sys::Uint8Array) -> js_sys::Uint8Array {
    let bytes = a.to_vec();
    let out = core::try_with(|c| serve(c, &m, &bytes)).unwrap_or_else(|| enc(Err::<(), String>("bibliothèque occupée".into())));
    js_sys::Uint8Array::from(out.as_slice())
}

fn wake() {
    if WAKE_SCHEDULED.with(|w| w.replace(true)) {
        return;
    }
    crate::util::set_timeout(0, || {
        WAKE_SCHEDULED.with(|w| w.set(false));
        for f in WAKERS.with(|w| w.borrow().clone()) {
            f();
        }
    });
}

fn install_host() {
    let h = Closure::<dyn Fn(String, js_sys::Uint8Array) -> js_sys::Uint8Array>::new(host);
    let w = Closure::<dyn Fn()>::new(wake);
    svc_set_host(h.as_ref().unchecked_ref(), w.as_ref().unchecked_ref());
    h.forget();
    w.forget();
}

use wasm_bindgen::JsCast;
