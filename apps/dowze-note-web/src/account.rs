//! Compte Dowze Note (serveur `server/`, `docs/specs/api-serveur.md` §2) : connexion par **lien
//! envoyé par e-mail**, puis synchronisation configurée sans intervention.
//!
//! 1. `POST /v1/auth/magic-link` avec l'adresse, `client_id`, `redirect_uri` (l'adresse de
//!    l'app) et un défi PKCE (S256) ; le vérificateur reste dans `localStorage`.
//! 2. Le lien reçu passe par `/v1/auth/magic-link/callback`, qui renvoie vers l'app avec
//!    `?code=…&state=…`.
//! 3. Au démarrage, [`handle_callback`] échange le code (`POST /v1/oauth/token`, PKCE), enregistre
//!    l'appareil (`POST /v1/devices`) et en fait l'appareil de la synchronisation, garde le jeton
//!    d'actualisation, active la synchronisation (`ws(s)://…/v1/sync`), puis importe la
//!    bibliothèque du compte (`GET /v1/library`) et y crée les notes locales absentes.
//!
//! Les notes du compte apparaissent dans la bibliothèque (résumés locaux) ; leur contenu arrive
//! par la synchronisation à l'ouverture. Jeton expiré : actualisation automatique.

use nb_app::store::{LibraryStore, StoreAccess};
use nb_app::types::uuid_of;
use wasm_bindgen::prelude::*;

use crate::core::{self, with};

/// Réglages : serveur (http), adresse, jeton d'actualisation, notes connues du serveur.
const SERVER_KEY: &str = "dowzeNote.web.account.server";
const EMAIL_KEY: &str = "dowzeNote.web.account.email";
const REFRESH_KEY: &str = "dowzeNote.web.account.refresh";
const CLIENT_ID: &str = "dowze-note-web";

#[wasm_bindgen(inline_js = r#"
export async function api(base, method, path, token, body, form) {
  const headers = { "dowze-note-client": "dowze-note-web/0.1.0 (1)" };
  if (token) headers.authorization = "Bearer " + token;
  let payload;
  if (form) { headers["content-type"] = "application/x-www-form-urlencoded"; payload = new URLSearchParams(JSON.parse(form)).toString(); }
  else if (body) { headers["content-type"] = "application/json"; payload = body; }
  const r = await fetch(base.replace(/\/$/, "") + path, { method, headers, body: payload });
  const text = await r.text();
  if (!r.ok) throw new Error(r.status + " " + text.slice(0, 200));
  return text;
}
export async function pkce() {
  const a = new Uint8Array(32); crypto.getRandomValues(a);
  const b64 = (u) => btoa(String.fromCharCode(...u)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  const verifier = b64(a);
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(verifier)));
  const s = new Uint8Array(12); crypto.getRandomValues(s);
  return [verifier, b64(digest), b64(s)];
}
export function app_url() { return location.origin + location.pathname; }
export function query(k) { return new URLSearchParams(location.search).get(k); }
export function clean_url() { history.replaceState(null, "", location.pathname); }
export function ls_get(k) { try { return localStorage.getItem(k); } catch (_) { return null; } }
export function ls_set(k, v) { try { if (v === null) localStorage.removeItem(k); else localStorage.setItem(k, v); } catch (_) {} }
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn api(base: &str, method: &str, path: &str, token: Option<String>, body: Option<String>, form: Option<String>) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn pkce() -> Result<JsValue, JsValue>;
    fn app_url() -> String;
    fn query(k: &str) -> Option<String>;
    fn clean_url();
    fn ls_get(k: &str) -> Option<String>;
    fn ls_set(k: &str, v: Option<String>);
}

fn js_err(e: JsValue) -> String {
    js_sys::Reflect::get(&e, &"message".into()).ok().and_then(|m| m.as_string()).unwrap_or_else(|| format!("{e:?}"))
}

async fn call(base: &str, method: &str, path: &str, token: Option<&str>, body: Option<serde_json::Value>, form: Option<serde_json::Value>) -> Result<serde_json::Value, String> {
    let r = api(base, method, path, token.map(str::to_owned), body.map(|b| b.to_string()), form.map(|f| f.to_string())).await.map_err(js_err)?;
    let t = r.as_string().unwrap_or_default();
    Ok(if t.is_empty() { serde_json::Value::Null } else { serde_json::from_str(&t).map_err(|e| e.to_string())? })
}

fn setting(k: &str) -> Option<String> {
    core::try_with(|c| c.lib.store.setting(k).ok().flatten().and_then(|b| String::from_utf8(b).ok())).flatten().filter(|s| !s.is_empty())
}

fn set_setting(k: &str, v: &str) {
    let _ = core::try_with(|c| c.lib.store.set_setting(k, v.as_bytes()));
}

/// Compte connecté : (serveur, adresse).
pub fn signed_in() -> Option<(String, String)> {
    Some((setting(SERVER_KEY)?, setting(EMAIL_KEY).unwrap_or_default())).filter(|_| setting(REFRESH_KEY).is_some())
}

/// Adresse WebSocket de la synchronisation d'après le serveur HTTP.
fn ws_url(server: &str) -> String {
    let s = server.trim().trim_end_matches('/');
    let s = s.strip_prefix("https://").map(|r| format!("wss://{r}")).or_else(|| s.strip_prefix("http://").map(|r| format!("ws://{r}"))).unwrap_or_else(|| s.to_string());
    format!("{s}/v1/sync")
}

/// Étape 1 : demande du lien (l'e-mail part du serveur).
#[allow(dead_code)]
pub async fn request_link(server: &str, email: &str) -> Result<(), String> {
    let v = pkce().await.map_err(js_err)?;
    let a = js_sys::Array::from(&v);
    let (verifier, challenge, state) = (a.get(0).as_string().unwrap_or_default(), a.get(1).as_string().unwrap_or_default(), a.get(2).as_string().unwrap_or_default());
    let pending = serde_json::json!({ "verifier": verifier, "state": state, "server": server.trim(), "email": email.trim() });
    ls_set("dowzeNote.login.pending", Some(pending.to_string()));
    let body = serde_json::json!({ "email": email.trim(), "client_id": CLIENT_ID, "redirect_uri": app_url(), "code_challenge": challenge, "state": state });
    call(server.trim(), "POST", "/v1/auth/magic-link", None, Some(body), None).await.map(|_| ())
}

/// Démarrage : retour du lien (`?code&state`) → jetons, appareil, synchronisation, bibliothèque.
pub fn handle_callback() {
    let (Some(code), Some(state)) = (query("code"), query("state")) else {
        handle_handoff();
        return;
    };
    clean_url();
    let Some(p) = ls_get("dowzeNote.login.pending").and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()) else { return };
    if p["state"].as_str() != Some(state.as_str()) {
        core::error(&{crate::util::t("web-account-connexion-impossible")}, crate::util::t("web-account-lien-ne-correspond-demande"));
        return;
    }
    ls_set("dowzeNote.login.pending", None);
    let server = p["server"].as_str().unwrap_or_default().to_string();
    let email = p["email"].as_str().unwrap_or_default().to_string();
    let verifier = p["verifier"].as_str().unwrap_or_default().to_string();
    wasm_bindgen_futures::spawn_local(async move {
        // Le lien a pu s'ouvrir dans un nouvel onglet : il prend la main (écriture).
        if let Some(pst) = crate::persist::get() {
            if !pst.writer.get() {
                pst.take_over();
                for _ in 0..100 {
                    if pst.writer.get() {
                        break;
                    }
                    gloo_sleep(50).await;
                }
            }
        }
        match finish_login(&server, &email, &code, &verifier).await {
            Ok(_) => core::toast(crate::util::tf("web-account-connecte-bibliotheque-compte-arrive", &[("server", server.to_string()), ("email", email.to_string())])),
            Err(e) => core::error(&{crate::util::t("web-account-connexion-impossible")}, e),
        }
        core::refresh();
    });
}

async fn gloo_sleep(ms: i32) {
    let p = js_sys::Promise::new(&mut |res, _| {
        let _ = crate::util::window().set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}

async fn finish_login(server: &str, email: &str, code: &str, verifier: &str) -> Result<usize, String> {
    let form = serde_json::json!({ "grant_type": "authorization_code", "code": code, "code_verifier": verifier, "redirect_uri": app_url(), "client_id": CLIENT_ID });
    let t = call(server, "POST", "/v1/oauth/token", None, None, Some(form)).await?;
    let access = t["access_token"].as_str().ok_or(crate::util::t("web-account-jeton-absent"))?.to_string();
    let refresh = t["refresh_token"].as_str().unwrap_or_default().to_string();
    complete_login(server, email, &access, &refresh).await
}

/// Serveur par défaut : l'origine de la page quand l'app est servie en HTTPS par le serveur
/// Dowze Note lui-même (ex. https://notes.dowze.ch/app/), sinon le serveur local de développement.
pub fn default_server() -> String {
    let origin = crate::util::window().location().origin().unwrap_or_default();
    if origin.starts_with("https://") { origin } else { "http://127.0.0.1:8094".into() }
}

/// Message d'erreur lisible à partir d'une réponse du serveur (« 401 {…"message":"…"} »).
fn friendly(e: String) -> String {
    let json = e.find('{').and_then(|i| serde_json::from_str::<serde_json::Value>(&e[i..]).ok());
    json.and_then(|v| v["error"]["message"].as_str().or_else(|| v["message"].as_str()).map(str::to_owned)).unwrap_or(e)
}

/// Connexion (ou inscription) par e-mail et mot de passe : comptes Supabase du serveur.
pub async fn password_login(server: &str, email: &str, password: &str, register: Option<&str>) -> Result<(), String> {
    let server = server.trim().trim_end_matches('/');
    let (path, body) = match register {
        Some(name) => ("/v1/auth/register", serde_json::json!({ "email": email.trim(), "password": password, "display_name": name.trim() })),
        None => ("/v1/auth/login", serde_json::json!({ "email": email.trim(), "password": password })),
    };
    let r = call(server, "POST", path, None, Some(body), None).await.map_err(friendly)?;
    let access = r["tokens"]["access_token"].as_str().ok_or(crate::util::t("web-account-jeton-absent"))?.to_string();
    let refresh = r["tokens"]["refresh_token"].as_str().unwrap_or_default().to_string();
    let mail = r["user"]["email"].as_str().unwrap_or(email.trim()).to_string();
    complete_login(server, &mail, &access, &refresh).await.map(|_| ())
}

/// Session ouverte sur le site (même origine) : `dowzeNote.handoff` = `{email, refresh_token}`.
/// L'app la reprend au démarrage si elle n'a pas encore de compte.
fn handle_handoff() {
    let Some(raw) = ls_get("dowzeNote.handoff") else { return };
    ls_set("dowzeNote.handoff", None);
    if signed_in().is_some() {
        return;
    }
    let Ok(h) = serde_json::from_str::<serde_json::Value>(&raw) else { return };
    let (Some(email), Some(refresh)) = (h["email"].as_str().map(str::to_owned), h["refresh_token"].as_str().map(str::to_owned)) else { return };
    let server = crate::util::window().location().origin().unwrap_or_default();
    wasm_bindgen_futures::spawn_local(async move {
        let form = serde_json::json!({ "grant_type": "refresh_token", "refresh_token": refresh });
        let res = async {
            let t = call(&server, "POST", "/v1/oauth/token", None, None, Some(form)).await?;
            let access = t["access_token"].as_str().ok_or(crate::util::t("web-account-jeton-absent"))?.to_string();
            let refresh = t["refresh_token"].as_str().unwrap_or_default().to_string();
            complete_login(&server, &email, &access, &refresh).await
        }
        .await;
        match res {
            Ok(_) => core::toast(crate::util::tf("web-account-connecte-bibliotheque-compte-arrive", &[("server", server.to_string()), ("email", email.to_string())])),
            Err(e) => log::warn!("reprise de la session du site : {e}"),
        }
        core::refresh();
    });
}

/// Fin commune des connexions : appareil, réglages, synchronisation.
async fn complete_login(server: &str, email: &str, access: &str, refresh: &str) -> Result<usize, String> {
    let access = access.to_string();
    let refresh = refresh.to_string();
    // Cet appareil, rattaché au compte : c'est l'identité de la synchronisation.
    let ua = crate::util::window().navigator().user_agent().unwrap_or_default();
    let name = if ua.contains("Firefox") { "Firefox" } else if ua.contains("Safari") && !ua.contains("Chrome") { "Safari" } else { "Navigateur" };
    let d = call(server, "POST", "/v1/devices", Some(&access), Some(serde_json::json!({ "name": format!("Dowze Note Web · {name}"), "platform": "web", "app_version": env!("CARGO_PKG_VERSION") })), None).await?;
    let device = d["device_id"].as_str().and_then(|s| uuid_of(&s.replace('-', ""))).ok_or(crate::util::t("web-account-appareil-non-enregistre"))?;
    with(|c| {
        StoreAccess::call_store(&c.lib.store, move |s: &mut dyn nb_store::store::Store| {
            if let Ok(mut st) = s.library_state() {
                st.device_id = Some(device);
                let _ = s.set_library_state(&st);
            }
        })
    });
    set_setting(SERVER_KEY, server);
    set_setting(EMAIL_KEY, email);
    set_setting(REFRESH_KEY, &refresh);
    // La bibliothèque du compte (notes, dossiers, « Partagées avec moi ») arrive par la
    // synchronisation de nb-app (`GET /v1/library` dans sa file HTTP, puis deltas).
    crate::engines::configure_sync(&ws_url(server), &access);
    Ok(0)
}

/// Jeton expiré : nouveau jeton par le jeton d'actualisation (appelé par l'horloge des moteurs).
pub fn refresh_if_expired() {
    thread_local! { static BUSY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    let (Some(server), Some(refresh)) = (setting(SERVER_KEY), setting(REFRESH_KEY)) else { return };
    if BUSY.with(|b| b.replace(true)) {
        return;
    }
    wasm_bindgen_futures::spawn_local(async move {
        let form = serde_json::json!({ "grant_type": "refresh_token", "refresh_token": refresh });
        match call(&server, "POST", "/v1/oauth/token", None, None, Some(form)).await {
            Ok(t) => {
                if let Some(a) = t["access_token"].as_str() {
                    if let Some(r) = t["refresh_token"].as_str() {
                        set_setting(REFRESH_KEY, r);
                    }
                    crate::engines::configure_sync(&ws_url(&server), a);
                }
            }
            Err(e) => log::warn!("actualisation du jeton : {e}"),
        }
        BUSY.with(|b| b.set(false));
    });
}

/// Déconnexion : synchronisation coupée, jetons oubliés (les notes restent sur l'appareil).
pub fn sign_out() {
    let server = setting(SERVER_KEY);
    let refresh = setting(REFRESH_KEY);
    if let (Some(server), Some(refresh)) = (server, refresh) {
        wasm_bindgen_futures::spawn_local(async move {
            let _ = call(&server, "POST", "/v1/auth/logout", None, Some(serde_json::json!({ "refresh_token": refresh })), None).await;
        });
    }
    set_setting(REFRESH_KEY, "");
    set_setting(EMAIL_KEY, "");
    crate::engines::configure_sync("", "");
    core::toast(crate::util::t("web-account-deconnecte-notes-restent-cet"));
}
