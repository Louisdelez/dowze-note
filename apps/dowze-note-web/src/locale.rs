//! Langue de l'interface et catalogues Fluent chargés à l'exécution (nb-app `i18n-runtime` :
//! aucun catalogue dans le wasm). Au démarrage et à chaque changement de langue :
//! `set_locale(langue)`, puis pour chaque `(langue, espace)` de `needed_catalogs` :
//! `i18n/<espace>/<langue>.ftl?v=<empreinte>` (empreintes de `i18n/manifest.json`, écrit par
//! `engine/crates/nb-i18n/tools/export-catalogs.sh`) → `add_catalog`. L'interface n'est montée
//! qu'une fois `catalog_state()` sorti de `Missing`.
//!
//! Langue : celle du navigateur, ou `localStorage["dowzeNote.locale"]` (réglage Apparence).

use std::cell::RefCell;

use wasm_bindgen::JsCast;

thread_local! {
    static MANIFEST: RefCell<Option<serde_json::Value>> = const { RefCell::new(None) };
}

const PREF: &str = "dowzeNote.locale";

/// Langue demandée : réglage, sinon navigateur.
pub fn requested() -> String {
    let pref = crate::util::window().local_storage().ok().flatten().and_then(|s| s.get_item(PREF).ok().flatten()).filter(|s| !s.is_empty() && s != "auto");
    pref.unwrap_or_else(|| crate::util::window().navigator().language().unwrap_or_else(|| "fr".into()))
}

/// Réglage de la langue (`auto` : celle du navigateur).
pub fn preference() -> String {
    crate::util::window().local_storage().ok().flatten().and_then(|s| s.get_item(PREF).ok().flatten()).unwrap_or_else(|| "auto".into())
}

async fn fetch_text(url: &str) -> Option<String> {
    let p = crate::util::window().fetch_with_str(url);
    let r: web_sys::Response = wasm_bindgen_futures::JsFuture::from(p).await.ok()?.unchecked_into();
    if !r.ok() {
        return None;
    }
    wasm_bindgen_futures::JsFuture::from(r.text().ok()?).await.ok()?.as_string()
}

async fn manifest() -> serde_json::Value {
    if let Some(m) = MANIFEST.with(|m| m.borrow().clone()) {
        return m;
    }
    let m = fetch_text("i18n/manifest.json").await.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(serde_json::Value::Null);
    MANIFEST.with(|x| *x.borrow_mut() = Some(m.clone()));
    m
}

/// Applique la langue `tag` et charge les catalogues qui manquent (en parallèle).
pub async fn apply(tag: &str) -> &'static str {
    let chosen = nb_app::i18n::set_locale(tag);
    let need = nb_app::i18n::needed_catalogs(tag);
    if need.is_empty() {
        set_html(chosen);
        return chosen;
    }
    let m = manifest().await;
    let paths: Vec<String> = need.iter().map(|(l, n)| format!("i18n/{n}/{l}.ftl")).collect();
    let futs = need.into_iter().map(|(l, n)| {
        let path = format!("{n}/{l}.ftl");
        let v = m["files"][&path].as_str().unwrap_or("0").to_string();
        async move { (l, n, fetch_text(&format!("i18n/{path}?v={v}")).await) }
    });
    for (l, n, text) in futures_util::future::join_all(futs).await {
        match text {
            Some(t) => {
                if let Err(e) = nb_app::i18n::add_catalog(l, n, &t) {
                    log::warn!("catalogue {n}/{l} refusé : {e:?}");
                }
            }
            None => log::warn!("catalogue {n}/{l} introuvable"),
        }
    }
    keep_offline(&paths);
    // Recharge la langue retenue avec ses catalogues.
    let chosen = nb_app::i18n::set_locale(tag);
    set_html(chosen);
    chosen
}

fn set_html(chosen: &str) {
    if let Some(h) = crate::util::document().document_element() {
        let _ = h.set_attribute("lang", chosen);
        let _ = h.set_attribute("dir", if nb_app::i18n::is_rtl() { "rtl" } else { "ltr" });
    }
}

/// Demande au service worker de garder ces catalogues hors ligne (fr et en sont déjà
/// précachés ; il retient la liste pour la reprendre à l'installation de la version suivante).
fn keep_offline(paths: &[String]) {
    use js_sys::Reflect;
    let nav = crate::util::window().navigator();
    let Ok(sw) = Reflect::get(&nav, &"serviceWorker".into()) else { return };
    if sw.is_undefined() {
        return;
    }
    let Ok(ctl) = Reflect::get(&sw, &"controller".into()) else { return };
    let Ok(post) = Reflect::get(&ctl, &"postMessage".into()) else { return };
    let Some(post) = post.dyn_ref::<js_sys::Function>() else { return };
    let msg = js_sys::Object::new();
    let _ = Reflect::set(&msg, &"type".into(), &"CACHE_LOCALE".into());
    let list = js_sys::Array::new();
    for p in paths {
        list.push(&p.into());
    }
    let _ = Reflect::set(&msg, &"paths".into(), &list);
    let _ = post.call1(&ctl, &msg);
}

/// Changement de langue depuis les réglages (`auto` = navigateur) : la page est rechargée.
pub fn change(pref: String) {
    if let Ok(Some(s)) = crate::util::window().local_storage() {
        let _ = s.set_item(PREF, &pref);
    }
    // Rechargement : toute l'interface (et le module des services) repart dans la nouvelle
    // langue ; les catalogues sont chargés par `boot` (hors ligne : ceux du cache, sinon en/fr).
    let _ = crate::util::window().location().reload();
}

/// Langues proposées : (étiquette, nom dans sa langue).
pub const NAMES: &[(&str, &str)] = &[
    ("fr", "Français"), ("en", "English"), ("ar", "العربية"), ("da", "Dansk"), ("de", "Deutsch"), ("es", "Español"), ("he", "עברית"), ("id", "Bahasa Indonesia"),
    ("it", "Italiano"), ("ja", "日本語"), ("ko", "한국어"), ("ms", "Bahasa Melayu"), ("nb", "Norsk bokmål"), ("nl", "Nederlands"), ("pt", "Português"), ("ru", "Русский"),
    ("sv", "Svenska"), ("th", "ไทย"), ("tr", "Türkçe"), ("uk", "Українська"), ("vi", "Tiếng Việt"), ("zh-Hans", "简体中文"), ("zh-Hant", "繁體中文"),
];
