//! Chat (§13.3) sur une note ou sur toute la bibliothèque, en flux SSE, avec outils soumis à
//! l'approbation de l'utilisateur.
//!
//! Déroulé : `POST …/turns` (tour `user`) → flux SSE `delta`… Si le modèle appelle un outil :
//!
//! * outil **automatique** (`search_notes`, titres et extraits seulement) : exécuté par le
//!   serveur, résultat diffusé (`tool_result`), la génération continue ;
//! * outil **soumis à approbation** : événement `tool_call {tool_call_id, tool, args,
//!   executor}` puis `done {stop_reason: "tool_call", pending}`. Le client demande
//!   Autoriser / Refuser puis envoie un tour `tool_result {tool_call_id, approved, text?}` :
//!   - `executor: "server"` (`read_note`, `create_note`) : exécuté par le serveur si approuvé ;
//!   - `executor: "client"` (`open_note`, `start_recording`, `open_learn`) : exécuté par le
//!     client, qui renvoie le résultat dans `text`.
//!
//!   Quand tous les appels en attente ont une réponse, le serveur reprend la génération dans
//!   le flux SSE de cette requête.
//!
//! Annulation : fermeture du flux par le client ou `POST …/cancel` ; la génération en cours est
//! abandonnée (requête au modèle interrompue) et le texte partiel est gardé, marqué `cancelled`.
//! Quatre pièces jointes (images) au plus par message.

use std::convert::Infallible;
use std::sync::LazyLock;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine as _;
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use super::provider::{AiError, AiEvent, AiRequest, Tier, ToolSpec};
use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::library::require_note_role;
use crate::util::{new_id, JsonBody, Role};
use crate::AppState;

/// Pièces jointes au plus par message.
pub const MAX_ATTACHMENTS: usize = 4;
/// Itérations au plus (appels d'outils automatiques) par requête.
const MAX_STEPS: usize = 6;

/// Générations en cours par fil (annulation explicite).
static ACTIVE: LazyLock<DashMap<Uuid, CancellationToken>> = LazyLock::new(DashMap::new);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// Exécuté par le serveur sans approbation (lecture de titres seulement).
    Auto,
    /// Exécuté par le serveur après approbation.
    Server,
    /// Exécuté par le client après approbation.
    Client,
}

struct ChatTool {
    name: &'static str,
    description: &'static str,
    params: &'static [(&'static str, &'static str)],
    mode: Mode,
    library_only: bool,
}

const TOOLS: &[ChatTool] = &[
    ChatTool { name: "search_notes", description: "Cherche dans les notes de l'utilisateur (titres et extraits). Ne lit pas le contenu complet.", params: &[("query", "Mots recherchés")], mode: Mode::Auto, library_only: true },
    ChatTool { name: "read_note", description: "Lit le contenu complet d'une note (demande l'accord de l'utilisateur).", params: &[("note_id", "Identifiant de la note")], mode: Mode::Server, library_only: true },
    ChatTool { name: "create_note", description: "Crée une nouvelle note avec un titre et un contenu Markdown (demande l'accord de l'utilisateur).", params: &[("title", "Titre"), ("content", "Contenu Markdown")], mode: Mode::Server, library_only: false },
    ChatTool { name: "open_note", description: "Ouvre une note dans l'application (demande l'accord de l'utilisateur).", params: &[("note_id", "Identifiant de la note")], mode: Mode::Client, library_only: true },
    ChatTool { name: "start_recording", description: "Démarre un enregistrement audio dans la note ouverte (demande l'accord de l'utilisateur).", params: &[], mode: Mode::Client, library_only: false },
    ChatTool { name: "open_learn", description: "Ouvre le panneau Learn (quiz, cartes) d'une note (demande l'accord de l'utilisateur).", params: &[("note_id", "Identifiant de la note")], mode: Mode::Client, library_only: false },
];

fn tool(name: &str) -> Option<&'static ChatTool> {
    TOOLS.iter().find(|t| t.name == name)
}

fn tool_specs(scope: &str) -> Vec<ToolSpec> {
    TOOLS
        .iter()
        .filter(|t| scope == "library" || !t.library_only)
        .map(|t| {
            let props: serde_json::Map<String, Value> = t.params.iter().map(|(k, d)| (k.to_string(), json!({ "type": "string", "description": d }))).collect();
            let required: Vec<&str> = t.params.iter().map(|(k, _)| *k).collect();
            ToolSpec {
                name: t.name.into(),
                description: t.description.into(),
                input_schema: json!({ "type": "object", "properties": props, "required": required, "additionalProperties": false }),
            }
        })
        .collect()
}

fn mode_str(m: Mode) -> &'static str {
    match m {
        Mode::Auto => "auto",
        Mode::Server => "server",
        Mode::Client => "client",
    }
}

// ---------------------------------------------------------------- fils

#[derive(Deserialize)]
struct ThreadBody {
    scope: String,
    note_id: Option<Uuid>,
}

async fn list_threads(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(Uuid, String, String, Option<Uuid>, i64, i64)> = sqlx::query_as(
        "select t.thread_id, t.title, t.scope, t.note_id, (select count(*) from chat_turns c where c.thread_id = t.thread_id), t.updated_at_ms
         from chat_threads t where t.user_id = $1 order by t.updated_at_ms desc limit 200",
    )
    .bind(user.user_id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "thread_id": r.0, "title": r.1, "scope": r.2, "note_id": r.3, "turns": r.4, "updated_at_ms": r.5 })).collect::<Vec<_>>() })))
}

async fn create_thread(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ThreadBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    crate::entitlements::require_ai(&st, user.user_id, "ai_chat").await?;
    if b.scope == "note" {
        require_note_role(&st.db, user.user_id, b.note_id.ok_or_else(|| ApiError::invalid("note_id"))?, Role::Viewer).await?;
    } else if b.scope != "library" {
        return Err(ApiError::invalid("scope ∈ note|library"));
    }
    let id = new_id();
    let now = st.clock.now_ms();
    sqlx::query("insert into chat_threads (thread_id, user_id, scope, note_id, created_at_ms, updated_at_ms) values ($1,$2,$3,$4,$5,$5)")
        .bind(id)
        .bind(user.user_id)
        .bind(&b.scope)
        .bind(b.note_id)
        .bind(now)
        .execute(&st.db)
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "thread_id": id }))))
}

async fn get_thread(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    let t: Option<(String, String, Option<Uuid>)> = sqlx::query_as("select title, scope, note_id from chat_threads where thread_id = $1 and user_id = $2").bind(id).bind(user.user_id).fetch_optional(&st.db).await?;
    let (title, scope, note) = t.ok_or_else(ApiError::not_found)?;
    let turns = load_turns(&st, id).await?;
    Ok(Json(json!({ "thread_id": id, "title": title, "scope": scope, "note_id": note, "active": ACTIVE.contains_key(&id),
        "turns": turns.iter().map(|t| json!({ "turn_index": t.0, "role": t.1, "content": t.2, "created_at_ms": t.3 })).collect::<Vec<_>>() })))
}

async fn delete_thread(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    if let Some((_, t)) = ACTIVE.remove(&id) {
        t.cancel();
    }
    sqlx::query("delete from chat_threads where thread_id = $1 and user_id = $2").bind(id).bind(user.user_id).execute(&st.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn cancel(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    let own: bool = sqlx::query_scalar("select exists(select 1 from chat_threads where thread_id = $1 and user_id = $2)").bind(id).bind(user.user_id).fetch_one(&st.db).await?;
    match (own, ACTIVE.get(&id)) {
        (true, Some(t)) => {
            t.cancel();
            Ok(StatusCode::NO_CONTENT)
        }
        _ => Err(ApiError::not_found()),
    }
}

type Turn = (i32, String, Value, i64);

async fn load_turns(st: &AppState, thread: Uuid) -> ApiResult<Vec<Turn>> {
    Ok(sqlx::query_as("select turn_index, role, content, created_at_ms from chat_turns where thread_id = $1 order by turn_index").bind(thread).fetch_all(&st.db).await?)
}

/// Ajoute un tour à l'indice suivant ; renvoie l'indice.
async fn append_turn(st: &AppState, thread: Uuid, role: &str, content: Value) -> ApiResult<i32> {
    let i: i32 = sqlx::query_scalar(
        "insert into chat_turns (thread_id, turn_index, role, content, created_at_ms)
         values ($1, (select coalesce(max(turn_index), -1) + 1 from chat_turns where thread_id = $1), $2, $3, $4) returning turn_index",
    )
    .bind(thread)
    .bind(role)
    .bind(content)
    .bind(st.clock.now_ms())
    .fetch_one(&st.db)
    .await?;
    sqlx::query("update chat_threads set updated_at_ms = $2 where thread_id = $1").bind(thread).bind(st.clock.now_ms()).execute(&st.db).await?;
    Ok(i)
}

/// Appels d'outils du dernier tour de l'assistant encore sans réponse.
fn unanswered(turns: &[Turn]) -> Vec<(String, String, Value)> {
    let Some(pos) = turns.iter().rposition(|t| t.1 == "assistant") else { return Vec::new() };
    let answered: Vec<&str> = turns[pos + 1..].iter().filter(|t| t.1 == "tool_result").filter_map(|t| t.2["tool_call_id"].as_str()).collect();
    turns[pos]
        .2["blocks"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|b| b["type"] == "tool_use")
        .map(|b| (b["id"].as_str().unwrap_or("").to_string(), b["name"].as_str().unwrap_or("").to_string(), b["input"].clone()))
        .filter(|(id, _, _)| !answered.contains(&id.as_str()))
        .collect()
}

fn media_type(b: &[u8]) -> &'static str {
    if b.starts_with(b"\x89PNG") {
        "image/png"
    } else if b.starts_with(b"GIF8") {
        "image/gif"
    } else if b.len() > 12 && &b[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "image/jpeg"
    }
}

/// Messages de l'API depuis les tours stockés (chaque `tool_use` reçoit un `tool_result`).
async fn build_messages(st: &AppState, turns: &[Turn]) -> ApiResult<Vec<Value>> {
    let mut msgs: Vec<Value> = Vec::new();
    let mut open_tools: Vec<String> = Vec::new();
    let push_user = |msgs: &mut Vec<Value>, blocks: Vec<Value>| match msgs.last_mut() {
        Some(m) if m["role"] == "user" => {
            if let Some(a) = m["content"].as_array_mut() {
                a.extend(blocks);
            }
        }
        _ => msgs.push(json!({ "role": "user", "content": blocks })),
    };
    for (_, role, c, _) in turns {
        match role.as_str() {
            "assistant" => {
                let blocks: Vec<Value> = c["blocks"].as_array().cloned().unwrap_or_default().into_iter().filter(|b| !(b["type"] == "text" && b["text"].as_str().is_some_and(str::is_empty))).collect();
                if blocks.is_empty() {
                    continue;
                }
                open_tools = blocks.iter().filter(|b| b["type"] == "tool_use").filter_map(|b| b["id"].as_str().map(String::from)).collect();
                msgs.push(json!({ "role": "assistant", "content": blocks }));
            }
            "tool_result" => {
                let id = c["tool_call_id"].as_str().unwrap_or("").to_string();
                open_tools.retain(|x| *x != id);
                push_user(&mut msgs, vec![json!({ "type": "tool_result", "tool_use_id": id, "content": c["text"].as_str().unwrap_or(""), "is_error": c["is_error"].as_bool().unwrap_or(false) })]);
            }
            _ => {
                // Appels laissés sans réponse avant un nouveau message : refus implicite.
                let pending: Vec<Value> = open_tools
                    .drain(..)
                    .map(|id| json!({ "type": "tool_result", "tool_use_id": id, "content": "Sans réponse de l'utilisateur.", "is_error": true }))
                    .collect();
                let mut blocks = pending;
                for sha in c["attachments"].as_array().cloned().unwrap_or_default() {
                    let Some(sha) = sha.as_str() else { continue };
                    if let Ok(bytes) = st.store.get(&crate::storage::asset_key(sha)).await {
                        blocks.push(json!({ "type": "image", "source": { "type": "base64", "media_type": media_type(&bytes),
                            "data": base64::engine::general_purpose::STANDARD.encode(&bytes) } }));
                    }
                }
                let mut text = c["text"].as_str().unwrap_or("").to_string();
                if let Some(sel) = c["context"]["selection"].as_str() {
                    text = format!("{text}\n\n<selection>\n{sel}\n</selection>");
                }
                blocks.push(json!({ "type": "text", "text": text }));
                push_user(&mut msgs, blocks);
            }
        }
    }
    Ok(msgs)
}

async fn system_prompt(st: &AppState, user: Uuid, scope: &str, note: Option<Uuid>) -> ApiResult<String> {
    let base = "Tu es l'assistant de Dowze Note, une application de prise de notes. Réponds à partir des notes de l'utilisateur ; dis-le clairement si l'information n'y est pas. \
                Les outils qui lisent une note, créent une note ou agissent dans l'application demandent l'accord de l'utilisateur : propose-les quand c'est utile.";
    Ok(match (scope, note) {
        ("note", Some(n)) => {
            let (text, _) = super::learn::note_text(st, n).await?;
            format!("{base}\n\n<note id=\"{n}\">\n{}\n</note>", text.chars().take(300_000).collect::<String>())
        }
        _ => {
            let titles: Vec<(Uuid, String)> = sqlx::query_as(
                "select n.note_id, n.title from notes n join workspace_members wm on wm.workspace_id = n.workspace_id and wm.user_id = $1
                 where n.purged_at_ms is null and n.trashed_at_ms is null order by n.updated_at_ms desc limit 200",
            )
            .bind(user)
            .fetch_all(&st.db)
            .await?;
            let list = titles.iter().map(|(i, t)| format!("- {t} ({i})")).collect::<Vec<_>>().join("\n");
            format!("{base}\n\nNotes récentes de l'utilisateur :\n{list}")
        }
    })
}

/// Recherche de titres et d'extraits parmi les notes visibles.
pub async fn search_titles(st: &AppState, user: Uuid, query: &str, limit: i64) -> ApiResult<Vec<(Uuid, String, Option<String>)>> {
    let pat = format!("%{}%", query.trim().replace(['%', '_'], ""));
    Ok(sqlx::query_as(
        "select n.note_id, n.title, max(substr(si.content, greatest(1, strpos(lower(si.content), lower($3)) - 60), 160))
         from notes n left join search_indexes si on si.note_id = n.note_id
         where n.purged_at_ms is null and note_role($1, n.note_id) is not null and (n.title ilike $2 or si.content ilike $2)
         group by n.note_id, n.title limit $4",
    )
    .bind(user)
    .bind(&pat)
    .bind(query.trim())
    .bind(limit)
    .fetch_all(&st.db)
    .await?)
}

/// Crée une note dans l'espace privé avec un contenu texte (outil `create_note`, MCP).
pub async fn create_text_note(st: &AppState, user: Uuid, title: &str, content: &str) -> ApiResult<Uuid> {
    let ws: Uuid = sqlx::query_scalar("select workspace_id from workspaces where owner_id = $1 and kind = 'private'").bind(user).fetch_one(&st.db).await?;
    let id = new_id();
    crate::library::create_note(st, user, id, ws, None, title, st.clock.now_ms()).await?;
    if !content.is_empty() {
        super::learn::append_text_page(st, id, content.to_string()).await?;
    }
    Ok(id)
}

/// Exécute un outil côté serveur : `(texte du résultat, erreur, note citée)`.
async fn run_server_tool(st: &AppState, user: Uuid, name: &str, input: &Value) -> (String, bool, Option<Uuid>) {
    match name {
        "search_notes" => match search_titles(st, user, input["query"].as_str().unwrap_or(""), 10).await {
            Ok(rows) if rows.is_empty() => ("Aucune note trouvée.".into(), false, None),
            Ok(rows) => (rows.iter().map(|(i, t, s)| format!("{i} — {t}{}", s.as_ref().map(|s| format!(" — …{s}…")).unwrap_or_default())).collect::<Vec<_>>().join("\n"), false, None),
            Err(e) => (format!("Recherche impossible : {}", e.code), true, None),
        },
        "read_note" => {
            let Some(n) = input["note_id"].as_str().and_then(|s| s.parse::<Uuid>().ok()) else { return ("note_id invalide".into(), true, None) };
            if require_note_role(&st.db, user, n, Role::Viewer).await.is_err() {
                return ("Note introuvable.".into(), true, None);
            }
            match super::learn::note_text(st, n).await {
                Ok((t, _)) => (t.chars().take(30_000).collect(), false, Some(n)),
                Err(_) => ("Lecture impossible.".into(), true, None),
            }
        }
        "create_note" => {
            let title = input["title"].as_str().unwrap_or("Note").chars().take(200).collect::<String>();
            match create_text_note(st, user, &title, input["content"].as_str().unwrap_or("")).await {
                Ok(id) => (format!("Note créée : {id}"), false, Some(id)),
                Err(e) => (format!("Création impossible : {}", e.code), true, None),
            }
        }
        other => (format!("Outil {other} inconnu."), true, None),
    }
}

// ---------------------------------------------------------------- tours

#[derive(Deserialize)]
struct TurnBody {
    turn_index: i32,
    role: String,
    text: Option<String>,
    #[serde(default)]
    attachments: Vec<String>,
    tool_call_id: Option<String>,
    approved: Option<bool>,
    context: Option<Value>,
}

fn sse(ev: &str, data: Value) -> Result<Event, Infallible> {
    Ok(Event::default().event(ev).data(data.to_string()))
}

async fn post_turn(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<TurnBody>) -> ApiResult<Response> {
    let ent = crate::entitlements::require_ai(&st, user.user_id, "ai_chat").await?;
    let t: Option<(String, Option<Uuid>)> = sqlx::query_as("select scope, note_id from chat_threads where thread_id = $1 and user_id = $2").bind(id).bind(user.user_id).fetch_optional(&st.db).await?;
    let (scope, note) = t.ok_or_else(ApiError::not_found)?;
    if ACTIVE.contains_key(&id) {
        return Err(ApiError::conflict("conflict_retry", "génération déjà en cours sur ce fil").retry_after(1000));
    }
    let turns = load_turns(&st, id).await?;
    let next = turns.last().map_or(0, |t| t.0 + 1);
    if b.turn_index != next {
        return Err(ApiError::conflict("turn_conflict", "tour déjà écrit par un autre appareil").with_details(json!({ "expected_turn_index": next })));
    }
    let pending = unanswered(&turns);
    match b.role.as_str() {
        "user" => {
            if b.attachments.len() > MAX_ATTACHMENTS {
                return Err(ApiError::invalid(format!("{MAX_ATTACHMENTS} pièces jointes au plus par message")));
            }
            for sha in &b.attachments {
                let ok: bool = sqlx::query_scalar("select exists(select 1 from assets where sha512 = $1 and created_by = $2 and state = 'available')")
                    .bind(sha)
                    .bind(user.user_id)
                    .fetch_one(&st.db)
                    .await?;
                if !ok {
                    return Err(ApiError::invalid("pièce jointe inconnue"));
                }
            }
            crate::entitlements::consume(&st, &ent, user.user_id, "ai_actions", 1).await?;
            for (tid, name, _) in &pending {
                append_turn(&st, id, "tool_result", json!({ "tool_call_id": tid, "tool": name, "approved": false, "text": "Sans réponse de l'utilisateur.", "is_error": true })).await?;
            }
            append_turn(&st, id, "user", json!({ "text": b.text, "attachments": b.attachments, "context": b.context })).await?;
            if next == 0 {
                let title: String = b.text.clone().unwrap_or_default().chars().take(60).collect();
                sqlx::query("update chat_threads set title = $2 where thread_id = $1").bind(id).bind(title).execute(&st.db).await?;
            }
        }
        "tool_result" => {
            let call = b.tool_call_id.as_deref().ok_or_else(|| ApiError::invalid("tool_call_id"))?;
            let (_, name, input) = pending.iter().find(|(t, _, _)| t == call).cloned().ok_or_else(|| ApiError::conflict("turn_conflict", "appel d'outil inconnu ou déjà traité"))?;
            let spec = tool(&name).ok_or_else(|| ApiError::invalid("outil inconnu"))?;
            let approved = b.approved.ok_or_else(|| ApiError::invalid("approved requis"))?;
            let (text, is_error) = match (approved, spec.mode) {
                (false, _) => ("L'utilisateur a refusé cette action.".to_string(), true),
                (true, Mode::Client) => (b.text.clone().ok_or_else(|| ApiError::invalid("text requis : résultat de l'outil exécuté par le client"))?, false),
                (true, _) => {
                    let (t, e, _) = run_server_tool(&st, user.user_id, &name, &input).await;
                    (t, e)
                }
            };
            append_turn(&st, id, "tool_result", json!({ "tool_call_id": call, "tool": name, "approved": approved, "text": text, "is_error": is_error, "executor": mode_str(spec.mode) })).await?;
            let still: Vec<String> = pending.iter().filter(|(t, _, _)| t != call).map(|(t, _, _)| t.clone()).collect();
            if !still.is_empty() {
                let next = next + 1;
                let events = vec![
                    sse("tool_result", json!({ "tool_call_id": call, "approved": approved, "is_error": is_error })),
                    sse("done", json!({ "stop_reason": "awaiting_tools", "pending": still, "next_turn_index": next })),
                ];
                return Ok(Sse::new(futures::stream::iter(events)).into_response());
            }
        }
        _ => return Err(ApiError::invalid("role ∈ user|tool_result")),
    }

    let token = CancellationToken::new();
    ACTIVE.insert(id, token.clone());
    let (tx, rx) = mpsc::channel::<Result<Event, Infallible>>(128);
    let st2 = st.clone();
    tokio::spawn(async move {
        let r = generate(&st2, user.user_id, id, &scope, note, &tx, &token).await;
        if let Err(e) = r {
            let _ = tx.send(sse("error", json!({ "code": e.code, "retryable": e.retryable }))).await;
        }
        ACTIVE.remove(&id);
    });
    Ok(Sse::new(ReceiverStream::new(rx)).keep_alive(KeepAlive::default()).into_response())
}

/// Boucle de génération : modèle, outils automatiques, arrêt sur un outil à approuver.
async fn generate(st: &AppState, user: Uuid, thread: Uuid, scope: &str, note: Option<Uuid>, tx: &mpsc::Sender<Result<Event, Infallible>>, token: &CancellationToken) -> ApiResult<()> {
    let system = system_prompt(st, user, scope, note).await?;
    let tools = tool_specs(scope);
    for _ in 0..MAX_STEPS {
        let turns = load_turns(st, thread).await?;
        let messages = build_messages(st, &turns).await?;
        let req = AiRequest { task: "chat".into(), tier: Tier::Main, system: system.clone(), messages, tools: tools.clone(), json_schema: None, max_tokens: 8_000, item_count: None };
        let (etx, mut erx) = mpsc::channel::<AiEvent>(256);
        // Futur possédé : l'abandonner interrompt réellement la requête au modèle.
        let mut fut = st.ai.complete(req, Some(etx));
        let mut partial = String::new();
        let mut client_gone = false;
        let outcome = loop {
            tokio::select! {
                r = &mut fut => break Some(r),
                Some(ev) = erx.recv() => {
                    if let AiEvent::TextDelta(t) = ev {
                        partial.push_str(&t);
                        if tx.send(sse("delta", json!({ "text": t }))).await.is_err() {
                            client_gone = true;
                            break None;
                        }
                    }
                }
                _ = tx.closed() => {
                    client_gone = true;
                    break None;
                }
                _ = token.cancelled() => break None,
            }
        };
        let Some(result) = outcome else {
            // Annulation : la requête au modèle est abandonnée ; le texte partiel est conservé.
            drop(fut);
            metrics::counter!("dowze_note_chat_cancelled_total").increment(1);
            append_turn(st, thread, "assistant", json!({ "blocks": [{ "type": "text", "text": partial }], "cancelled": true })).await?;
            if !client_gone {
                let _ = tx.send(sse("error", json!({ "code": "cancelled", "retryable": false }))).await;
            }
            return Ok(());
        };
        while let Ok(ev) = erx.try_recv() {
            if let AiEvent::TextDelta(t) = ev {
                let _ = tx.send(sse("delta", json!({ "text": t }))).await;
            }
        }
        let resp = match result {
            Ok(r) => r,
            Err(AiError::Refused) => {
                let _ = tx.send(sse("error", json!({ "code": "not_enough_context", "retryable": false }))).await;
                return Ok(());
            }
            Err(e) => {
                tracing::warn!(error = ?e, "chat : modèle en échec");
                let _ = tx.send(sse("error", json!({ "code": "model_error", "retryable": true }))).await;
                return Ok(());
            }
        };
        let calls = resp.tool_uses();
        let needs_approval: Vec<&(String, String, Value)> = calls.iter().filter(|(_, n, _)| tool(n).is_none_or(|t| t.mode != Mode::Auto)).collect();
        let pending_ids: Vec<String> = needs_approval.iter().map(|c| c.0.clone()).collect();
        append_turn(st, thread, "assistant", json!({ "blocks": resp.content, "stop_reason": resp.stop_reason, "pending": pending_ids })).await?;
        if calls.is_empty() {
            if let Some(n) = note {
                let _ = tx.send(sse("citation", json!({ "note_id": n }))).await;
            }
            let next = load_turns(st, thread).await?.last().map_or(0, |t| t.0 + 1);
            let _ = tx.send(sse("done", json!({ "stop_reason": "end_turn", "next_turn_index": next }))).await;
            return Ok(());
        }
        for (cid, name, input) in &calls {
            match tool(name) {
                Some(t) if t.mode == Mode::Auto => {
                    let (text, is_error, cited) = run_server_tool(st, user, name, input).await;
                    append_turn(st, thread, "tool_result", json!({ "tool_call_id": cid, "tool": name, "approved": true, "text": text, "is_error": is_error, "executor": "auto" })).await?;
                    let _ = tx.send(sse("tool_result", json!({ "tool_call_id": cid, "tool": name, "is_error": is_error }))).await;
                    if let Some(c) = cited {
                        let _ = tx.send(sse("citation", json!({ "note_id": c }))).await;
                    }
                }
                Some(t) => {
                    let _ = tx.send(sse("tool_call", json!({ "tool_call_id": cid, "tool": name, "args": input, "executor": mode_str(t.mode), "needs_approval": true }))).await;
                }
                None => {
                    append_turn(st, thread, "tool_result", json!({ "tool_call_id": cid, "tool": name, "approved": false, "text": "Outil inconnu.", "is_error": true })).await?;
                }
            }
        }
        if !pending_ids.is_empty() {
            let next = load_turns(st, thread).await?.last().map_or(0, |t| t.0 + 1);
            let _ = tx.send(sse("done", json!({ "stop_reason": "tool_call", "pending": pending_ids, "next_turn_index": next }))).await;
            return Ok(());
        }
    }
    let _ = tx.send(sse("done", json!({ "stop_reason": "max_steps" }))).await;
    Ok(())
}

async fn attachment(State(st): State<AppState>, user: AuthUser, body: Bytes) -> ApiResult<Json<Value>> {
    let ent = crate::entitlements::require_ai(&st, user.user_id, "ai_chat").await?;
    if body.len() > 20 << 20 {
        return Err(ApiError::too_large("asset_too_large"));
    }
    let is_image = body.starts_with(b"\x89PNG") || body.starts_with(b"\xff\xd8\xff") || (body.len() > 12 && &body[8..12] == b"WEBP") || body.starts_with(b"GIF8");
    if !is_image {
        return Err(ApiError::unprocessable("invalid_request", "image attendue"));
    }
    crate::entitlements::consume(&st, &ent, user.user_id, "ai_question_uploads", 1).await?;
    let sha = crate::storage::sha512_hex(&body);
    let size = body.len() as i64;
    let mime = media_type(&body);
    st.store.put(&crate::storage::asset_key(&sha), body).await?;
    sqlx::query(
        "insert into assets (sha512, size_bytes, mime, state, object_key, created_by, created_at_ms, available_at_ms) values ($1,$2,$3,'available',$4,$5,$6,$6)
         on conflict (sha512) do nothing",
    )
    .bind(&sha)
    .bind(size)
    .bind(mime)
    .bind(crate::storage::asset_key(&sha))
    .bind(user.user_id)
    .bind(st.clock.now_ms())
    .execute(&st.db)
    .await?;
    Ok(Json(json!({ "sha512": sha })))
}

async fn library_index(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let n: i64 = sqlx::query_scalar(
        "select count(distinct n.note_id) from notes n join workspace_members wm on wm.workspace_id = n.workspace_id and wm.user_id = $1 where n.purged_at_ms is null",
    )
    .bind(user.user_id)
    .fetch_one(&st.db)
    .await?;
    Ok(Json(json!({ "state": "ready", "indexed_notes": n })))
}

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/chat/threads", get(list_threads).post(create_thread))
        .route("/v1/chat/threads/{id}", get(get_thread).delete(delete_thread))
        .route("/v1/chat/threads/{id}/turns", post(post_turn))
        .route("/v1/chat/threads/{id}/cancel", post(cancel))
        .route("/v1/chat/threads/{id}/attachments", post(attachment).layer(DefaultBodyLimit::max(21 << 20)))
        .route("/v1/chat/library-index", get(library_index))
}
