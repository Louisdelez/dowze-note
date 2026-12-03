//! HTTP du navigateur pour les services du serveur Dowze Note : un **exécuteur commun**
//! ([`execute`]) pour toutes les files de requêtes (synchronisation : bibliothèque, journaux,
//! assets en morceaux avec `Range` ; calendrier ; abonnement), plus [`api`] (JSON) pour la
//! transcription, la reconnaissance et l'abonnement. Le flux SSE de Learn est lu dans le module
//! des services (`crates/dowze-note-services`).

use std::cell::Cell;

use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export async function http_fetch(method, url, headers, body) {
  const h = {};
  for (let i = 0; i + 1 < headers.length; i += 2) h[headers[i]] = headers[i + 1];
  try {
    const r = await fetch(url, { method, headers: h, body: body ?? undefined });
    return [r.status, new Uint8Array(await r.arrayBuffer()), r.headers.get("content-type") || ""];
  } catch (e) {
    return [0, new TextEncoder().encode(String((e && e.message) || e)), ""];
  }
}
"#)]
extern "C" {
    async fn http_fetch(method: &str, url: &str, headers: js_sys::Array, body: JsValue) -> JsValue;
}

thread_local! {
    static INFLIGHT: Cell<u32> = const { Cell::new(0) };
    }

/// Requête entière : `(statut, corps)` ; statut 0 = échec réseau (corps = message).
pub async fn request(method: &str, url: &str, headers: Vec<(String, String)>, body: Option<Vec<u8>>) -> (u16, Vec<u8>) {
    let (s, b, _) = request_full(method, url, headers, body).await;
    (s, b)
}

/// Requête entière avec le type du corps reçu.
pub async fn request_full(method: &str, url: &str, headers: Vec<(String, String)>, body: Option<Vec<u8>>) -> (u16, Vec<u8>, String) {
    let h = js_sys::Array::new();
    for (k, v) in &headers {
        h.push(&k.into());
        h.push(&v.into());
    }
    let body = body.as_deref().map(|b| JsValue::from(js_sys::Uint8Array::from(b))).unwrap_or(JsValue::NULL);
    INFLIGHT.with(|i| i.set(i.get() + 1));
    let r = js_sys::Array::from(&http_fetch(method, url, h, body).await);
    INFLIGHT.with(|i| i.set(i.get().saturating_sub(1)));
    let status = r.get(0).as_f64().unwrap_or(0.0) as u16;
    let bytes = js_sys::Uint8Array::new(&r.get(1)).to_vec();
    (status, bytes, r.get(2).as_string().unwrap_or_default())
}

/// En-têtes du serveur Dowze Note (client, jeton, type du corps).
pub fn headers(token: &str, json: bool) -> Vec<(String, String)> {
    let mut h = vec![("Dowze-Note-Client".to_string(), "dowze-note-web/0.1.0 (1)".to_string())];
    if !token.is_empty() {
        h.push(("Authorization".into(), format!("Bearer {token}")));
    }
    if json {
        h.push(("Content-Type".into(), "application/json".into()));
    }
    h
}

/// Appel au serveur du compte : `(statut, JSON)` ; `None` sans compte connecté.
pub async fn api(method: &str, path: &str, body: Option<serde_json::Value>) -> Option<(u16, serde_json::Value)> {
    let (base, token) = account()?;
    let json = body.is_some();
    let (status, bytes) = request(method, &format!("{base}{path}"), headers(&token, json), body.map(|b| b.to_string().into_bytes())).await;
    Some((status, serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null)))
}

/// Serveur HTTP (sans `/` final) et jeton d'accès de la synchronisation, si un compte est
/// connecté (ou un serveur réglé à la main).
pub fn account() -> Option<(String, String)> {
    let token = crate::engines::sync_token();
    let base = crate::account::signed_in().map(|(s, _)| s).or_else(|| {
        let url = crate::engines::sync_record().map(|r| r.url).unwrap_or_default();
        Some(http_base(&url)).filter(|s| !s.is_empty())
    })?;
    Some((base.trim_end_matches('/').to_string(), token))
}

/// `ws(s)://hôte/v1/sync` → `http(s)://hôte`.
fn http_base(sync_url: &str) -> String {
    let u = sync_url.trim().trim_end_matches('/');
    let u = u.strip_prefix("wss://").map(|r| format!("https://{r}")).or_else(|| u.strip_prefix("ws://").map(|r| format!("http://{r}"))).unwrap_or_else(|| u.to_string());
    match u.find("/v1") {
        Some(i) => u[..i].to_string(),
        None => u,
    }
}

/// Requête d'un service (synchronisation, calendrier, abonnement) : `path` relatif au serveur
/// du compte, avec son jeton, ou URL absolue sans jeton si `external` (flux ICS).
#[derive(Clone, Debug, Default)]
pub struct NetRequest {
    pub method: String,
    pub path: String,
    pub body: Option<Vec<u8>>,
    pub content_type: Option<String>,
    pub headers: Vec<(String, String)>,
    pub external: bool,
}

/// Exécuteur commun de toutes les files HTTP des services : `(statut, corps, type)` ; statut 0 =
/// échec réseau (ou aucun compte pour une requête au serveur).
pub async fn execute(r: NetRequest) -> (u16, Vec<u8>, Option<String>) {
    let (url, mut h) = if r.external {
        (r.path.clone(), Vec::new())
    } else {
        let Some((base, token)) = account() else { return (0, Vec::new(), None) };
        (format!("{base}{}", r.path), headers(&token, false))
    };
    if let Some(ct) = r.content_type.clone().or_else(|| r.body.as_ref().map(|_| "application/json".to_string())) {
        h.push(("Content-Type".into(), ct));
    }
    h.extend(r.headers);
    let (s, b, ct) = request_full(&r.method, &url, h, r.body).await;
    (s, b, Some(ct).filter(|c| !c.is_empty()))
}
