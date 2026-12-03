//! Connecteur MCP (§13.4) : la bibliothèque de l'utilisateur exposée aux applications d'IA
//! externes, avec le SDK officiel `rmcp` (transport « Streamable HTTP », sans état).
//!
//! Outils : `search_notes`, `read_note`, `read_summary` (portée `notes.read`),
//! `read_transcript` (`transcripts.read`), `create_note` (`notes.write`, accordée seulement si
//! l'utilisateur coche l'écriture au consentement).
//!
//! Autorisation OAuth 2.1 :
//!
//! * découverte : `/.well-known/oauth-protected-resource` (RFC 9728) et
//!   `/.well-known/oauth-authorization-server` (RFC 8414) ;
//! * enregistrement dynamique des clients : `POST /v1/mcp/oauth/register` (RFC 7591) ;
//! * `GET /v1/mcp/oauth/authorize` (PKCE S256 obligatoire) → page de consentement : accord dans
//!   l'application Dowze Note connectée (`POST /v1/mcp/oauth/consent`, spec §13.4) ou par lien reçu
//!   par e-mail ;
//! * `POST /v1/mcp/oauth/token` : `authorization_code` et `refresh_token` (rotation) ;
//! * `GET` / `DELETE /v1/me/connected-apps` : révocation.

use std::sync::Arc;

use axum::extract::{Form, Path, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use rmcp::handler::server::tool::Extension;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock as Content};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{tool, tool_handler, tool_router, ErrorData, ServerHandler};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::{hash_token, new_id, normalize_email, random_token, JsonBody};
use crate::AppState;

const SCOPES: &[&str] = &["notes.read", "transcripts.read", "notes.write"];
const ACCESS_TTL_MS: i64 = 3_600_000;

/// Application connectée authentifiée (posée par la couche d'autorisation).
#[derive(Clone, Debug)]
pub struct McpPrincipal {
    /// Utilisateur.
    pub user_id: Uuid,
    /// Portées.
    pub scopes: Vec<String>,
    /// Application.
    pub app_id: Uuid,
}

impl McpPrincipal {
    fn has(&self, s: &str) -> bool {
        self.scopes.iter().any(|x| x == s)
    }
}

// ---------------------------------------------------------------- serveur MCP

/// Serveur MCP d'une requête.
#[derive(Clone)]
pub struct DowzeNoteMcp {
    st: AppState,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct SearchArgs {
    /// Mots recherchés dans les titres et le contenu indexé.
    query: String,
    /// Nombre de résultats (20 au plus).
    limit: Option<u32>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct NoteArgs {
    /// Identifiant de la note (UUID).
    note_id: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct CreateArgs {
    /// Titre.
    title: String,
    /// Contenu (texte ou Markdown).
    content: String,
}

fn principal(parts: &axum::http::request::Parts) -> Result<McpPrincipal, ErrorData> {
    parts.extensions.get::<McpPrincipal>().cloned().ok_or_else(|| ErrorData::invalid_request("non authentifié", None))
}

fn require(p: &McpPrincipal, scope: &str) -> Result<(), ErrorData> {
    if p.has(scope) {
        Ok(())
    } else {
        Err(ErrorData::invalid_request(format!("portée {scope} non accordée"), None))
    }
}

fn internal(e: ApiError) -> ErrorData {
    ErrorData::internal_error(e.code.to_string(), None)
}

impl DowzeNoteMcp {
    async fn readable(&self, p: &McpPrincipal, note: &str) -> Result<Uuid, ErrorData> {
        let id: Uuid = note.parse().map_err(|_| ErrorData::invalid_params("note_id invalide", None))?;
        match crate::library::note_role(&self.st.db, p.user_id, id).await {
            Ok(Some(_)) => Ok(id),
            _ => Err(ErrorData::invalid_params("note introuvable", None)),
        }
    }
}

#[tool_router]
impl DowzeNoteMcp {
    #[tool(description = "Cherche dans les notes Dowze Note de l'utilisateur (titres et contenu indexé). Renvoie identifiant, titre et extrait.", annotations(read_only_hint = true))]
    async fn search_notes(&self, Parameters(a): Parameters<SearchArgs>, Extension(parts): Extension<axum::http::request::Parts>) -> Result<CallToolResult, ErrorData> {
        let p = principal(&parts)?;
        require(&p, "notes.read")?;
        let rows = crate::ai::chat::search_titles(&self.st, p.user_id, &a.query, a.limit.unwrap_or(10).min(20) as i64).await.map_err(internal)?;
        let items: Vec<Value> = rows.iter().map(|(i, t, s)| json!({ "note_id": i, "title": t, "snippet": s })).collect();
        Ok(CallToolResult::success(vec![Content::text(json!({ "results": items }).to_string())]))
    }

    #[tool(description = "Lit le contenu d'une note (titre, texte, écriture reconnue, PDF, transcriptions).", annotations(read_only_hint = true))]
    async fn read_note(&self, Parameters(a): Parameters<NoteArgs>, Extension(parts): Extension<axum::http::request::Parts>) -> Result<CallToolResult, ErrorData> {
        let p = principal(&parts)?;
        require(&p, "notes.read")?;
        let id = self.readable(&p, &a.note_id).await?;
        let (text, _) = crate::ai::learn::note_text(&self.st, id).await.map_err(internal)?;
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Dernier résumé Learn d'une note.", annotations(read_only_hint = true))]
    async fn read_summary(&self, Parameters(a): Parameters<NoteArgs>, Extension(parts): Extension<axum::http::request::Parts>) -> Result<CallToolResult, ErrorData> {
        let p = principal(&parts)?;
        require(&p, "notes.read")?;
        let id = self.readable(&p, &a.note_id).await?;
        let r: Option<Value> = sqlx::query_scalar("select result from jobs where kind = 'summary' and state = 'succeeded' and input->>'note_id' = $1 order by updated_at_ms desc limit 1")
            .bind(id.to_string())
            .fetch_optional(&self.st.db)
            .await
            .map_err(|e| internal(e.into()))?;
        let text = r.and_then(|v| v["summary_markdown"].as_str().or(v["text"].as_str()).map(String::from)).unwrap_or_else(|| "Aucun résumé pour cette note.".into());
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Transcriptions des enregistrements d'une note, horodatées.", annotations(read_only_hint = true))]
    async fn read_transcript(&self, Parameters(a): Parameters<NoteArgs>, Extension(parts): Extension<axum::http::request::Parts>) -> Result<CallToolResult, ErrorData> {
        let p = principal(&parts)?;
        require(&p, "transcripts.read")?;
        let id = self.readable(&p, &a.note_id).await?;
        let rows: Vec<Value> = sqlx::query_scalar("select result from jobs where queue = 'transcription' and state = 'succeeded' and input->>'note_id' = $1 order by created_at_ms")
            .bind(id.to_string())
            .fetch_all(&self.st.db)
            .await
            .map_err(|e| internal(e.into()))?;
        let idx: Option<String> = sqlx::query_scalar("select content from search_indexes where note_id = $1 and kind = 'transcript'").bind(id).fetch_optional(&self.st.db).await.map_err(|e| internal(e.into()))?;
        let mut out = String::new();
        for r in rows {
            for s in r["segments"].as_array().cloned().unwrap_or_default() {
                let ms = s["start_ms"].as_i64().unwrap_or(0);
                out.push_str(&format!("[{:02}:{:02}] {}\n", ms / 60_000, ms / 1000 % 60, s["text"].as_str().unwrap_or("")));
            }
        }
        if let Some(i) = idx {
            out.push_str(&i);
        }
        if out.is_empty() {
            out = "Aucune transcription pour cette note.".into();
        }
        Ok(CallToolResult::success(vec![Content::text(out)]))
    }

    #[tool(description = "Crée une note dans la bibliothèque de l'utilisateur (portée notes.write).")]
    async fn create_note(&self, Parameters(a): Parameters<CreateArgs>, Extension(parts): Extension<axum::http::request::Parts>) -> Result<CallToolResult, ErrorData> {
        let p = principal(&parts)?;
        require(&p, "notes.write")?;
        let title: String = a.title.chars().take(200).collect();
        match crate::ai::chat::create_text_note(&self.st, p.user_id, &title, &a.content).await {
            Ok(id) => Ok(CallToolResult::success(vec![Content::text(json!({ "note_id": id, "title": title }).to_string())])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(format!("création refusée : {}", e.code))])),
        }
    }
}

#[tool_handler(name = "dowze-note", instructions = "Bibliothèque de notes Dowze Note de l'utilisateur : recherche, lecture, résumés, transcriptions et création de notes.")]
impl ServerHandler for DowzeNoteMcp {}

/// Couche d'autorisation de `/v1/mcp` : jeton d'application connectée.
async fn mcp_auth(State(st): State<AppState>, mut req: Request, next: Next) -> Response {
    let token = req.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).map(String::from);
    let row: Option<(Uuid, Uuid, String)> = match &token {
        Some(t) => sqlx::query_as(
            "update connected_apps set last_used_ms = $2 where token_hash = $1 and revoked_at_ms is null and (expires_at_ms is null or expires_at_ms > $2)
             returning app_id, user_id, scopes",
        )
        .bind(hash_token(t))
        .bind(st.clock.now_ms())
        .fetch_optional(&st.db)
        .await
        .ok()
        .flatten(),
        None => None,
    };
    let Some((app_id, user_id, scopes)) = row else {
        let mut r = ApiError::unauthenticated().into_response();
        let v = format!("Bearer resource_metadata=\"{}/.well-known/oauth-protected-resource\"", st.cfg.public_url);
        r.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_str(&v).expect("ascii"));
        return r;
    };
    req.extensions_mut().insert(McpPrincipal { user_id, app_id, scopes: scopes.split_whitespace().map(String::from).collect() });
    next.run(req).await
}

// ---------------------------------------------------------------- OAuth

async fn protected_resource(State(st): State<AppState>) -> Json<Value> {
    Json(json!({
        "resource": format!("{}/v1/mcp", st.cfg.public_url),
        "authorization_servers": [st.cfg.public_url],
        "scopes_supported": SCOPES,
        "bearer_methods_supported": ["header"],
        "resource_name": "Dowze Note",
    }))
}

async fn authorization_server(State(st): State<AppState>) -> Json<Value> {
    let b = &st.cfg.public_url;
    Json(json!({
        "issuer": b,
        "authorization_endpoint": format!("{b}/v1/mcp/oauth/authorize"),
        "token_endpoint": format!("{b}/v1/mcp/oauth/token"),
        "registration_endpoint": format!("{b}/v1/mcp/oauth/register"),
        "revocation_endpoint": format!("{b}/v1/mcp/oauth/revoke"),
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none"],
        "scopes_supported": SCOPES,
    }))
}

fn redirect_ok(uri: &str) -> bool {
    url::Url::parse(uri).is_ok_and(|u| {
        u.scheme() == "https" || (u.scheme() == "http" && matches!(u.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"))) || !matches!(u.scheme(), "http" | "https" | "javascript" | "data" | "file")
    })
}

#[derive(Deserialize)]
struct RegisterBody {
    client_name: Option<String>,
    redirect_uris: Vec<String>,
}

async fn register(State(st): State<AppState>, JsonBody(b): JsonBody<RegisterBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    if b.redirect_uris.is_empty() || b.redirect_uris.len() > 10 || !b.redirect_uris.iter().all(|u| redirect_ok(u)) {
        return Err(ApiError::invalid("redirect_uris invalides (https, boucle locale ou schéma d'application)"));
    }
    let client_id = format!("mcp_{}", random_token());
    let name = b.client_name.unwrap_or_else(|| "Application MCP".into()).chars().take(100).collect::<String>();
    sqlx::query("insert into mcp_clients (client_id, client_name, redirect_uris, created_at_ms) values ($1,$2,$3,$4)")
        .bind(&client_id)
        .bind(&name)
        .bind(json!(b.redirect_uris))
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "client_id": client_id, "client_name": name, "redirect_uris": b.redirect_uris, "token_endpoint_auth_method": "none",
            "grant_types": ["authorization_code", "refresh_token"], "response_types": ["code"] })),
    ))
}

#[derive(Deserialize)]
struct AuthorizeQuery {
    response_type: String,
    client_id: String,
    redirect_uri: String,
    code_challenge: String,
    code_challenge_method: Option<String>,
    scope: Option<String>,
    state: Option<String>,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

async fn authorize(State(st): State<AppState>, headers: HeaderMap, Query(q): Query<AuthorizeQuery>) -> ApiResult<Response> {
    if q.response_type != "code" || q.code_challenge_method.as_deref().unwrap_or("S256") != "S256" || q.code_challenge.len() < 43 {
        return Err(ApiError::invalid("response_type=code et PKCE S256 obligatoires"));
    }
    let client: Option<(String, Value)> = sqlx::query_as("select client_name, redirect_uris from mcp_clients where client_id = $1").bind(&q.client_id).fetch_optional(&st.db).await?;
    let (name, uris) = client.ok_or_else(|| ApiError::invalid("client_id inconnu"))?;
    if !uris.as_array().is_some_and(|a| a.iter().any(|u| u.as_str() == Some(q.redirect_uri.as_str()))) {
        return Err(ApiError::invalid("redirect_uri non enregistrée"));
    }
    let scope: Vec<&str> = q.scope.as_deref().unwrap_or("notes.read transcripts.read").split_whitespace().filter(|s| SCOPES.contains(s)).collect();
    let scope = if scope.is_empty() { "notes.read".to_string() } else { scope.join(" ") };
    let rid = new_id();
    sqlx::query("insert into mcp_auth_requests (request_id, client_id, redirect_uri, code_challenge, scope, state, expires_at_ms) values ($1,$2,$3,$4,$5,$6,$7)")
        .bind(rid)
        .bind(&q.client_id)
        .bind(&q.redirect_uri)
        .bind(&q.code_challenge)
        .bind(&scope)
        .bind(&q.state)
        .bind(st.clock.now_ms() + 600_000)
        .execute(&st.db)
        .await?;
    if headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("application/json")) {
        return Ok(Json(json!({ "request_id": rid, "client_name": name, "scope": scope, "app_url": format!("dowze-note://mcp-consent?request_id={rid}") })).into_response());
    }
    let page = format!(
        "<!doctype html><html lang=\"fr\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>Autoriser l'accès à Dowze Note</title>\
<style>body{{font-family:system-ui;max-width:460px;margin:48px auto;padding:0 16px}}a.b,button{{display:block;width:100%;padding:10px;border:1px solid #888;border-radius:8px;text-align:center;text-decoration:none;color:inherit;background:none;font:inherit}}</style></head><body>\
<h1>« {} » demande l'accès à vos notes</h1><p>Portées : {}</p>\
<p><a class=\"b\" href=\"dowze-note://mcp-consent?request_id={rid}\">Autoriser dans l'application Dowze Note</a></p>\
<form method=\"post\" action=\"/v1/mcp/oauth/email\"><input type=\"hidden\" name=\"request_id\" value=\"{rid}\"><p><input type=\"email\" name=\"email\" placeholder=\"Ou recevoir un lien par e-mail\" required style=\"width:100%;padding:10px\"></p><p><button>Recevoir le lien</button></p></form></body></html>",
        esc(&name),
        esc(&scope)
    );
    Ok(Html(page).into_response())
}

/// Émet le code d'autorisation d'une demande.
async fn issue_code(st: &AppState, rid: Uuid, user: Uuid, approve: bool, write: Option<bool>) -> ApiResult<String> {
    let row: Option<(String, String, String, String, Option<String>)> = sqlx::query_as(
        "update mcp_auth_requests set decided = true, user_id = $2 where request_id = $1 and not decided and expires_at_ms > $3
         returning client_id, redirect_uri, code_challenge, scope, state",
    )
    .bind(rid)
    .bind(user)
    .bind(st.clock.now_ms())
    .fetch_optional(&st.db)
    .await?;
    let (client, redirect, challenge, mut scope, state) = row.ok_or_else(|| ApiError::invalid("demande inconnue, expirée ou déjà traitée"))?;
    let mut u = url::Url::parse(&redirect).map_err(|_| ApiError::invalid("redirect_uri"))?;
    if !approve {
        u.query_pairs_mut().append_pair("error", "access_denied");
    } else {
        // L'écriture n'est accordée que si l'utilisateur l'accepte explicitement.
        if write != Some(true) {
            scope = scope.split_whitespace().filter(|s| *s != "notes.write").collect::<Vec<_>>().join(" ");
        }
        let code = random_token();
        sqlx::query("insert into oauth_codes (code_hash, user_id, client_id, redirect_uri, code_challenge, scope, expires_at_ms) values ($1,$2,$3,$4,$5,$6,$7)")
            .bind(hash_token(&code))
            .bind(user)
            .bind(format!("mcp:{client}"))
            .bind(&redirect)
            .bind(&challenge)
            .bind(&scope)
            .bind(st.clock.now_ms() + 300_000)
            .execute(&st.db)
            .await?;
        u.query_pairs_mut().append_pair("code", &code);
    }
    if let Some(s) = state {
        u.query_pairs_mut().append_pair("state", &s);
    }
    Ok(u.to_string())
}

#[derive(Deserialize)]
struct ConsentBody {
    request_id: Uuid,
    approve: bool,
    allow_write: Option<bool>,
}

async fn consent(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ConsentBody>) -> ApiResult<Json<Value>> {
    let redirect = issue_code(&st, b.request_id, user.user_id, b.approve, b.allow_write).await?;
    Ok(Json(json!({ "redirect": redirect })))
}

#[derive(Deserialize)]
struct EmailForm {
    request_id: Uuid,
    email: String,
}

async fn email_link(State(st): State<AppState>, Form(f): Form<EmailForm>) -> ApiResult<Html<String>> {
    let email = normalize_email(&f.email).ok_or_else(|| ApiError::invalid("invalid_email"))?;
    let exists: bool = sqlx::query_scalar("select exists(select 1 from users where email = $1 and deleted_at_ms is null)").bind(&email).fetch_one(&st.db).await?;
    if exists {
        let t = crate::auth::routes::create_auth_token(&st, "mcp_consent", &email, None, json!({ "request_id": f.request_id }), 600_000).await?;
        let link = format!("{}/v1/mcp/oauth/approve?token={t}", st.cfg.public_url);
        let _ = crate::mailer::send(&st, &email, crate::mailer::Template::McpConsent { link }, None).await;
    }
    Ok(Html("<!doctype html><meta charset=utf-8><title>Dowze Note</title><p>Si un compte existe pour cette adresse, un lien vient d'être envoyé.</p>".into()))
}

#[derive(Deserialize)]
struct TokenQuery {
    token: String,
}

async fn approve_page(State(st): State<AppState>, Query(q): Query<TokenQuery>) -> ApiResult<Html<String>> {
    let row: Option<(Value,)> = sqlx::query_as("select data from auth_tokens where token_hash = $1 and kind = 'mcp_consent' and used_at_ms is null and expires_at_ms > $2")
        .bind(hash_token(&q.token))
        .bind(st.clock.now_ms())
        .fetch_optional(&st.db)
        .await?;
    let data = row.ok_or_else(|| ApiError::invalid("lien expiré"))?.0;
    let rid: Uuid = data["request_id"].as_str().and_then(|s| s.parse().ok()).ok_or_else(|| ApiError::invalid("lien"))?;
    let (name, scope): (String, String) = sqlx::query_as("select c.client_name, r.scope from mcp_auth_requests r join mcp_clients c on c.client_id = r.client_id where r.request_id = $1")
        .bind(rid)
        .fetch_one(&st.db)
        .await?;
    let write = scope.contains("notes.write");
    Ok(Html(format!(
        "<!doctype html><html lang=\"fr\"><meta charset=\"utf-8\"><title>Autoriser</title><body style=\"font-family:system-ui;max-width:460px;margin:48px auto\">\
<h1>Autoriser « {} » ?</h1><p>Lecture de vos notes et transcriptions{}.</p><form method=\"post\" action=\"/v1/mcp/oauth/approve\">\
<input type=\"hidden\" name=\"token\" value=\"{}\">{}<p><button name=\"decision\" value=\"approve\">Autoriser</button> <button name=\"decision\" value=\"deny\">Refuser</button></p></form></body></html>",
        esc(&name),
        if write { " ; création de notes si vous cochez la case" } else { "" },
        esc(&q.token),
        if write { "<p><label><input type=\"checkbox\" name=\"allow_write\" value=\"true\"> Permettre la création de notes</label></p>" } else { "" }
    )))
}

#[derive(Deserialize)]
struct ApproveForm {
    token: String,
    decision: String,
    allow_write: Option<String>,
}

async fn approve_submit(State(st): State<AppState>, Form(f): Form<ApproveForm>) -> ApiResult<Response> {
    let (email, _, data) = crate::auth::routes::consume_auth_token(&st, "mcp_consent", &f.token).await?;
    let user: Uuid = sqlx::query_scalar("select user_id from users where email = $1 and deleted_at_ms is null").bind(&email).fetch_one(&st.db).await?;
    let rid: Uuid = data["request_id"].as_str().and_then(|s| s.parse().ok()).ok_or_else(|| ApiError::invalid("lien"))?;
    let redirect = issue_code(&st, rid, user, f.decision == "approve", Some(f.allow_write.as_deref() == Some("true"))).await?;
    Ok(Redirect::to(&redirect).into_response())
}

#[derive(Deserialize)]
struct TokenForm {
    grant_type: String,
    code: Option<String>,
    code_verifier: Option<String>,
    client_id: Option<String>,
    redirect_uri: Option<String>,
    refresh_token: Option<String>,
}

fn oauth_error(code: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": code }))).into_response()
}

async fn issue_tokens(st: &AppState, app: Option<Uuid>, user: Uuid, client: &str, scope: &str) -> ApiResult<Value> {
    let access = format!("emcp.{}", random_token());
    let refresh = format!("emcr.{}", random_token());
    let now = st.clock.now_ms();
    match app {
        Some(id) => {
            sqlx::query("update connected_apps set token_hash = $2, refresh_hash = $3, expires_at_ms = $4 where app_id = $1")
                .bind(id)
                .bind(hash_token(&access))
                .bind(hash_token(&refresh))
                .bind(now + ACCESS_TTL_MS)
                .execute(&st.db)
                .await?;
        }
        None => {
            let name: Option<String> = sqlx::query_scalar("select client_name from mcp_clients where client_id = $1").bind(client).fetch_optional(&st.db).await?;
            sqlx::query(
                "insert into connected_apps (app_id, user_id, client_name, scopes, token_hash, refresh_hash, expires_at_ms, client_id, created_at_ms) values ($1,$2,$3,$4,$5,$6,$7,$8,$9)",
            )
            .bind(new_id())
            .bind(user)
            .bind(name.unwrap_or_else(|| client.to_string()))
            .bind(scope)
            .bind(hash_token(&access))
            .bind(hash_token(&refresh))
            .bind(now + ACCESS_TTL_MS)
            .bind(client)
            .bind(now)
            .execute(&st.db)
            .await?;
        }
    }
    Ok(json!({ "access_token": access, "token_type": "Bearer", "expires_in": ACCESS_TTL_MS / 1000, "refresh_token": refresh, "scope": scope }))
}

async fn token(State(st): State<AppState>, Form(f): Form<TokenForm>) -> ApiResult<Response> {
    match f.grant_type.as_str() {
        "authorization_code" => {
            let (Some(code), Some(verifier)) = (f.code, f.code_verifier) else { return Ok(oauth_error("invalid_request")) };
            let row: Option<(Uuid, String, String, Option<String>, String)> = sqlx::query_as(
                "update oauth_codes set used_at_ms = $2 where code_hash = $1 and used_at_ms is null and expires_at_ms > $2 and client_id like 'mcp:%'
                 returning user_id, client_id, redirect_uri, code_challenge, scope",
            )
            .bind(hash_token(&code))
            .bind(st.clock.now_ms())
            .fetch_optional(&st.db)
            .await?;
            let Some((user, client, redirect, challenge, scope)) = row else { return Ok(oauth_error("invalid_grant")) };
            let client = client.trim_start_matches("mcp:").to_string();
            if f.client_id.as_deref().is_some_and(|c| c != client)
                || f.redirect_uri.as_deref().is_some_and(|r| r != redirect)
                || challenge.as_deref() != Some(crate::auth::oidc::pkce_challenge(&verifier).as_str())
            {
                return Ok(oauth_error("invalid_grant"));
            }
            Ok(Json(issue_tokens(&st, None, user, &client, &scope).await?).into_response())
        }
        "refresh_token" => {
            let Some(rt) = f.refresh_token else { return Ok(oauth_error("invalid_request")) };
            let row: Option<(Uuid, Uuid, String, Option<String>)> =
                sqlx::query_as("select app_id, user_id, scopes, client_id from connected_apps where refresh_hash = $1 and revoked_at_ms is null").bind(hash_token(&rt)).fetch_optional(&st.db).await?;
            let Some((app, user, scope, client)) = row else { return Ok(oauth_error("invalid_grant")) };
            Ok(Json(issue_tokens(&st, Some(app), user, client.as_deref().unwrap_or(""), &scope).await?).into_response())
        }
        _ => Ok(oauth_error("unsupported_grant_type")),
    }
}

#[derive(Deserialize)]
struct RevokeForm {
    token: String,
}

async fn revoke_token(State(st): State<AppState>, Form(f): Form<RevokeForm>) -> ApiResult<StatusCode> {
    let h = hash_token(&f.token);
    sqlx::query("update connected_apps set revoked_at_ms = $2 where (token_hash = $1 or refresh_hash = $1) and revoked_at_ms is null").bind(h).bind(st.clock.now_ms()).execute(&st.db).await?;
    Ok(StatusCode::OK)
}

async fn connected_apps(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(Uuid, String, String, i64, Option<i64>)> =
        sqlx::query_as("select app_id, client_name, scopes, created_at_ms, last_used_ms from connected_apps where user_id = $1 and revoked_at_ms is null order by created_at_ms")
            .bind(user.user_id)
            .fetch_all(&st.db)
            .await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "app_id": r.0, "name": r.1, "scopes": r.2, "created_at_ms": r.3, "last_used_ms": r.4 })).collect::<Vec<_>>() })))
}

async fn revoke_app(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    sqlx::query("update connected_apps set revoked_at_ms = $3 where app_id = $1 and user_id = $2").bind(id).bind(user.user_id).bind(st.clock.now_ms()).execute(&st.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Routeur (OAuth, découverte, applications connectées, point MCP).
pub fn router(st: &AppState) -> Router<AppState> {
    let host = url::Url::parse(&st.cfg.public_url).ok().and_then(|u| u.host_str().map(String::from));
    let mut hosts = vec!["localhost".to_string(), "127.0.0.1".to_string(), "::1".to_string()];
    hosts.extend(host);
    let mut cfg = StreamableHttpServerConfig::default();
    cfg.legacy_session_mode = false;
    cfg.json_response = true;
    cfg.allowed_hosts = hosts;
    let app = st.clone();
    let svc = StreamableHttpService::new(move || Ok(DowzeNoteMcp { st: app.clone() }), Arc::new(LocalSessionManager::default()), cfg);
    let mcp = Router::new().route_service("/v1/mcp", svc).layer(axum::middleware::from_fn_with_state(st.clone(), mcp_auth));
    Router::new()
        .route("/.well-known/oauth-protected-resource", get(protected_resource))
        .route("/.well-known/oauth-protected-resource/v1/mcp", get(protected_resource))
        .route("/.well-known/oauth-authorization-server", get(authorization_server))
        .route("/v1/mcp/oauth/register", post(register))
        .route("/v1/mcp/oauth/authorize", get(authorize))
        .route("/v1/mcp/oauth/consent", post(consent))
        .route("/v1/mcp/oauth/email", post(email_link))
        .route("/v1/mcp/oauth/approve", get(approve_page).post(approve_submit))
        .route("/v1/mcp/oauth/token", post(token))
        .route("/v1/mcp/oauth/revoke", post(revoke_token))
        .route("/v1/me/connected-apps", get(connected_apps))
        .route("/v1/me/connected-apps/{id}", delete(revoke_app))
        .merge(mcp)
}
