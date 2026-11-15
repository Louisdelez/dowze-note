//! Bibliothèque (§4) : lecture complète, deltas par séquence utilisateur, mutations
//! idempotentes avec arbitrage « dernier écrivain gagnant » par champ.

use std::collections::{BTreeSet, HashMap};

use axum::extract::{Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use nb_proto::{FolderKind, LibraryItem, LibraryMutation, LibraryRemoval, LinkShare, MutationKind, MutationResult, MutationStatus, WireError};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::bus::{BusEvent, NoteEvent, UserEvent};
use crate::error::{ApiError, ApiResult};
use crate::util::{from_nb, to_nb, JsonBody, Role};
use crate::AppState;

/// Changements de bibliothèque à publier après validation : `(utilisateur, séquence)`.
pub type Touched = Vec<(Uuid, i64)>;

/// Enregistre un changement d'entité dans la séquence de chaque utilisateur concerné.
pub async fn touch(tx: &mut Transaction<'_, Postgres>, now: i64, entity_type: &str, entity_id: Uuid, users: &[Uuid]) -> sqlx::Result<Touched> {
    if users.is_empty() {
        return Ok(Vec::new());
    }
    let mut users: Vec<Uuid> = users.to_vec();
    users.sort();
    users.dedup();
    sqlx::query_as(
        "with u as (update users set library_seq = library_seq + 1 where user_id = any($1) returning user_id, library_seq)
         insert into library_log (user_id, seq, entity_type, entity_id, at_ms) select user_id, library_seq, $2, $3, $4 from u
         returning user_id, seq",
    )
    .bind(&users)
    .bind(entity_type)
    .bind(entity_id)
    .bind(now)
    .fetch_all(&mut **tx)
    .await
}

/// Publie `library.delta` aux utilisateurs touchés.
pub async fn publish(st: &AppState, touched: Touched) {
    let mut last: HashMap<Uuid, i64> = HashMap::new();
    for (u, s) in touched {
        let e = last.entry(u).or_insert(s);
        *e = (*e).max(s);
    }
    for (user_id, seq) in last {
        st.bus.publish(BusEvent::User { user_id, event: UserEvent::Library { seq: seq as u64 } }).await;
    }
}

/// Utilisateurs qui voient une note.
pub async fn note_audience<'e, E: sqlx::PgExecutor<'e>>(ex: E, note_id: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "select owner_id from notes where note_id = $1
         union select user_id from note_members where note_id = $1
         union select wm.user_id from workspace_members wm join notes n on n.workspace_id = wm.workspace_id where n.note_id = $1
         union select user_id from link_visits where note_id = $1",
    )
    .bind(note_id)
    .fetch_all(ex)
    .await
}

/// Membres d'un espace.
pub async fn workspace_audience<'e, E: sqlx::PgExecutor<'e>>(ex: E, ws: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar("select user_id from workspace_members where workspace_id = $1").bind(ws).fetch_all(ex).await
}

/// Rôle effectif sur une note (`None` = aucun accès ou note purgée).
pub async fn note_role<'e, E: sqlx::PgExecutor<'e>>(ex: E, user: Uuid, note: Uuid) -> sqlx::Result<Option<Role>> {
    let r: Option<String> = sqlx::query_scalar("select note_role($1, $2)").bind(user).bind(note).fetch_one(ex).await?;
    Ok(r.as_deref().and_then(Role::parse))
}

/// Rôle sur un espace.
pub async fn workspace_role<'e, E: sqlx::PgExecutor<'e>>(ex: E, user: Uuid, ws: Uuid) -> sqlx::Result<Option<Role>> {
    let r: Option<String> = sqlx::query_scalar(
        "select m.role from workspace_members m join workspaces w on w.workspace_id = m.workspace_id
         where m.workspace_id = $2 and m.user_id = $1 and w.deleted_at_ms is null",
    )
    .bind(user)
    .bind(ws)
    .fetch_optional(ex)
    .await?;
    Ok(r.as_deref().and_then(Role::parse))
}

/// Exige un rôle minimal sur une note ; 404 si aucun accès (ne révèle pas l'existence).
pub async fn require_note_role(db: &PgPool, user: Uuid, note: Uuid, min: Role) -> ApiResult<Role> {
    match note_role(db, user, note).await? {
        None => Err(ApiError::not_found()),
        Some(r) if r < min => Err(ApiError::forbidden()),
        Some(r) => Ok(r),
    }
}

// ---------------------------------------------------------------- lecture

const NOTE_COLS: &str = "n.note_id, n.workspace_id, n.folder_id, n.title, n.created_at_ms, n.updated_at_ms, n.trashed_at_ms, n.has_audio,
    n.owner_id, n.link_scope, n.link_role, n.thumbnail_rev, n.head_seq, coalesce(s.favorite, false) as favorite, s.last_opened_at_ms,
    note_role($1, n.note_id) as my_role";

fn note_json(r: &sqlx::postgres::PgRow) -> Value {
    json!({
        "note_id": r.get::<Uuid, _>("note_id"), "workspace_id": r.get::<Uuid, _>("workspace_id"),
        "folder_id": r.get::<Option<Uuid>, _>("folder_id"), "title": r.get::<String, _>("title"),
        "created_at_ms": r.get::<i64, _>("created_at_ms"), "updated_at_ms": r.get::<i64, _>("updated_at_ms"),
        "trashed_at_ms": r.get::<Option<i64>, _>("trashed_at_ms"), "favorite": r.get::<bool, _>("favorite"),
        "last_opened_at_ms": r.get::<Option<i64>, _>("last_opened_at_ms"), "has_audio": r.get::<bool, _>("has_audio"),
        "owner_id": r.get::<Uuid, _>("owner_id"), "my_role": r.get::<Option<String>, _>("my_role"),
        "link": { "scope": r.get::<String, _>("link_scope"), "role": r.get::<String, _>("link_role") },
        "thumbnail_rev": r.get::<i64, _>("thumbnail_rev"), "head_seq": r.get::<i64, _>("head_seq"),
    })
}

fn folder_json(r: &sqlx::postgres::PgRow) -> Value {
    json!({
        "folder_id": r.get::<Uuid, _>("folder_id"), "workspace_id": r.get::<Uuid, _>("workspace_id"),
        "parent_id": r.get::<Option<Uuid>, _>("parent_id"), "title": r.get::<String, _>("title"),
        "color": r.get::<Option<String>, _>("color"), "emoji": r.get::<Option<String>, _>("emoji"),
        "locked": r.get::<bool, _>("locked"), "sort_key": r.get::<String, _>("sort_key"), "kind": r.get::<String, _>("kind"),
        "trashed_at_ms": r.get::<Option<i64>, _>("trashed_at_ms"),
    })
}

fn workspace_json(r: &sqlx::postgres::PgRow) -> Value {
    json!({
        "workspace_id": r.get::<Uuid, _>("workspace_id"), "kind": r.get::<String, _>("kind"), "name": r.get::<String, _>("name"),
        "description": r.get::<Option<String>, _>("description"), "default_role": r.get::<String, _>("default_role"),
        "my_role": r.get::<String, _>("role"), "owner_id": r.get::<Uuid, _>("owner_id"),
    })
}

/// Notes visibles (toutes ou parmi `ids`).
pub async fn fetch_notes(db: &PgPool, user: Uuid, ids: Option<&[Uuid]>) -> sqlx::Result<Vec<Value>> {
    let rows = match ids {
        Some(ids) => {
            sqlx::query(&format!(
                "select {NOTE_COLS} from notes n left join note_user_state s on s.note_id = n.note_id and s.user_id = $1
                 where n.note_id = any($2) and n.purged_at_ms is null"
            ))
            .bind(user)
            .bind(ids)
            .fetch_all(db)
            .await?
        }
        None => {
            sqlx::query(&format!(
                "with cand as (
                    select n.note_id from notes n join workspace_members wm on wm.workspace_id = n.workspace_id and wm.user_id = $1
                    union select note_id from note_members where user_id = $1
                    union select note_id from link_visits where user_id = $1)
                 select {NOTE_COLS} from notes n join cand c on c.note_id = n.note_id
                 left join note_user_state s on s.note_id = n.note_id and s.user_id = $1
                 where n.purged_at_ms is null order by n.created_at_ms"
            ))
            .bind(user)
            .fetch_all(db)
            .await?
        }
    };
    Ok(rows.iter().filter(|r| r.get::<Option<String>, _>("my_role").is_some()).map(note_json).collect())
}

async fn fetch_folders(db: &PgPool, user: Uuid, ids: Option<&[Uuid]>) -> sqlx::Result<Vec<Value>> {
    let q = "select f.* from folders f join workspace_members m on m.workspace_id = f.workspace_id and m.user_id = $1
             join workspaces w on w.workspace_id = f.workspace_id and w.deleted_at_ms is null
             where ($2::uuid[] is null or f.folder_id = any($2)) order by f.sort_key";
    let rows = sqlx::query(q).bind(user).bind(ids).fetch_all(db).await?;
    Ok(rows.iter().map(folder_json).collect())
}

async fn fetch_workspaces(db: &PgPool, user: Uuid, ids: Option<&[Uuid]>) -> sqlx::Result<Vec<Value>> {
    let q = "select w.*, m.role from workspaces w join workspace_members m on m.workspace_id = w.workspace_id and m.user_id = $1
             where w.deleted_at_ms is null and ($2::uuid[] is null or w.workspace_id = any($2)) order by w.created_at_ms";
    let rows = sqlx::query(q).bind(user).bind(ids).fetch_all(db).await?;
    Ok(rows.iter().map(workspace_json).collect())
}

async fn current_seq(db: &PgPool, user: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar("select library_seq from users where user_id = $1").bind(user).fetch_one(db).await
}

async fn get_library(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let seq = current_seq(&st.db, user.user_id).await?;
    Ok(Json(json!({
        "seq": seq,
        "workspaces": fetch_workspaces(&st.db, user.user_id, None).await?,
        "folders": fetch_folders(&st.db, user.user_id, None).await?,
        "notes": fetch_notes(&st.db, user.user_id, None).await?,
    })))
}

/// Delta : `(from_seq, to_seq, upserts{workspaces,folders,notes}, removals[{type,id}])`.
pub struct Delta {
    /// Première séquence.
    pub from_seq: i64,
    /// Dernière séquence.
    pub to_seq: i64,
    /// Espaces.
    pub workspaces: Vec<Value>,
    /// Dossiers.
    pub folders: Vec<Value>,
    /// Notes.
    pub notes: Vec<Value>,
    /// Retraits `(type, id)`.
    pub removals: Vec<(String, Uuid)>,
}

/// Calcule le delta depuis `after_seq` ; `None` si la séquence est trop ancienne.
pub async fn compute_delta(db: &PgPool, user: Uuid, after_seq: i64) -> ApiResult<Option<Delta>> {
    let to_seq = current_seq(db, user).await?;
    if after_seq >= to_seq {
        return Ok(Some(Delta { from_seq: to_seq + 1, to_seq, workspaces: vec![], folders: vec![], notes: vec![], removals: vec![] }));
    }
    let min_seq: Option<i64> = sqlx::query_scalar("select min(seq) from library_log where user_id = $1").bind(user).fetch_one(db).await?;
    if after_seq < 0 || min_seq.is_none_or(|m| m > after_seq + 1) {
        return Ok(None);
    }
    let rows: Vec<(String, Uuid)> =
        sqlx::query_as("select distinct entity_type, entity_id from library_log where user_id = $1 and seq > $2 and seq <= $3")
            .bind(user)
            .bind(after_seq)
            .bind(to_seq)
            .fetch_all(db)
            .await?;
    let ids_of = |t: &str| -> Vec<Uuid> { rows.iter().filter(|(k, _)| k == t).map(|(_, id)| *id).collect() };
    let (wi, fi, ni) = (ids_of("workspace"), ids_of("folder"), ids_of("note"));
    let workspaces = if wi.is_empty() { vec![] } else { fetch_workspaces(db, user, Some(&wi)).await? };
    let folders = if fi.is_empty() { vec![] } else { fetch_folders(db, user, Some(&fi)).await? };
    let notes = if ni.is_empty() { vec![] } else { fetch_notes(db, user, Some(&ni)).await? };
    let present = |v: &Vec<Value>, k: &str| -> BTreeSet<Uuid> { v.iter().filter_map(|x| x[k].as_str()?.parse().ok()).collect() };
    let (pw, pf, pn) = (present(&workspaces, "workspace_id"), present(&folders, "folder_id"), present(&notes, "note_id"));
    let mut removals = Vec::new();
    removals.extend(wi.iter().filter(|i| !pw.contains(i)).map(|i| ("workspace".to_string(), *i)));
    removals.extend(fi.iter().filter(|i| !pf.contains(i)).map(|i| ("folder".to_string(), *i)));
    removals.extend(ni.iter().filter(|i| !pn.contains(i)).map(|i| ("note".to_string(), *i)));
    Ok(Some(Delta { from_seq: after_seq + 1, to_seq, workspaces, folders, notes, removals }))
}

#[derive(Deserialize)]
struct ChangesQuery {
    after_seq: i64,
}

async fn get_changes(State(st): State<AppState>, user: AuthUser, Query(q): Query<ChangesQuery>) -> ApiResult<Json<Value>> {
    let d = compute_delta(&st.db, user.user_id, q.after_seq)
        .await?
        .ok_or_else(|| ApiError::new(axum::http::StatusCode::GONE, "resync_required", "séquence trop ancienne"))?;
    Ok(Json(json!({
        "from_seq": d.from_seq, "to_seq": d.to_seq,
        "upserts": { "workspaces": d.workspaces, "folders": d.folders, "notes": d.notes },
        "removals": d.removals.iter().map(|(t, id)| json!({ "type": t, "id": id })).collect::<Vec<_>>(),
    })))
}

fn role_proto(s: Option<&str>) -> nb_proto::Role {
    Role::parse(s.unwrap_or("viewer")).unwrap_or(Role::Viewer).to_proto()
}

/// Convertit un delta en éléments du protocole (`library.delta`).
pub fn delta_to_proto(d: &Delta) -> (Vec<LibraryItem>, Vec<LibraryRemoval>) {
    let u = |v: &Value| -> Uuid { v.as_str().and_then(|s| s.parse().ok()).unwrap_or_default() };
    let ou = |v: &Value| -> Option<nb_model::ids::Uuid> { v.as_str().and_then(|s| s.parse::<Uuid>().ok()).map(to_nb) };
    let mut items = Vec::new();
    for w in &d.workspaces {
        items.push(LibraryItem::Workspace {
            workspace_id: to_nb(u(&w["workspace_id"])),
            private: w["kind"] == "private",
            name: w["name"].as_str().unwrap_or("").into(),
        });
    }
    let mut trashed_folders = Vec::new();
    for f in &d.folders {
        // `LibraryItem::Folder` n'a pas d'état « corbeille » : un dossier supprimé (corbeille)
        // est une suppression pour le client.
        if f["trashed_at_ms"].as_i64().is_some() {
            trashed_folders.push(LibraryRemoval::Folder(to_nb(u(&f["folder_id"]))));
            continue;
        }
        items.push(LibraryItem::Folder {
            folder_id: to_nb(u(&f["folder_id"])),
            workspace_id: to_nb(u(&f["workspace_id"])),
            parent_id: ou(&f["parent_id"]),
            title: f["title"].as_str().unwrap_or("").into(),
            color: f["color"].as_str().map(String::from),
            emoji: f["emoji"].as_str().map(String::from),
            locked: f["locked"].as_bool().unwrap_or(false),
            sort_key: f["sort_key"].as_str().unwrap_or("").into(),
            kind: if f["kind"] == "section" { FolderKind::Section } else { FolderKind::Folder },
        });
    }
    for n in &d.notes {
        let public = n["link"]["scope"] == "public";
        items.push(LibraryItem::Note {
            note_id: to_nb(u(&n["note_id"])),
            workspace_id: to_nb(u(&n["workspace_id"])),
            folder_id: ou(&n["folder_id"]),
            title: n["title"].as_str().unwrap_or("").into(),
            created_at_ms: n["created_at_ms"].as_i64().unwrap_or(0),
            updated_at_ms: n["updated_at_ms"].as_i64().unwrap_or(0),
            trashed_at_ms: n["trashed_at_ms"].as_i64(),
            favorite: n["favorite"].as_bool().unwrap_or(false),
            last_opened_at_ms: n["last_opened_at_ms"].as_i64(),
            has_audio: n["has_audio"].as_bool().unwrap_or(false),
            owner_id: to_nb(u(&n["owner_id"])),
            my_role: role_proto(n["my_role"].as_str()),
            link: public.then(|| LinkShare { public: true, role: role_proto(n["link"]["role"].as_str()) }),
            thumbnail_rev: n["thumbnail_rev"].as_i64().unwrap_or(0) as u64,
        });
    }
    let mut removals: Vec<LibraryRemoval> = d
        .removals
        .iter()
        .map(|(t, id)| match t.as_str() {
            "workspace" => LibraryRemoval::Workspace(to_nb(*id)),
            "folder" => LibraryRemoval::Folder(to_nb(*id)),
            _ => LibraryRemoval::Note(to_nb(*id)),
        })
        .collect();
    removals.extend(trashed_folders);
    (items, removals)
}

// ---------------------------------------------------------------- mutations

fn reject(code: nb_proto::ErrorCode) -> MutationStatus {
    MutationStatus::Rejected(WireError { code, retryable: code.default_retryable(), retry_after_ms: None })
}

fn api_to_code(e: &ApiError) -> nb_proto::ErrorCode {
    use nb_proto::ErrorCode as C;
    match e.code {
        "forbidden" => C::Forbidden,
        "not_found" => C::NotFound,
        "note_limit_reached" => C::NoteLimitReached,
        "note_exists" => C::NoteExists,
        "invalid_request" => C::InvalidRequest,
        "capability_required" => C::CapabilityRequired,
        "quota_exceeded" => C::QuotaExceeded,
        _ => C::ServerBusy,
    }
}

/// Lit une mutation au format JSON REST (`{mutation_id, issued_at_ms, type, args}`).
pub fn parse_mutation(v: &Value) -> Result<LibraryMutation, String> {
    let id = |k: &str| -> Result<nb_model::ids::Uuid, String> {
        v["args"][k].as_str().and_then(|s| s.parse::<Uuid>().ok()).map(to_nb).ok_or_else(|| format!("args.{k} manquant"))
    };
    let oid = |k: &str| -> Option<nb_model::ids::Uuid> { v["args"][k].as_str().and_then(|s| s.parse::<Uuid>().ok()).map(to_nb) };
    let s = |k: &str| -> Option<String> { v["args"][k].as_str().map(String::from) };
    let ty = v["type"].as_str().ok_or("type manquant")?;
    let a = &v["args"];
    let kind = match ty {
        "folder.create" => MutationKind::FolderCreate {
            folder_id: id("folder_id")?,
            workspace_id: id("workspace_id")?,
            parent_id: oid("parent_id"),
            title: s("title").unwrap_or_default(),
            color: s("color"),
            emoji: s("emoji"),
            locked: a["locked"].as_bool().unwrap_or(false),
            sort_key: s("sort_key").unwrap_or_else(|| "m".into()),
            kind: if a["kind"] == "section" { FolderKind::Section } else { FolderKind::Folder },
        },
        "folder.update" => MutationKind::FolderUpdate {
            folder_id: id("folder_id")?,
            title: s("title"),
            color: a.get("color").map(|c| c.as_str().map(String::from)),
            emoji: a.get("emoji").map(|c| c.as_str().map(String::from)),
            locked: a["locked"].as_bool(),
        },
        "folder.move" => MutationKind::FolderMove { folder_id: id("folder_id")?, parent_id: oid("parent_id"), sort_key: s("sort_key").unwrap_or_else(|| "m".into()) },
        "folder.delete" => MutationKind::FolderDelete { folder_id: id("folder_id")? },
        "folder.restore" => MutationKind::FolderRestore { folder_id: id("folder_id")? },
        "note.create" => MutationKind::NoteCreate {
            note_id: id("note_id")?,
            workspace_id: id("workspace_id")?,
            folder_id: oid("folder_id"),
            title: s("title").unwrap_or_default(),
            created_at_ms: a["created_at_ms"].as_i64().unwrap_or(0),
        },
        "note.rename" => MutationKind::NoteRename { note_id: id("note_id")?, title: s("title").ok_or("args.title manquant")? },
        "note.move" => MutationKind::NoteMove { note_id: id("note_id")?, workspace_id: id("workspace_id")?, folder_id: oid("folder_id") },
        "note.favorite" => MutationKind::NoteFavorite { note_id: id("note_id")?, favorite: a["favorite"].as_bool().unwrap_or(true) },
        "note.opened" => MutationKind::NoteOpened { note_id: id("note_id")?, at_ms: a["at_ms"].as_i64().unwrap_or(0) },
        "note.trash" => MutationKind::NoteTrash { note_id: id("note_id")? },
        "note.restore" => MutationKind::NoteRestore { note_id: id("note_id")? },
        "note.purge" => MutationKind::NotePurge { note_id: id("note_id")? },
        "trash.empty" => MutationKind::TrashEmpty,
        other => return Err(format!("type {other} inconnu")),
    };
    Ok(LibraryMutation {
        mutation_id: v["mutation_id"].as_str().and_then(|s| s.parse::<Uuid>().ok()).map(to_nb).ok_or("mutation_id manquant")?,
        issued_at_ms: v["issued_at_ms"].as_i64().unwrap_or(0),
        kind,
    })
}

/// Arbitre LWW par champ : vrai si `(issued, user)` est plus récent que l'horloge du champ.
fn newer(clock: &Value, field: &str, issued: i64, user: Uuid) -> bool {
    match clock.get(field).and_then(Value::as_array) {
        None => true,
        Some(a) => {
            let t = a.first().and_then(Value::as_i64).unwrap_or(i64::MIN);
            let u = a.get(1).and_then(Value::as_str).unwrap_or("");
            (issued, user.to_string().as_str()) > (t, u)
        }
    }
}

fn stamp(clock: &mut Value, field: &str, issued: i64, user: Uuid) {
    if !clock.is_object() {
        *clock = json!({});
    }
    clock[field] = json!([issued, user.to_string()]);
}

/// Effets d'une mutation à publier après validation.
#[derive(Default)]
struct Effects {
    touched: Touched,
    note_events: Vec<(Uuid, NoteEvent)>,
}

async fn folder_depth(tx: &mut Transaction<'_, Postgres>, parent: Option<Uuid>) -> sqlx::Result<i64> {
    let Some(p) = parent else { return Ok(0) };
    sqlx::query_scalar(
        "with recursive a(id, d) as (select $1::uuid, 1 union all select f.parent_id, a.d + 1 from folders f join a on f.folder_id = a.id where f.parent_id is not null and a.d < 20)
         select max(d) from a",
    )
    .bind(p)
    .fetch_one(&mut **tx)
    .await
    .map(|d: Option<i32>| d.unwrap_or(0) as i64)
}

async fn is_descendant(tx: &mut Transaction<'_, Postgres>, folder: Uuid, candidate_parent: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "with recursive a(id) as (select $2::uuid union all select f.parent_id from folders f join a on f.folder_id = a.id where f.parent_id is not null)
         select exists(select 1 from a where id = $1)",
    )
    .bind(folder)
    .bind(candidate_parent)
    .fetch_one(&mut **tx)
    .await
}

async fn apply_one(st: &AppState, tx: &mut Transaction<'_, Postgres>, user: Uuid, m: &LibraryMutation, fx: &mut Effects) -> ApiResult<()> {
    let now = st.clock.now_ms();
    let issued = if m.issued_at_ms > 0 { m.issued_at_ms } else { now };
    match &m.kind {
        MutationKind::FolderCreate { folder_id, workspace_id, parent_id, title, color, emoji, locked, sort_key, kind } => {
            let (fid, ws, parent) = (from_nb(*folder_id), from_nb(*workspace_id), parent_id.map(from_nb));
            if workspace_role(&mut **tx, user, ws).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::forbidden());
            }
            if let Some(p) = parent {
                let pws: Option<Uuid> = sqlx::query_scalar("select workspace_id from folders where folder_id = $1").bind(p).fetch_optional(&mut **tx).await?;
                if pws != Some(ws) {
                    return Err(ApiError::invalid("parent dans un autre espace"));
                }
            }
            if folder_depth(tx, parent).await? + 1 > 5 {
                return Err(ApiError::invalid("profondeur maximale de 5 niveaux"));
            }
            let kind = if *kind == FolderKind::Section { "section" } else { "folder" };
            sqlx::query(
                "insert into folders (folder_id, workspace_id, parent_id, title, color, emoji, locked, sort_key, kind, created_at_ms, updated_at_ms)
                 values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$10)",
            )
            .bind(fid).bind(ws).bind(parent).bind(title).bind(color).bind(emoji).bind(locked).bind(sort_key).bind(kind).bind(now)
            .execute(&mut **tx)
            .await?;
            let aud = workspace_audience(&mut **tx, ws).await?;
            fx.touched.extend(touch(tx, now, "folder", fid, &aud).await?);
        }
        MutationKind::FolderUpdate { folder_id, title, color, emoji, locked } => {
            let fid = from_nb(*folder_id);
            let row: Option<(Uuid, Value)> = sqlx::query_as("select workspace_id, field_clock from folders where folder_id = $1 for update")
                .bind(fid).fetch_optional(&mut **tx).await?;
            let (ws, mut clock) = row.ok_or_else(ApiError::not_found)?;
            if workspace_role(&mut **tx, user, ws).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::forbidden());
            }
            if let Some(t) = title {
                if newer(&clock, "title", issued, user) {
                    sqlx::query("update folders set title = $2 where folder_id = $1").bind(fid).bind(t).execute(&mut **tx).await?;
                    stamp(&mut clock, "title", issued, user);
                }
            }
            if let Some(c) = color {
                if newer(&clock, "color", issued, user) {
                    sqlx::query("update folders set color = $2 where folder_id = $1").bind(fid).bind(c).execute(&mut **tx).await?;
                    stamp(&mut clock, "color", issued, user);
                }
            }
            if let Some(e) = emoji {
                if newer(&clock, "emoji", issued, user) {
                    sqlx::query("update folders set emoji = $2 where folder_id = $1").bind(fid).bind(e).execute(&mut **tx).await?;
                    stamp(&mut clock, "emoji", issued, user);
                }
            }
            if let Some(l) = locked {
                if newer(&clock, "locked", issued, user) {
                    sqlx::query("update folders set locked = $2 where folder_id = $1").bind(fid).bind(l).execute(&mut **tx).await?;
                    stamp(&mut clock, "locked", issued, user);
                }
            }
            sqlx::query("update folders set field_clock = $2, updated_at_ms = $3 where folder_id = $1").bind(fid).bind(&clock).bind(now).execute(&mut **tx).await?;
            let aud = workspace_audience(&mut **tx, ws).await?;
            fx.touched.extend(touch(tx, now, "folder", fid, &aud).await?);
        }
        MutationKind::FolderMove { folder_id, parent_id, sort_key } => {
            let (fid, parent) = (from_nb(*folder_id), parent_id.map(from_nb));
            let row: Option<(Uuid, Value)> = sqlx::query_as("select workspace_id, field_clock from folders where folder_id = $1 for update")
                .bind(fid).fetch_optional(&mut **tx).await?;
            let (ws, mut clock) = row.ok_or_else(ApiError::not_found)?;
            if workspace_role(&mut **tx, user, ws).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::forbidden());
            }
            if let Some(p) = parent {
                let pws: Option<Uuid> = sqlx::query_scalar("select workspace_id from folders where folder_id = $1").bind(p).fetch_optional(&mut **tx).await?;
                if pws != Some(ws) || p == fid || is_descendant(tx, fid, p).await? {
                    return Err(ApiError::invalid("déplacement impossible"));
                }
                if folder_depth(tx, Some(p)).await? + 1 > 5 {
                    return Err(ApiError::invalid("profondeur maximale de 5 niveaux"));
                }
            }
            if newer(&clock, "position", issued, user) {
                stamp(&mut clock, "position", issued, user);
                sqlx::query("update folders set parent_id = $2, sort_key = $3, field_clock = $4, updated_at_ms = $5 where folder_id = $1")
                    .bind(fid).bind(parent).bind(sort_key).bind(&clock).bind(now).execute(&mut **tx).await?;
            }
            let aud = workspace_audience(&mut **tx, ws).await?;
            fx.touched.extend(touch(tx, now, "folder", fid, &aud).await?);
        }
        MutationKind::FolderDelete { folder_id } => {
            let fid = from_nb(*folder_id);
            let ws: Option<Uuid> = sqlx::query_scalar("select workspace_id from folders where folder_id = $1").bind(fid).fetch_optional(&mut **tx).await?;
            let ws = ws.ok_or_else(ApiError::not_found)?;
            if workspace_role(&mut **tx, user, ws).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::forbidden());
            }
            let folders: Vec<Uuid> = sqlx::query_scalar(
                "with recursive d(id) as (select $1::uuid union all select f.folder_id from folders f join d on f.parent_id = d.id)
                 update folders set trashed_at_ms = $2, updated_at_ms = $2 where folder_id in (select id from d) and trashed_at_ms is null returning folder_id",
            )
            .bind(fid).bind(now).fetch_all(&mut **tx).await?;
            let notes: Vec<Uuid> = sqlx::query_scalar(
                "update notes set trashed_at_ms = $2, updated_at_ms = $2 where folder_id = any($1) and trashed_at_ms is null and purged_at_ms is null returning note_id",
            )
            .bind(&folders).bind(now).fetch_all(&mut **tx).await?;
            let aud = workspace_audience(&mut **tx, ws).await?;
            for f in folders {
                fx.touched.extend(touch(tx, now, "folder", f, &aud).await?);
            }
            for n in notes {
                let a = note_audience(&mut **tx, n).await?;
                fx.touched.extend(touch(tx, now, "note", n, &a).await?);
            }
        }
        MutationKind::NoteCreate { note_id, workspace_id, folder_id, title, created_at_ms } => {
            let (nid, ws) = (from_nb(*note_id), from_nb(*workspace_id));
            create_note_row(st, tx, user, nid, ws, folder_id.map(from_nb), title, *created_at_ms, fx).await?;
        }
        MutationKind::NoteRename { note_id, title } => {
            let nid = from_nb(*note_id);
            if note_role(&mut **tx, user, nid).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::not_found());
            }
            let mut clock: Value = sqlx::query_scalar("select field_clock from notes where note_id = $1 for update").bind(nid).fetch_one(&mut **tx).await?;
            let title: String = title.chars().take(200).collect();
            if newer(&clock, "title", issued, user) {
                stamp(&mut clock, "title", issued, user);
                sqlx::query("update notes set title = $2, field_clock = $3, updated_at_ms = $4 where note_id = $1")
                    .bind(nid).bind(&title).bind(&clock).bind(now).execute(&mut **tx).await?;
                fx.note_events.push((nid, NoteEvent::TitleChanged { title }));
            }
            let aud = note_audience(&mut **tx, nid).await?;
            fx.touched.extend(touch(tx, now, "note", nid, &aud).await?);
        }
        MutationKind::NoteMove { note_id, workspace_id, folder_id } => {
            let (nid, ws) = (from_nb(*note_id), from_nb(*workspace_id));
            if note_role(&mut **tx, user, nid).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::not_found());
            }
            if workspace_role(&mut **tx, user, ws).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::forbidden());
            }
            let before = note_audience(&mut **tx, nid).await?;
            // Dossier supprimé ou d'un autre espace : racine de l'espace.
            let folder = match folder_id.map(from_nb) {
                Some(f) => sqlx::query_scalar::<_, Uuid>("select folder_id from folders where folder_id = $1 and workspace_id = $2 and trashed_at_ms is null")
                    .bind(f).bind(ws).fetch_optional(&mut **tx).await?,
                None => None,
            };
            let mut clock: Value = sqlx::query_scalar("select field_clock from notes where note_id = $1 for update").bind(nid).fetch_one(&mut **tx).await?;
            if newer(&clock, "position", issued, user) {
                stamp(&mut clock, "position", issued, user);
                sqlx::query("update notes set workspace_id = $2, folder_id = $3, field_clock = $4, updated_at_ms = $5 where note_id = $1")
                    .bind(nid).bind(ws).bind(folder).bind(&clock).bind(now).execute(&mut **tx).await?;
            }
            let mut aud = note_audience(&mut **tx, nid).await?;
            aud.extend(before);
            fx.touched.extend(touch(tx, now, "note", nid, &aud).await?);
            fx.note_events.push((nid, NoteEvent::AccessChanged { user_id: None }));
        }
        MutationKind::NoteFavorite { note_id, favorite } => {
            let nid = from_nb(*note_id);
            if note_role(&mut **tx, user, nid).await?.is_none() {
                return Err(ApiError::not_found());
            }
            per_user_field(tx, nid, user, UserField::Favorite(*favorite), issued).await?;
            fx.touched.extend(touch(tx, now, "note", nid, &[user]).await?);
        }
        MutationKind::NoteOpened { note_id, at_ms } => {
            let nid = from_nb(*note_id);
            if note_role(&mut **tx, user, nid).await?.is_none() {
                return Err(ApiError::not_found());
            }
            let at = if *at_ms > 0 { *at_ms } else { issued };
            per_user_field(tx, nid, user, UserField::Opened(at), issued).await?;
            fx.touched.extend(touch(tx, now, "note", nid, &[user]).await?);
        }
        MutationKind::NoteTrash { note_id } | MutationKind::NoteRestore { note_id } => {
            let nid = from_nb(*note_id);
            let trash = matches!(m.kind, MutationKind::NoteTrash { .. });
            if note_role(&mut **tx, user, nid).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::not_found());
            }
            if !trash {
                let (owner, trashed): (Uuid, Option<i64>) = sqlx::query_as("select owner_id, trashed_at_ms from notes where note_id = $1").bind(nid).fetch_one(&mut **tx).await?;
                if trashed.is_some() {
                    crate::entitlements::check_note_limit(st, owner, 0).await?;
                }
            }
            let mut clock: Value = sqlx::query_scalar("select field_clock from notes where note_id = $1 for update").bind(nid).fetch_one(&mut **tx).await?;
            if newer(&clock, "trash", issued, user) {
                stamp(&mut clock, "trash", issued, user);
                sqlx::query("update notes set trashed_at_ms = $2, field_clock = $3, updated_at_ms = $4 where note_id = $1")
                    .bind(nid).bind(trash.then_some(now)).bind(&clock).bind(now).execute(&mut **tx).await?;
            }
            let aud = note_audience(&mut **tx, nid).await?;
            fx.touched.extend(touch(tx, now, "note", nid, &aud).await?);
        }
        MutationKind::NotePurge { note_id } => {
            let nid = from_nb(*note_id);
            if note_role(&mut **tx, user, nid).await? != Some(Role::Owner) {
                return Err(ApiError::forbidden());
            }
            purge_note(tx, now, nid, fx).await?;
        }
        MutationKind::TrashEmpty => {
            let ids: Vec<Uuid> = sqlx::query_scalar("select note_id from notes where owner_id = $1 and trashed_at_ms is not null and purged_at_ms is null")
                .bind(user).fetch_all(&mut **tx).await?;
            for nid in ids {
                purge_note(tx, now, nid, fx).await?;
            }
        }
        MutationKind::FolderRestore { folder_id } => {
            let fid = from_nb(*folder_id);
            let row: Option<(Uuid, Option<i64>, Option<Uuid>)> =
                sqlx::query_as("select workspace_id, trashed_at_ms, parent_id from folders where folder_id = $1").bind(fid).fetch_optional(&mut **tx).await?;
            let (ws, trashed, parent) = row.ok_or_else(ApiError::not_found)?;
            if workspace_role(&mut **tx, user, ws).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::forbidden());
            }
            // Déjà restauré : idempotent.
            let Some(at) = trashed else { return Ok(()) };
            // Ce que `folder.delete` a envoyé à la corbeille au même instant : sous-dossiers et notes.
            let folders: Vec<Uuid> = sqlx::query_scalar(
                "with recursive d(id) as (select $1::uuid union all select f.folder_id from folders f join d on f.parent_id = d.id)
                 update folders set trashed_at_ms = null, updated_at_ms = $2 where folder_id in (select id from d) and trashed_at_ms = $3 returning folder_id",
            )
            .bind(fid).bind(now).bind(at).fetch_all(&mut **tx).await?;
            // Parent supprimé ou à la corbeille : retour à la racine de l'espace.
            if let Some(p) = parent {
                let alive: Option<Uuid> = sqlx::query_scalar("select folder_id from folders where folder_id = $1 and trashed_at_ms is null").bind(p).fetch_optional(&mut **tx).await?;
                if alive.is_none() {
                    sqlx::query("update folders set parent_id = null where folder_id = $1").bind(fid).execute(&mut **tx).await?;
                }
            }
            let notes: Vec<Uuid> = sqlx::query_scalar(
                "update notes set trashed_at_ms = null, updated_at_ms = $2 where folder_id = any($1) and trashed_at_ms = $3 and purged_at_ms is null returning note_id",
            )
            .bind(&folders).bind(now).bind(at).fetch_all(&mut **tx).await?;
            let aud = workspace_audience(&mut **tx, ws).await?;
            for f in folders {
                fx.touched.extend(touch(tx, now, "folder", f, &aud).await?);
            }
            for n in notes {
                let a = note_audience(&mut **tx, n).await?;
                fx.touched.extend(touch(tx, now, "note", n, &a).await?);
            }
        }
    }
    Ok(())
}

/// Champ propre à l'utilisateur sur une note.
enum UserField {
    Favorite(bool),
    Opened(i64),
}

async fn per_user_field(tx: &mut Transaction<'_, Postgres>, nid: Uuid, user: Uuid, field: UserField, issued: i64) -> ApiResult<()> {
    sqlx::query("insert into note_user_state (note_id, user_id) values ($1,$2) on conflict do nothing").bind(nid).bind(user).execute(&mut **tx).await?;
    let mut clock: Value = sqlx::query_scalar("select field_clock from note_user_state where note_id = $1 and user_id = $2 for update")
        .bind(nid).bind(user).fetch_one(&mut **tx).await?;
    let name = match field {
        UserField::Favorite(_) => "favorite",
        UserField::Opened(_) => "opened",
    };
    if newer(&clock, name, issued, user) {
        stamp(&mut clock, name, issued, user);
        match field {
            UserField::Favorite(f) => sqlx::query("update note_user_state set favorite = $3, field_clock = $4 where note_id = $1 and user_id = $2").bind(nid).bind(user).bind(f).bind(&clock),
            UserField::Opened(t) => sqlx::query("update note_user_state set last_opened_at_ms = $3, field_clock = $4 where note_id = $1 and user_id = $2").bind(nid).bind(user).bind(t).bind(&clock),
        }
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn purge_note(tx: &mut Transaction<'_, Postgres>, now: i64, nid: Uuid, fx: &mut Effects) -> ApiResult<()> {
    let aud = note_audience(&mut **tx, nid).await?;
    sqlx::query("update notes set purged_at_ms = $2, link_token = null where note_id = $1 and purged_at_ms is null").bind(nid).bind(now).execute(&mut **tx).await?;
    fx.touched.extend(touch(tx, now, "note", nid, &aud).await?);
    fx.note_events.push((nid, NoteEvent::Purged));
    Ok(())
}

/// Insère une note (métadonnées) ; idempotent pour le même propriétaire.
#[allow(clippy::too_many_arguments)]
async fn create_note_row(
    st: &AppState,
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    nid: Uuid,
    ws: Uuid,
    folder: Option<Uuid>,
    title: &str,
    created_at_ms: i64,
    fx: &mut Effects,
) -> ApiResult<()> {
    let now = st.clock.now_ms();
    let existing: Option<Uuid> = sqlx::query_scalar("select owner_id from notes where note_id = $1").bind(nid).fetch_optional(&mut **tx).await?;
    match existing {
        Some(o) if o == user => return Ok(()),
        Some(_) => return Err(ApiError::conflict("note_exists", "note déjà créée par un autre compte")),
        None => {}
    }
    if workspace_role(&mut **tx, user, ws).await?.is_none_or(|r| r < Role::Editor) {
        return Err(ApiError::forbidden());
    }
    crate::entitlements::check_note_limit(st, user, 1).await?;
    let folder = match folder {
        Some(f) => sqlx::query_scalar::<_, Uuid>("select folder_id from folders where folder_id = $1 and workspace_id = $2 and trashed_at_ms is null")
            .bind(f).bind(ws).fetch_optional(&mut **tx).await?,
        None => None,
    };
    let created = if created_at_ms > 0 { created_at_ms } else { now };
    sqlx::query(
        "insert into notes (note_id, workspace_id, folder_id, owner_id, title, created_at_ms, updated_at_ms) values ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(nid).bind(ws).bind(folder).bind(user).bind(title.chars().take(200).collect::<String>()).bind(created).bind(now)
    .execute(&mut **tx)
    .await?;
    let aud = note_audience(&mut **tx, nid).await?;
    fx.touched.extend(touch(tx, now, "note", nid, &aud).await?);
    Ok(())
}

/// Crée une note hors lot de mutations (`POST /v1/notes`, copies, restaurations).
pub async fn create_note(st: &AppState, user: Uuid, nid: Uuid, ws: Uuid, folder: Option<Uuid>, title: &str, created_at_ms: i64) -> ApiResult<bool> {
    let mut tx = st.db.begin().await?;
    let existed: bool = sqlx::query_scalar("select exists(select 1 from notes where note_id = $1)").bind(nid).fetch_one(&mut *tx).await?;
    let mut fx = Effects::default();
    create_note_row(st, &mut tx, user, nid, ws, folder, title, created_at_ms, &mut fx).await?;
    tx.commit().await?;
    publish(st, fx.touched).await;
    Ok(!existed)
}

/// Applique un lot de mutations (REST ou `library.mutate`).
pub async fn apply_mutations(st: &AppState, user: Uuid, muts: Vec<LibraryMutation>) -> ApiResult<(Vec<MutationResult>, i64)> {
    if muts.len() > nb_proto::MAX_MUTATIONS_PER_BATCH {
        return Err(ApiError::too_large("invalid_request"));
    }
    let mut results = Vec::with_capacity(muts.len());
    for m in muts {
        let mid = from_nb(m.mutation_id);
        let prior: Option<Value> = sqlx::query_scalar("select result from library_mutations where user_id = $1 and mutation_id = $2")
            .bind(user).bind(mid).fetch_optional(&st.db).await?;
        if let Some(p) = prior {
            let status = if p["status"] == "rejected" {
                serde_json::from_value(p["proto"].clone()).unwrap_or(MutationStatus::AlreadyApplied)
            } else {
                MutationStatus::AlreadyApplied
            };
            results.push(MutationResult { mutation_id: m.mutation_id, status });
            continue;
        }
        let mut tx = st.db.begin().await?;
        let mut fx = Effects::default();
        let status = match apply_one(st, &mut tx, user, &m, &mut fx).await {
            Ok(()) => MutationStatus::Applied,
            Err(e) if e.code == "server_busy" || e.code == "unavailable" => {
                tx.rollback().await?;
                results.push(MutationResult { mutation_id: m.mutation_id, status: reject(nb_proto::ErrorCode::ConflictRetry) });
                continue;
            }
            Err(e) => {
                tx.rollback().await?;
                tx = st.db.begin().await?;
                fx = Effects::default();
                reject(api_to_code(&e))
            }
        };
        let rec = match &status {
            MutationStatus::Rejected(_) => json!({ "status": "rejected", "proto": serde_json::to_value(&status)? }),
            _ => json!({ "status": "applied" }),
        };
        sqlx::query("insert into library_mutations (user_id, mutation_id, result, at_ms) values ($1,$2,$3,$4) on conflict do nothing")
            .bind(user).bind(mid).bind(rec).bind(st.clock.now_ms()).execute(&mut *tx).await?;
        tx.commit().await?;
        publish(st, fx.touched).await;
        for (nid, ev) in fx.note_events {
            st.bus.publish(BusEvent::Note { note_id: nid, event: ev }).await;
        }
        results.push(MutationResult { mutation_id: m.mutation_id, status });
    }
    let seq = current_seq(&st.db, user).await?;
    Ok((results, seq))
}

/// JSON REST d'un résultat.
pub fn result_json(r: &MutationResult) -> Value {
    let (status, error) = match &r.status {
        MutationStatus::Applied => ("applied", Value::Null),
        MutationStatus::AlreadyApplied => ("already_applied", Value::Null),
        MutationStatus::Rejected(e) => ("rejected", json!({ "code": crate::sync::code_str(e.code), "retryable": e.retryable })),
    };
    let mut v = json!({ "mutation_id": from_nb(r.mutation_id), "status": status });
    if !error.is_null() {
        v["error"] = error;
    }
    v
}

#[derive(Deserialize)]
struct MutationsBody {
    mutations: Vec<Value>,
}

async fn post_mutations(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<MutationsBody>) -> ApiResult<Json<Value>> {
    let mut parsed = Vec::with_capacity(b.mutations.len());
    for v in &b.mutations {
        parsed.push(parse_mutation(v).map_err(ApiError::invalid)?);
    }
    let (results, seq) = apply_mutations(&st, user.user_id, parsed).await?;
    Ok(Json(json!({ "results": results.iter().map(result_json).collect::<Vec<_>>(), "seq": seq })))
}

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/library", get(get_library))
        .route("/v1/library/changes", get(get_changes))
        .route("/v1/library/mutations", post(post_mutations))
}
