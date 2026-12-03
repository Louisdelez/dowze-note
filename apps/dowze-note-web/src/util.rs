//! Petits utilitaires web (horloges, DOM, téléchargements, minuteries).

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

pub fn window() -> web_sys::Window {
    web_sys::window().expect("pas de window")
}

pub fn document() -> web_sys::Document {
    window().document().expect("pas de document")
}

/// `performance.now()` (même horloge que `Event.timeStamp`).
pub fn perf_now() -> f64 {
    window().performance().map(|p| p.now()).unwrap_or(0.0)
}

pub fn by_id(id: &str) -> Option<web_sys::HtmlElement> {
    document().get_element_by_id(id).and_then(|e| e.dyn_into().ok())
}

/// Paramètre de l'URL (`?webgl`, `?bench`…).
pub fn query_has(key: &str) -> bool {
    window().location().search().ok().map(|s| s.trim_start_matches('?').split('&').any(|kv| kv.split('=').next() == Some(key))).unwrap_or(false)
}

/// Exécute `f` après `ms` millisecondes.
pub fn set_timeout(ms: i32, f: impl FnOnce() + 'static) {
    let cb = Closure::once_into_js(f);
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms);
}

/// Exécute `f` à la prochaine image.
pub fn request_frame(f: impl FnOnce(f64) + 'static) {
    let cb = Closure::once_into_js(f);
    let _ = window().request_animation_frame(cb.unchecked_ref());
}

/// Donne le focus à l'élément `id` (après le rendu du DOM).
pub fn focus_later(id: &'static str) {
    set_timeout(0, move || {
        if let Some(e) = by_id(id) {
            let _ = e.focus();
        }
    });
}

/// Donne le focus au premier élément focalisable de `id`.
pub fn focus_first_in(id: String) {
    focus_first_try(id, 0);
}

/// La fenêtre peut apparaître un peu plus tard (module chargé à la demande) : nouvel essai.
fn focus_first_try(id: String, n: u32) {
    set_timeout(if n == 0 { 0 } else { 100 }, move || {
        let Some(root) = document().get_element_by_id(&id) else {
            if n < 20 {
                focus_first_try(id, n + 1);
            }
            return;
        };
        let sel = "[data-autofocus], input:not([disabled]), button:not([disabled]), [tabindex='0'], [role='menuitem'], [role='option']";
        if let Ok(Some(e)) = root.query_selector(sel) {
            if let Ok(h) = e.dyn_into::<web_sys::HtmlElement>() {
                let _ = h.focus();
            }
        }
    });
}

/// Élément actif : un champ de saisie (hors pont IME du canevas) ?
pub fn typing_in_field() -> bool {
    let Some(a) = document().active_element() else { return false };
    if a.id() == "ime-bridge" {
        return false;
    }
    let tag = a.tag_name().to_ascii_lowercase();
    tag == "input" || tag == "textarea" || tag == "select" || a.get_attribute("contenteditable").is_some_and(|v| v != "false")
}

/// Propose le téléchargement d'octets.
pub fn download(bytes: &[u8], file_name: &str, mime: &str) {
    let arr = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::of1(&arr);
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    if let Ok(a) = document().create_element("a") {
        let a: web_sys::HtmlAnchorElement = a.unchecked_into();
        a.set_href(&url);
        a.set_download(file_name);
        let _ = document().body().map(|b| b.append_child(&a));
        a.click();
        a.remove();
    }
    set_timeout(30_000, move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
}

/// URL d'objet pour une image (vignette PNG).
pub fn object_url(bytes: &[u8], mime: &str) -> Option<String> {
    let arr = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::of1(&arr);
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts).ok()?;
    web_sys::Url::create_object_url_with_blob(&blob).ok()
}

/// Lit un `File` en octets.
pub async fn read_file(f: &web_sys::File) -> Result<Vec<u8>, String> {
    let p = f.array_buffer();
    let buf = wasm_bindgen_futures::JsFuture::from(p).await.map_err(|e| format!("{e:?}"))?;
    Ok(js_sys::Uint8Array::new(&buf).to_vec())
}

/// Plateforme Apple (⌘ comme modificateur principal) ?
pub fn is_apple() -> bool {
    let ua = window().navigator().user_agent().unwrap_or_default();
    ua.contains("Mac") || ua.contains("iPhone") || ua.contains("iPad")
}

/// Expose une valeur JS sous `window.dowzeNote.<name>`.
pub fn expose(name: &str, v: &JsValue) {
    let w = window();
    let root = js_sys::Reflect::get(&w, &JsValue::from_str("dowze-note")).ok().filter(|v| v.is_object()).unwrap_or_else(|| {
        let o = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&w, &JsValue::from_str("dowze-note"), &o);
        o.into()
    });
    let _ = js_sys::Reflect::set(&root, &JsValue::from_str(name), v);
}

/// Repère de performance (`performance.mark`).
pub fn mark(name: &str) {
    if let Some(p) = window().performance() {
        let _ = p.mark(name);
    }
}

/// Exécute `f` toutes les `ms` millisecondes (pour toute la vie de l'onglet).
pub fn set_interval(ms: i32, f: impl FnMut() + 'static) {
    let cb = Closure::<dyn FnMut()>::new(f);
    let _ = window().set_interval_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), ms);
    cb.forget();
}

/// Choisit un fichier (`accept` : types acceptés) puis appelle `f(nom, octets)`.
pub fn pick_one(accept: &str, f: impl FnOnce(String, Vec<u8>) + 'static) {
    let Ok(input) = document().create_element("input") else { return };
    let input: web_sys::HtmlInputElement = input.unchecked_into();
    input.set_type("file");
    input.set_accept(accept);
    let i2 = input.clone();
    let f = std::cell::RefCell::new(Some(f));
    let cb = Closure::<dyn FnMut()>::new(move || {
        let Some(file) = i2.files().and_then(|l| l.get(0)) else { return };
        let Some(f) = f.borrow_mut().take() else { return };
        wasm_bindgen_futures::spawn_local(async move {
            let name = file.name();
            match read_file(&file).await {
                Ok(b) => f(name, b),
                Err(e) => log::warn!("lecture de « {name} » impossible : {e}"),
            }
        });
    });
    input.set_onchange(Some(cb.as_ref().unchecked_ref()));
    cb.forget();
    input.click();
}

/// Attente asynchrone (`setTimeout`).
pub async fn sleep_ms(ms: i32) {
    let p = js_sys::Promise::new(&mut |res, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}

/// Paramètre de l'adresse de la page.
pub fn query_value(k: &str) -> Option<String> {
    let s = window().location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&s).ok()?.get(k)
}

/// Retire les paramètres de l'adresse (retours de paiement, d'autorisation).
pub fn clean_query() {
    if let Ok(h) = window().history() {
        let path = window().location().pathname().unwrap_or_default();
        let _ = h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&path));
    }
}

/// Base64 URL sans remplissage (RFC 4648 §5).
pub fn b64url(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        let k = c.len() + 1;
        for i in 0..k {
            out.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
        }
    }
    out
}

/// Texte de l'interface (catalogue « shell » de nb-i18n, clés `web-*`).
pub fn t(key: &str) -> String {
    nb_app::i18n::t(key)
}

/// Texte de l'interface avec arguments (`{ $nom }` dans le catalogue).
pub use nb_app::i18n::Arg;

/// Message avec arguments typés : les nombres (`Arg::from(n)`) choisissent la forme plurielle
/// (`{ $n -> [one] … *[other] … }`).
pub fn tn(key: &str, args: &[(&str, Arg)]) -> String {
    nb_app::i18n::t_args(key, args)
}

pub fn tf(key: &str, args: &[(&str, String)]) -> String {
    let a: Vec<(&str, nb_app::i18n::Arg)> = args.iter().map(|(k, v)| (*k, nb_app::i18n::Arg::from(v.clone()))).collect();
    nb_app::i18n::t_args(key, &a)
}
