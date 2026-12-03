//! Connecteur MCP (§13.4) : découverte OAuth, enregistrement dynamique, consentement (dans
//! l'application et par e-mail), PKCE, jetons à rotation, poignée de main MCP (`initialize`,
//! `tools/list`, `tools/call`) sur le transport Streamable HTTP de `rmcp`, portées, révocation.

mod common;
mod p4;

use std::collections::HashMap;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use common::*;
use p4::*;
use reqwest::Method;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const VERIFIER: &str = "verificateur-pkce-du-client-mcp-0123456789abcdefghij";

fn challenge() -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(VERIFIER.as_bytes()))
}

struct Mcp<'a> {
    srv: &'a TestServer,
    token: String,
    id: u64,
}

impl Mcp<'_> {
    async fn rpc(&mut self, method: &str, params: Value) -> (u16, Value) {
        self.id += 1;
        let r = reqwest::Client::new()
            .post(self.srv.url("/v1/mcp"))
            .bearer_auth(&self.token)
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", "2025-11-25")
            .json(&json!({ "jsonrpc": "2.0", "id": self.id, "method": method, "params": params }))
            .send()
            .await
            .unwrap();
        let s = r.status().as_u16();
        let ct = r.headers().get("content-type").map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
        let body = r.text().await.unwrap();
        let v = if ct.starts_with("text/event-stream") {
            body.lines().filter_map(|l| l.strip_prefix("data:")).filter_map(|d| serde_json::from_str::<Value>(d.trim()).ok()).find(|v| v.get("id").is_some()).unwrap_or(Value::Null)
        } else {
            serde_json::from_str(&body).unwrap_or(Value::Null)
        };
        (s, v)
    }

    async fn call(&mut self, tool: &str, args: Value) -> Value {
        let (s, v) = self.rpc("tools/call", json!({ "name": tool, "arguments": args })).await;
        assert_eq!(s, 200, "{v}");
        v["result"].clone()
    }
}

async fn register(srv: &TestServer) -> String {
    let r: Value = srv
        .http
        .post(srv.url("/v1/mcp/oauth/register"))
        .json(&json!({ "client_name": "Assistant externe", "redirect_uris": ["http://127.0.0.1:9/callback"] }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    r["client_id"].as_str().unwrap().to_string()
}

async fn authorize(srv: &TestServer, client: &str, scope: &str) -> String {
    let r: Value = srv
        .http
        .get(srv.url("/v1/mcp/oauth/authorize"))
        .query(&[("response_type", "code"), ("client_id", client), ("redirect_uri", "http://127.0.0.1:9/callback"), ("code_challenge", &challenge()), ("code_challenge_method", "S256"), ("scope", scope), ("state", "s1")])
        .header("accept", "application/json")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    r["request_id"].as_str().unwrap().to_string()
}

fn query_of(url: &str) -> HashMap<String, String> {
    url::Url::parse(url).unwrap().query_pairs().into_owned().collect()
}

async fn exchange(srv: &TestServer, client: &str, code: &str) -> Value {
    srv.http
        .post(srv.url("/v1/mcp/oauth/token"))
        .form(&[("grant_type", "authorization_code"), ("code", code), ("code_verifier", VERIFIER), ("client_id", client), ("redirect_uri", "http://127.0.0.1:9/callback")])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn oauth_and_mcp_handshake_tools_scopes_revocation() {
    let srv = start().await;
    let u = srv.user("mcp@example.com").await;
    let note = note_with_text(&u, "Cours de chimie", 80).await;

    // Découverte.
    let meta: Value = srv.http.get(srv.url("/.well-known/oauth-authorization-server")).send().await.unwrap().json().await.unwrap();
    assert_eq!(meta["code_challenge_methods_supported"], json!(["S256"]));
    assert!(meta["registration_endpoint"].as_str().unwrap().ends_with("/v1/mcp/oauth/register"));
    let pr: Value = srv.http.get(srv.url("/.well-known/oauth-protected-resource")).send().await.unwrap().json().await.unwrap();
    assert!(pr["resource"].as_str().unwrap().ends_with("/v1/mcp"));
    // Sans jeton : 401 et indication des métadonnées.
    let r = reqwest::Client::new().post(srv.url("/v1/mcp")).json(&json!({})).send().await.unwrap();
    assert_eq!(r.status(), 401);
    assert!(r.headers()["www-authenticate"].to_str().unwrap().contains("resource_metadata="));

    // Enregistrement dynamique, demande d'autorisation, consentement dans l'application.
    let client = register(&srv).await;
    let bad = srv.http.post(srv.url("/v1/mcp/oauth/register")).json(&json!({ "redirect_uris": ["http://evil.example/cb"] })).send().await.unwrap();
    assert_eq!(bad.status(), 400);
    let rid = authorize(&srv, &client, "notes.read transcripts.read notes.write").await;
    let c = u.post("/v1/mcp/oauth/consent", json!({ "request_id": rid, "approve": true, "allow_write": true })).await;
    let q = query_of(c["redirect"].as_str().unwrap());
    assert_eq!(q["state"], "s1");
    // Mauvais vérificateur PKCE.
    let r: Value = srv
        .http
        .post(srv.url("/v1/mcp/oauth/token"))
        .form(&[("grant_type", "authorization_code"), ("code", q["code"].as_str()), ("code_verifier", "faux")])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r["error"], "invalid_grant");
    // Nouveau parcours, échange correct.
    let rid = authorize(&srv, &client, "notes.read transcripts.read notes.write").await;
    let c = u.post("/v1/mcp/oauth/consent", json!({ "request_id": rid, "approve": true, "allow_write": true })).await;
    let t = exchange(&srv, &client, &query_of(c["redirect"].as_str().unwrap())["code"]).await;
    assert_eq!(t["scope"], "notes.read transcripts.read notes.write");
    let mut m = Mcp { srv: &srv, token: t["access_token"].as_str().unwrap().into(), id: 0 };

    // Poignée de main MCP.
    let (s, init) = m.rpc("initialize", json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "client-de-test", "version": "1.0" } })).await;
    assert_eq!(s, 200, "{init}");
    assert_eq!(init["result"]["serverInfo"]["name"], "dowze-note");
    assert!(init["result"]["capabilities"]["tools"].is_object());
    let n = reqwest::Client::new()
        .post(srv.url("/v1/mcp"))
        .bearer_auth(&m.token)
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", "2025-11-25")
        .json(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
        .send()
        .await
        .unwrap();
    assert!(n.status().is_success());
    let (_, tools) = m.rpc("tools/list", json!({})).await;
    let names: Vec<&str> = tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    for t in ["search_notes", "read_note", "read_summary", "read_transcript", "create_note"] {
        assert!(names.contains(&t), "{names:?}");
    }
    let search = tools["result"]["tools"].as_array().unwrap().iter().find(|t| t["name"] == "search_notes").unwrap().clone();
    assert_eq!(search["inputSchema"]["required"], json!(["query"]));

    // Outils.
    let r = m.call("search_notes", json!({ "query": "chimie" })).await;
    let found: Value = serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(found["results"][0]["note_id"], note.to_string());
    let r = m.call("read_note", json!({ "note_id": note })).await;
    assert!(r["content"][0]["text"].as_str().unwrap().contains("Cours de chimie"));
    let r = m.call("create_note", json!({ "title": "Depuis MCP", "content": "Créée par un client externe." })).await;
    let created: Value = serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap();
    let lib = u.get("/v1/library").await;
    assert!(lib["notes"].as_array().unwrap().iter().any(|n| n["note_id"] == created["note_id"] && n["title"] == "Depuis MCP"));
    // Note d'un autre compte : inaccessible.
    let other = srv.user("autre@example.com").await;
    let foreign = other.create_note("Privée").await;
    let (_, v) = m.rpc("tools/call", json!({ "name": "read_note", "arguments": { "note_id": foreign } })).await;
    assert!(v.get("error").is_some() || v["result"]["isError"] == true, "{v}");

    // Rotation du jeton long.
    let r: Value = srv.http.post(srv.url("/v1/mcp/oauth/token")).form(&[("grant_type", "refresh_token"), ("refresh_token", t["refresh_token"].as_str().unwrap())]).send().await.unwrap().json().await.unwrap();
    let new_access = r["access_token"].as_str().unwrap().to_string();
    let (s, _) = m.rpc("tools/list", json!({})).await;
    assert_eq!(s, 401, "ancien jeton d'accès remplacé");
    m.token = new_access;
    let (s, _) = m.rpc("tools/list", json!({})).await;
    assert_eq!(s, 200);

    // Révocation depuis les réglages du compte.
    let apps = u.get("/v1/me/connected-apps").await;
    assert_eq!(apps["items"].as_array().unwrap().len(), 1);
    let (s, _) = u.status(Method::DELETE, &format!("/v1/me/connected-apps/{}", apps["items"][0]["app_id"].as_str().unwrap()), None).await;
    assert_eq!(s, 204);
    let (s, _) = m.rpc("tools/list", json!({})).await;
    assert_eq!(s, 401);
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn email_consent_read_only_scope_and_denial() {
    let srv = start().await;
    let u = srv.user("mcp2@example.com").await;
    let client = register(&srv).await;
    // Page de consentement HTML, puis lien par e-mail.
    let page = srv
        .http
        .get(srv.url("/v1/mcp/oauth/authorize"))
        .query(&[("response_type", "code"), ("client_id", client.as_str()), ("redirect_uri", "http://127.0.0.1:9/callback"), ("code_challenge", &challenge()), ("scope", "notes.read notes.write")])
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("Assistant externe"));
    let rid = page.split("request_id\" value=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
    let r = srv.http.post(srv.url("/v1/mcp/oauth/email")).form(&[("request_id", rid.as_str()), ("email", "mcp2@example.com")]).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let link = srv.mailer.last_for("mcp2@example.com").unwrap().link.unwrap();
    let token = link.split("token=").nth(1).unwrap().to_string();
    let approve = srv.http.get(&link).send().await.unwrap().text().await.unwrap();
    assert!(approve.contains("allow_write"));
    // Approuvé sans cocher l'écriture : lecture seule.
    let r = srv.http.post(srv.url("/v1/mcp/oauth/approve")).form(&[("token", token.as_str()), ("decision", "approve")]).send().await.unwrap();
    assert_eq!(r.status(), 303);
    let q = query_of(r.headers()["location"].to_str().unwrap());
    let t = exchange(&srv, &client, &q["code"]).await;
    assert_eq!(t["scope"], "notes.read");
    let mut m = Mcp { srv: &srv, token: t["access_token"].as_str().unwrap().into(), id: 0 };
    m.rpc("initialize", json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "c", "version": "1" } })).await;
    let (_, v) = m.rpc("tools/call", json!({ "name": "create_note", "arguments": { "title": "x", "content": "y" } })).await;
    assert!(v.get("error").is_some(), "écriture refusée sans la portée notes.write : {v}");
    let lib = u.get("/v1/library").await;
    assert!(lib["notes"].as_array().unwrap().is_empty());
    // Refus dans l'application : redirection avec `error=access_denied`.
    let rid = authorize(&srv, &client, "notes.read").await;
    let c = u.post("/v1/mcp/oauth/consent", json!({ "request_id": rid, "approve": false })).await;
    assert_eq!(query_of(c["redirect"].as_str().unwrap())["error"], "access_denied");
    // Une demande ne sert qu'une fois.
    let (s, _) = u.status(Method::POST, "/v1/mcp/oauth/consent", Some(json!({ "request_id": rid, "approve": true }))).await;
    assert_eq!(s, 400);
    srv.stop().await;
}
