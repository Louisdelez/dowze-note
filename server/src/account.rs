//! Compte et appareils (§2.3) : profil, réglages synchronisés, e-mail de secours, comptes liés,
//! appareils, suppression différée (RGPD, 30 jours) et export de toutes les données.

use std::io::Write;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use bytes::Bytes;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::{revoke_sessions, AuthUser, RevokeFilter};
use crate::error::{ApiError, ApiResult};
use crate::jobs::Job;
use crate::util::{new_id, normalize_email, JsonBody};
use crate::AppState;

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/me", get(get_me).patch(patch_me).delete(delete_me))
        .route("/v1/me/settings", get(get_settings).put(put_settings))
        .route("/v1/me/recovery-email", put(put_recovery).delete(delete_recovery))
        .route("/v1/me/federated", get(federated))
        .route("/v1/me/federated/{provider}", delete(unlink))
        .route("/v1/me/export", post(export))
        .route("/v1/me/export/{job_id}", get(export_status))
        .route("/v1/devices", post(register_device).get(list_devices))
        .route("/v1/devices/{device_id}", delete(delete_device))
}

async fn get_me(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    type Row = (Uuid, String, String, Option<String>, String, Option<String>, i64, bool, Value, Option<i64>);
    let r: Row = sqlx::query_as(
        "select user_id, email, display_name, avatar_url, locale, persona, created_at_ms, ai_enabled, settings, deletion_requested_at_ms from users where user_id = $1",
    )
    .bind(user.user_id)
    .fetch_one(&st.db)
    .await?;
    let org: Option<(Uuid, String)> = sqlx::query_as("select org_id, role from org_members where user_id = $1 and state = 'active' limit 1").bind(user.user_id).fetch_optional(&st.db).await?;
    Ok(Json(json!({
        "user_id": r.0, "email": r.1, "display_name": r.2, "avatar_url": r.3, "locale": r.4, "persona": r.5, "created_at_ms": r.6,
        "ai_enabled": r.7, "settings": r.8, "deletion_requested_at_ms": r.9,
        "org": org.map(|(o, role)| json!({ "org_id": o, "role": role })),
    })))
}

#[derive(Deserialize)]
struct PatchMe {
    display_name: Option<String>,
    avatar_sha512: Option<String>,
    locale: Option<String>,
    persona: Option<String>,
    ai_enabled: Option<bool>,
    timezone: Option<String>,
}

async fn patch_me(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<PatchMe>) -> ApiResult<Json<Value>> {
    if b.ai_enabled == Some(true) {
        // Âge déclaré : l'IA peut être interdite (moins de 13 ans, établissement).
        crate::compliance::check_ai_opt_in(&st, user.user_id).await?;
    }
    let avatar = b.avatar_sha512.as_ref().map(|s| format!("{}/v1/assets/{s}", st.cfg.public_url));
    sqlx::query(
        "update users set display_name = coalesce($2, display_name), avatar_url = coalesce($3, avatar_url), locale = coalesce($4, locale),
         persona = coalesce($5, persona), ai_enabled = coalesce($6, ai_enabled), timezone = coalesce($7, timezone) where user_id = $1",
    )
    .bind(user.user_id)
    .bind(b.display_name.map(|s| s.chars().take(100).collect::<String>()))
    .bind(avatar)
    .bind(b.locale)
    .bind(b.persona)
    .bind(b.ai_enabled)
    .bind(b.timezone)
    .execute(&st.db)
    .await?;
    if b.ai_enabled.is_some() {
        crate::entitlements::notify_changed(&st, user.user_id).await;
    }
    get_me(State(st), user).await
}

async fn get_settings(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let s: Value = sqlx::query_scalar("select settings from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    Ok(Json(s))
}

async fn put_settings(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<Value>) -> ApiResult<Json<Value>> {
    if !b.is_object() || b.to_string().len() > 256 << 10 {
        return Err(ApiError::invalid("objet JSON ≤ 256 Kio attendu"));
    }
    // Fusion clé par clé ; `null` retire la clé.
    let merged: Value = sqlx::query_scalar("update users set settings = jsonb_strip_nulls(settings || $2) where user_id = $1 returning settings")
        .bind(user.user_id)
        .bind(&b)
        .fetch_one(&st.db)
        .await?;
    st.bus
        .publish(crate::bus::BusEvent::User { user_id: user.user_id, event: crate::bus::UserEvent::Notify { json: json!({ "type": "settings_changed" }).to_string() } })
        .await;
    Ok(Json(merged))
}

#[derive(Deserialize)]
struct EmailBody {
    email: String,
}

async fn put_recovery(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<EmailBody>) -> ApiResult<StatusCode> {
    let email = normalize_email(&b.email).ok_or_else(|| ApiError::invalid("invalid_email"))?;
    let t = crate::auth::routes::create_auth_token(&st, "recovery_email", &email, Some(user.user_id), json!({ "recovery": true }), 86_400_000).await?;
    let _ = st
        .mailer
        .send(crate::mailer::render(&email, &crate::mailer::user_locale(&st, user.user_id).await.unwrap_or_else(|| "fr".into()), None, &crate::mailer::Template::RecoveryEmail { link: format!("dowze-note://auth/verify?token={t}") }))
        .await;
    Ok(StatusCode::ACCEPTED)
}

async fn delete_recovery(State(st): State<AppState>, user: AuthUser) -> ApiResult<StatusCode> {
    sqlx::query("update users set recovery_email = null where user_id = $1").bind(user.user_id).execute(&st.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn federated(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(String, Option<String>, String, i64)> =
        sqlx::query_as("select provider, email, health, created_at_ms from federated_identities where user_id = $1").bind(user.user_id).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "provider": r.0, "email": r.1, "health": r.2, "created_at_ms": r.3 })).collect::<Vec<_>>() })))
}

async fn unlink(State(st): State<AppState>, user: AuthUser, Path(provider): Path<String>) -> ApiResult<StatusCode> {
    let has_pw: bool = sqlx::query_scalar("select password_hash is not null from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let others: i64 = sqlx::query_scalar("select count(*) from federated_identities where user_id = $1 and provider <> $2").bind(user.user_id).bind(&provider).fetch_one(&st.db).await?;
    let _ = (has_pw, others); // le lien magique reste toujours possible : pas de verrouillage hors du compte
    if provider == "apple" {
        crate::auth::apple::revoke_user(&st, user.user_id, None).await;
    }
    sqlx::query("delete from federated_identities where user_id = $1 and provider = $2").bind(user.user_id).bind(provider).execute(&st.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_me(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let now = st.clock.now_ms();
    sqlx::query("update users set deletion_requested_at_ms = $2 where user_id = $1").bind(user.user_id).bind(now).execute(&st.db).await?;
    revoke_sessions(&st, RevokeFilter::User(user.user_id), "account_deletion").await?;
    crate::compliance::record(&st, user.user_id, "erasure_requested", "user", json!({})).await;
    let grace = st.cfg.retention.deletion_grace_days;
    let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let _ = crate::mailer::send(&st, &email, crate::mailer::Template::DeletionScheduled { at_ms: now + grace * 86_400_000 }, None).await;
    Ok(Json(json!({ "deletion_at_ms": now + grace * 86_400_000, "cancel": "se reconnecter avant cette date annule la suppression" })))
}

/// Efface définitivement les comptes dont la suppression a été demandée il y a plus que le
/// délai de grâce (30 jours par défaut) : cascade complète, stockage objet compris
/// (`compliance::erase_user`).
pub async fn purge_deleted_accounts(st: &AppState) -> anyhow::Result<u64> {
    let cutoff = st.clock.now_ms() - st.cfg.retention.deletion_grace_days * 86_400_000;
    let users: Vec<Uuid> = sqlx::query_scalar("select user_id from users where deletion_requested_at_ms < $1 and deleted_at_ms is null").bind(cutoff).fetch_all(&st.db).await?;
    for u in &users {
        crate::compliance::erase_user(st, *u, "system").await?;
    }
    Ok(users.len() as u64)
}

#[derive(Deserialize)]
struct DeviceBody {
    name: String,
    platform: String,
    app_version: String,
}

async fn register_device(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<DeviceBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    let id = new_id();
    let now = st.clock.now_ms();
    sqlx::query("insert into devices (device_id, user_id, name, platform, app_version, created_at_ms, last_seen_ms) values ($1,$2,$3,$4,$5,$6,$6)")
        .bind(id)
        .bind(user.user_id)
        .bind(b.name.chars().take(100).collect::<String>())
        .bind(&b.platform)
        .bind(&b.app_version)
        .bind(now)
        .execute(&st.db)
        .await?;
    // La session courante est rattachée à l'appareil (déconnexion à distance).
    sqlx::query("update sessions set device_id = $2 where session_id = $1 and device_id is null").bind(user.session_id).bind(id).execute(&st.db).await?;
    st.sessions.remove(&user.session_id);
    Ok((StatusCode::CREATED, Json(json!({ "device_id": id }))))
}

async fn list_devices(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(Uuid, String, String, String, i64, i64)> = sqlx::query_as(
        "select device_id, name, platform, app_version, created_at_ms, last_seen_ms from devices where user_id = $1 and revoked_at_ms is null order by last_seen_ms desc",
    )
    .bind(user.user_id)
    .fetch_all(&st.db)
    .await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "device_id": r.0, "name": r.1, "platform": r.2, "app_version": r.3, "created_at_ms": r.4, "last_seen_ms": r.5, "current": Some(r.0) == user.device_id })).collect::<Vec<_>>() })))
}

async fn delete_device(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<StatusCode> {
    let r = sqlx::query("update devices set revoked_at_ms = $3 where device_id = $1 and user_id = $2 and revoked_at_ms is null")
        .bind(id)
        .bind(user.user_id)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    revoke_sessions(&st, RevokeFilter::Device(id), "device_removed").await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn export(State(st): State<AppState>, user: AuthUser) -> ApiResult<(StatusCode, Json<Value>)> {
    let id = crate::jobs::enqueue(&st, "export", "gdpr_export", Some(user.user_id), json!({})).await?;
    crate::compliance::record(&st, user.user_id, "export_requested", "user", json!({ "job_id": id })).await;
    Ok((StatusCode::ACCEPTED, Json(json!({ "job_id": id, "state": "queued" }))))
}

async fn export_status(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    let row: Option<(String, Option<Value>, Option<Value>)> = sqlx::query_as("select state, result, error from jobs where job_id = $1 and user_id = $2 and queue = 'export'")
        .bind(id)
        .bind(user.user_id)
        .fetch_optional(&st.db)
        .await?;
    let (state, result, error) = row.ok_or_else(ApiError::not_found)?;
    let url = result.as_ref().and_then(|r| r["object_key"].as_str()).map(|k| crate::assets::signed_url(&st, "GET", &format!("/v1/blobs/{k}"), None, 3_600_000).0);
    Ok(Json(json!({ "job_id": id, "state": state, "url": url, "size_bytes": result.as_ref().map(|r| r["size_bytes"].clone()), "error": error })))
}

const EXPORT_README: &str = "Export Dowze Note (RGPD, art. 15 et 20)\n\
\n\
profil.json, appareils.json, abonnements.json : compte.\n\
compte/ : sessions, comptes liés, applications connectées, journal de confidentialité.\n\
bibliotheque/ : espaces, dossiers, état par note, partages reçus, commentaires dans les notes d'autrui.\n\
notes/<id>/ : note.json (métadonnées), journal.dowzenote (LogChunk postcard, nb-proto), assets.json, commentaires.json.\n\
assets/ : contenus binaires (images, PDF, audio) ; manifeste.json liste chaque contenu, intégré ou par lien signé.\n\
ia/ : discussions, révisions, transcriptions en direct, syllabus, compteurs d'usage.\n\
calendrier/ : connexions (sans jetons), abonnements ICS (sans URL chiffrée), événements, liens.\n\
organisation/, facturation/, divers/ : adhésions, droits d'abonnement, galerie, autocollants, assistance.\n";

/// Produit l'archive RGPD : profil, appareils, bibliothèque, journaux de notes possédées,
/// références d'assets, commentaires, abonnements.
pub async fn run_export(st: &AppState, job: &Job) -> Result<Value, (String, bool)> {
    let user = job.user_id.ok_or(("invalid_request".to_string(), false))?;
    let err = |e: &dyn std::fmt::Display| (format!("export_failed: {e}"), true);
    let profile: Value = sqlx::query_scalar(
        "select to_jsonb(u) - 'password_hash' from users u where user_id = $1",
    )
    .bind(user)
    .fetch_one(&st.db)
    .await
    .map_err(|e| err(&e))?;
    let devices: Value = sqlx::query_scalar("select coalesce(jsonb_agg(to_jsonb(d)), '[]') from devices d where user_id = $1").bind(user).fetch_one(&st.db).await.map_err(|e| err(&e))?;
    let subs: Value = sqlx::query_scalar("select coalesce(jsonb_agg(to_jsonb(s)), '[]') from subscriptions s where user_id = $1").bind(user).fetch_one(&st.db).await.map_err(|e| err(&e))?;
    let notes: Vec<(Uuid, Value)> = sqlx::query_as("select note_id, to_jsonb(n) from notes n where owner_id = $1 and purged_at_ms is null").bind(user).fetch_all(&st.db).await.map_err(|e| err(&e))?;
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let mut put = |name: &str, data: &[u8]| -> Result<(), (String, bool)> {
            z.start_file(name, opts).map_err(|e| err(&e))?;
            z.write_all(data).map_err(|e| err(&e))
        };
        put("README.txt", EXPORT_README.as_bytes())?;
        put("profil.json", serde_json::to_vec_pretty(&profile).unwrap_or_default().as_slice())?;
        put("appareils.json", serde_json::to_vec_pretty(&devices).unwrap_or_default().as_slice())?;
        put("abonnements.json", serde_json::to_vec_pretty(&subs).unwrap_or_default().as_slice())?;
        for (id, meta) in &notes {
            put(&format!("notes/{id}/note.json"), serde_json::to_vec_pretty(meta).unwrap_or_default().as_slice())?;
            let ops = crate::sync::compact::all_ops(st, *id).await.map_err(|e| err(&e))?;
            let head = ops.last().map(|o| o.server_seq).unwrap_or(0);
            let from = ops.first().map(|o| o.server_seq).unwrap_or(1);
            // Début du journal supprimé (rétention) : l'export porte l'instantané qui le remplace.
            let snapshot = if from > 1 { Some(crate::notes::snapshot_at(st, *id, from - 1).await.map_err(|e| err(&e))?) } else { None };
            let chunk = nb_proto::LogChunk { note_id: crate::util::to_nb(*id), from_seq: from, to_seq: head, head_seq: head, ops, snapshot };
            put(&format!("notes/{id}/journal.dowzenote"), &nb_proto::encode_value(&chunk))?;
            let assets: Vec<String> = sqlx::query_scalar("select sha512 from asset_refs where note_id = $1").bind(id).fetch_all(&st.db).await.map_err(|e| err(&e))?;
            put(&format!("notes/{id}/assets.json"), serde_json::to_vec(&assets).unwrap_or_default().as_slice())?;
            let comments: Value = sqlx::query_scalar("select coalesce(jsonb_agg(to_jsonb(c)), '[]') from comments c where note_id = $1").bind(id).fetch_one(&st.db).await.map_err(|e| err(&e))?;
            put(&format!("notes/{id}/commentaires.json"), serde_json::to_vec_pretty(&comments).unwrap_or_default().as_slice())?;
        }
        let ids: Vec<Uuid> = notes.iter().map(|(id, _)| *id).collect();
        for (name, data) in crate::compliance::export_extras(st, user, &ids).await.map_err(|e| err(&e))? {
            put(&name, &data)?;
        }
        z.finish().map_err(|e| err(&e))?;
    }
    let data = buf.into_inner();
    let key = format!("exports/{user}/{}.zip", job.job_id);
    let size = data.len();
    st.store.put(&key, Bytes::from(data)).await.map_err(|e| err(&e))?;
    // Export demandé par un établissement (compte géré) : remis à l'administrateur demandeur.
    let to_user = job.input.get("requested_by").and_then(Value::as_str).and_then(|s| s.parse::<Uuid>().ok()).unwrap_or(user);
    let email: String = sqlx::query_scalar("select email from users where user_id = $1").bind(to_user).fetch_one(&st.db).await.map_err(|e| err(&e))?;
    let days = st.cfg.retention.export_days;
    let (url, _) = crate::assets::signed_url(st, "GET", &format!("/v1/blobs/{key}"), None, days * 86_400_000);
    let template = if to_user == user {
        crate::mailer::Template::ExportReady { link: url, days }
    } else {
        let (name, mail): (String, String) = sqlx::query_as("select display_name, email from users where user_id = $1").bind(user).fetch_one(&st.db).await.map_err(|e| err(&e))?;
        crate::mailer::Template::SchoolExportReady { student: if name.is_empty() { mail } else { name }, link: url, days }
    };
    let _ = crate::mailer::send(st, &email, template, None).await;
    let actor = if to_user == user { "user".to_string() } else { format!("org:{}", job.input.get("org_id").and_then(Value::as_str).unwrap_or("")) };
    crate::compliance::record(st, user, "export_completed", &actor, json!({ "job_id": job.job_id, "size_bytes": size })).await;
    Ok(json!({ "object_key": key, "size_bytes": size, "notes": notes.len() }))
}
