//! Conformité (phase 7) : RGPD et données d'élèves.
//!
//! - **Effacement en cascade** ([`erase_user`]) : toutes les tables qui portent un identifiant
//!   d'utilisateur, plus le stockage objet (exports, galerie, instantanés, miniatures, assets
//!   orphelins). La ligne `users` reste comme pierre tombale anonymisée (les clés étrangères des
//!   notes partagées et des organisations y pointent) ; voir `docs/conformite/`.
//! - **Journal de confidentialité** (`privacy_events`) : demandes d'export, d'effacement, âge
//!   déclaré, actions d'établissement. Pseudonyme (identifiant seulement), conservé après
//!   l'effacement pour pouvoir rejouer les suppressions après une restauration de sauvegarde.
//! - **Âge** : tranche déclarée (`child` < 13 ans, `minor` < 16 ans, `adult`), jamais la date de
//!   naissance. Moins de 13 ans sans compte géré par un établissement : refus
//!   (`parental_consent_required`) et effacement immédiat. Mineurs : IA désactivée par défaut,
//!   galerie fermée (âge minimum 16 ans, spécification de la galerie).
//! - **Comptes gérés** (SSO d'organisation, licence) : l'établissement peut exporter ou effacer les
//!   données d'un élève ; l'IA des mineurs suit le réglage de l'établissement.
//! - **Rétention** ([`Retention`], variables `DOWZE_NOTE_RETENTION_*`) appliquée par [`sweep`].

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::{revoke_sessions, AuthUser, RevokeFilter};
use crate::error::{ApiError, ApiResult};
use crate::util::JsonBody;
use crate::AppState;

const DAY: i64 = 86_400_000;

/// Durées de conservation et seuils d'âge (environnement `DOWZE_NOTE_RETENTION_*`, `DOWZE_NOTE_AGE_*`).
#[derive(Debug, Clone)]
pub struct Retention {
    /// Délai entre la demande de suppression du compte et l'effacement (jours).
    pub deletion_grace_days: i64,
    /// Validité des archives d'export ; l'objet est supprimé ensuite (jours).
    pub export_days: i64,
    /// Tâches terminées (leurs entrées peuvent contenir du contenu) (jours).
    pub finished_jobs_days: i64,
    /// Demandes d'assistance (jours).
    pub support_days: i64,
    /// Télémétrie anonyme (jours).
    pub telemetry_days: i64,
    /// Sessions expirées ou révoquées (jours après expiration).
    pub sessions_days: i64,
    /// Journal d'audit des organisations (jours ; 0 = sans limite).
    pub org_audit_days: i64,
    /// Journal de confidentialité (jours).
    pub privacy_events_days: i64,
    /// Fils de discussion IA inactifs (jours ; 0 = conservés jusqu'à suppression).
    pub ai_chat_days: i64,
    /// Âge en dessous duquel le consentement parental est exigé (COPPA : 13).
    pub child_age: u8,
    /// Âge de la majorité numérique retenu (RGPD art. 8 : 13 à 16 selon le pays ; 16 par défaut).
    pub adult_age: u8,
    /// Octets d'assets inclus dans l'archive d'export (au-delà : liens signés).
    pub export_embed_bytes: u64,
}

impl Default for Retention {
    fn default() -> Self {
        Retention {
            deletion_grace_days: 30,
            export_days: 7,
            finished_jobs_days: 90,
            support_days: 730,
            telemetry_days: 90,
            sessions_days: 30,
            org_audit_days: 730,
            privacy_events_days: 6 * 365,
            ai_chat_days: 0,
            child_age: 13,
            adult_age: 16,
            export_embed_bytes: 64 << 20,
        }
    }
}

impl Retention {
    /// Valeurs de l'environnement, défauts sinon.
    pub fn from_env() -> Self {
        fn n<T: std::str::FromStr>(k: &str, d: T) -> T {
            std::env::var(k).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(d)
        }
        let d = Retention::default();
        Retention {
            deletion_grace_days: n("DOWZE_NOTE_RETENTION_DELETION_GRACE_DAYS", d.deletion_grace_days),
            export_days: n("DOWZE_NOTE_RETENTION_EXPORT_DAYS", d.export_days),
            finished_jobs_days: n("DOWZE_NOTE_RETENTION_JOBS_DAYS", d.finished_jobs_days),
            support_days: n("DOWZE_NOTE_RETENTION_SUPPORT_DAYS", d.support_days),
            telemetry_days: n("DOWZE_NOTE_RETENTION_TELEMETRY_DAYS", d.telemetry_days),
            sessions_days: n("DOWZE_NOTE_RETENTION_SESSIONS_DAYS", d.sessions_days),
            org_audit_days: n("DOWZE_NOTE_RETENTION_ORG_AUDIT_DAYS", d.org_audit_days),
            privacy_events_days: n("DOWZE_NOTE_RETENTION_PRIVACY_EVENTS_DAYS", d.privacy_events_days),
            ai_chat_days: n("DOWZE_NOTE_RETENTION_AI_CHAT_DAYS", d.ai_chat_days),
            child_age: n("DOWZE_NOTE_AGE_CHILD", d.child_age),
            adult_age: n("DOWZE_NOTE_AGE_ADULT", d.adult_age),
            export_embed_bytes: n("DOWZE_NOTE_EXPORT_EMBED_BYTES", d.export_embed_bytes),
        }
    }

    /// Vue publique (`GET /v1/privacy/retention`).
    pub fn to_json(&self, trash_days: i64, history_days: i64) -> Value {
        let opt = |d: i64| if d > 0 { json!(d) } else { Value::Null };
        json!({
            "account_deletion_grace_days": self.deletion_grace_days,
            "trash_days": trash_days,
            "note_history_days": history_days,
            "export_link_days": self.export_days,
            "finished_jobs_days": self.finished_jobs_days,
            "support_requests_days": self.support_days,
            "telemetry_days": self.telemetry_days,
            "sessions_after_expiry_days": self.sessions_days,
            "org_audit_days": opt(self.org_audit_days),
            "privacy_log_days": self.privacy_events_days,
            "ai_chat_inactive_days": opt(self.ai_chat_days),
            "billing_records": "durée légale comptable (10 ans en France), pseudonymisés",
            "backups_days": 35,
            "age": { "child_below": self.child_age, "adult_from": self.adult_age, "gallery_from": 16 },
        })
    }
}

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/privacy/retention", get(get_retention))
        .route("/v1/me/privacy", get(get_privacy))
        .route("/v1/me/privacy/events", get(my_events))
        .route("/v1/me/age", put(put_age))
        .route("/v1/orgs/{id}/privacy", get(get_org_privacy).put(put_org_privacy))
        .route("/v1/orgs/{id}/members/{user_id}/export", post(org_export))
        .route("/v1/orgs/{id}/privacy/exports/{job_id}", get(org_export_status))
        .route("/v1/orgs/{id}/members/{user_id}/erase", post(org_erase))
        .route("/v1/operator/privacy/replay-deletions", post(replay_deletions))
}

// ------------------------------------------------------------------------------- journal

/// Ajoute un événement au journal de confidentialité. `actor` : `user`, `org:<id>`, `system`,
/// `operator`.
pub async fn record(st: &AppState, user: Uuid, kind: &str, actor: &str, detail: Value) {
    let r = sqlx::query("insert into privacy_events (user_id, kind, actor, detail, at_ms) values ($1,$2,$3,$4,$5)")
        .bind(user)
        .bind(kind)
        .bind(actor)
        .bind(detail)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await;
    if let Err(e) = r {
        tracing::warn!(error = %e, kind, "journal de confidentialité : écriture en échec");
    }
}

// ------------------------------------------------------------------------------- âge et comptes gérés

/// Tranche d'âge déclarée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeBand {
    /// Moins de `child_age` (13 ans).
    Child,
    /// De `child_age` à `adult_age` exclu.
    Minor,
    /// `adult_age` (16 ans) ou plus.
    Adult,
}

impl AgeBand {
    /// Valeur en base.
    pub fn as_str(self) -> &'static str {
        match self {
            AgeBand::Child => "child",
            AgeBand::Minor => "minor",
            AgeBand::Adult => "adult",
        }
    }
    fn parse(s: &str) -> Option<Self> {
        match s {
            "child" => Some(AgeBand::Child),
            "minor" => Some(AgeBand::Minor),
            "adult" => Some(AgeBand::Adult),
            _ => None,
        }
    }
    /// Tranche d'un âge en années.
    pub fn of_age(age: u8, r: &Retention) -> Self {
        if age < r.child_age {
            AgeBand::Child
        } else if age < r.adult_age {
            AgeBand::Minor
        } else {
            AgeBand::Adult
        }
    }
}

/// Profil de confidentialité d'un utilisateur.
#[derive(Debug, Clone)]
pub struct Profile {
    /// Tranche déclarée (`None` : jamais déclarée).
    pub band: Option<AgeBand>,
    /// Compte géré par un établissement.
    pub managed: bool,
    /// Organisation active.
    pub org_id: Option<Uuid>,
    /// Organisation de type établissement scolaire.
    pub education: bool,
    /// L'établissement autorise l'IA pour les mineurs.
    pub org_minor_ai: bool,
    /// Réglage IA du compte.
    pub ai_enabled: bool,
}

/// Charge le profil de confidentialité.
pub async fn profile(st: &AppState, user: Uuid) -> ApiResult<Profile> {
    let (band, kind, ai): (Option<String>, String, bool) =
        sqlx::query_as("select age_band, account_kind, ai_enabled from users where user_id = $1").bind(user).fetch_one(&st.db).await?;
    let org: Option<(Uuid, bool, Value, bool)> = sqlx::query_as(
        "select o.org_id, o.education, o.controls, exists(select 1 from license_activations a join org_licenses l on l.license_id = a.license_id where a.user_id = m.user_id and l.org_id = o.org_id)
         from org_members m join orgs o on o.org_id = m.org_id where m.user_id = $1 and m.state = 'active' and o.deleted_at_ms is null limit 1",
    )
    .bind(user)
    .fetch_optional(&st.db)
    .await?;
    let (org_id, education, minor_ai, licensed) = match &org {
        Some((id, edu, controls, lic)) => (Some(*id), *edu, controls.pointer("/privacy/minor_ai").and_then(Value::as_bool).unwrap_or(false), *lic),
        None => (None, false, false, false),
    };
    Ok(Profile {
        band: band.as_deref().and_then(AgeBand::parse),
        // Géré : connexion par le SSO de l'organisation (marqué à la connexion), licence
        // d'établissement activée, ou membre d'une organisation scolaire.
        managed: org_id.is_some() && (kind == "managed" || licensed || education),
        org_id,
        education,
        org_minor_ai: minor_ai,
        ai_enabled: ai,
    })
}

/// Marque un compte comme géré par une organisation (connexion SSO, licence).
pub async fn mark_managed(st: &AppState, user: Uuid, org: Uuid, via: &str) {
    let r = sqlx::query("update users set account_kind = 'managed' where user_id = $1 and account_kind <> 'managed'").bind(user).execute(&st.db).await;
    if matches!(r, Ok(ref x) if x.rows_affected() > 0) {
        record(st, user, "account_managed", &format!("org:{org}"), json!({ "via": via })).await;
    }
}

/// Raison d'un refus de l'IA liée à l'âge (`None` : pas de restriction d'âge).
pub fn ai_restriction(p: &Profile) -> Option<&'static str> {
    match p.band {
        Some(AgeBand::Child) | Some(AgeBand::Minor) if p.managed && !p.org_minor_ai => Some("ai_disabled_minor_org"),
        // Moins de 13 ans : seulement sur un compte d'établissement qui l'autorise.
        Some(AgeBand::Child) if !p.managed => Some("ai_disabled_minor"),
        _ => None,
    }
}

/// Refuse l'IA si l'âge déclaré l'interdit (appelé par `entitlements::require_ai`).
pub async fn require_ai_age(st: &AppState, user: Uuid) -> ApiResult<()> {
    let p = profile(st, user).await?;
    match ai_restriction(&p) {
        Some(code) => Err(ApiError::new(StatusCode::FORBIDDEN, code, "IA indisponible pour ce compte (âge)")),
        None => Ok(()),
    }
}

/// Galerie : âge minimum 16 ans déclaré (spécification de la galerie, règles de la communauté).
pub async fn require_gallery_age(st: &AppState, user: Uuid) -> ApiResult<()> {
    let p = profile(st, user).await?;
    match p.band {
        Some(AgeBand::Adult) if st.cfg.retention.adult_age >= 16 => Ok(()),
        None => Err(ApiError::new(StatusCode::FORBIDDEN, "age_declaration_required", "déclarez votre âge pour publier dans la galerie")),
        _ => Err(ApiError::new(StatusCode::FORBIDDEN, "age_restricted", "la galerie est réservée aux 16 ans et plus")),
    }
}

/// Corps de `PUT /v1/me/age` : l'âge en années (la date de naissance n'est jamais transmise).
#[derive(Deserialize)]
struct AgeBody {
    age: u8,
}

async fn put_age(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<AgeBody>) -> ApiResult<Json<Value>> {
    if b.age > 130 {
        return Err(ApiError::invalid("âge invalide"));
    }
    let band = AgeBand::of_age(b.age, &st.cfg.retention);
    let before = profile(&st, user.user_id).await?;
    if band == AgeBand::Child && !before.managed {
        // Neutre : aucune donnée n'est conservée ; le compte est effacé immédiatement.
        record(&st, user.user_id, "age_gate_blocked", "user", json!({ "band": band.as_str() })).await;
        revoke_sessions(&st, RevokeFilter::User(user.user_id), "parental_consent_required").await?;
        erase_user(&st, user.user_id, "system").await.map_err(|e| ApiError::internal(e.to_string()))?;
        return Err(ApiError::new(StatusCode::FORBIDDEN, "parental_consent_required", "un compte personnel exige d'avoir 13 ans ou plus")
            .with_details(json!({ "account_erased": true })));
    }
    let now = st.clock.now_ms();
    // Mineur : IA désactivée par défaut (protection dès la conception, art. 25 RGPD).
    let ai_off = band != AgeBand::Adult && before.band != Some(band);
    sqlx::query("update users set age_band = $2, age_declared_at_ms = $3, ai_enabled = case when $4 then false else ai_enabled end where user_id = $1")
        .bind(user.user_id)
        .bind(band.as_str())
        .bind(now)
        .bind(ai_off)
        .execute(&st.db)
        .await?;
    if band != AgeBand::Adult {
        // Publications existantes retirées de la galerie.
        let keys: Vec<String> = sqlx::query_scalar("delete from gallery_items where user_id = $1 returning snapshot_key").bind(user.user_id).fetch_all(&st.db).await?;
        for k in keys {
            let _ = st.store.delete(&k).await;
        }
    }
    record(&st, user.user_id, "age_declared", "user", json!({ "band": band.as_str(), "previous": before.band.map(AgeBand::as_str) })).await;
    if ai_off {
        crate::entitlements::notify_changed(&st, user.user_id).await;
    }
    get_privacy(State(st), user).await
}

/// Refuse `ai_enabled = true` quand l'âge l'interdit (appelé par `PATCH /v1/me`).
pub async fn check_ai_opt_in(st: &AppState, user: Uuid) -> ApiResult<()> {
    require_ai_age(st, user).await
}

async fn get_privacy(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let p = profile(&st, user.user_id).await?;
    let (declared, deletion): (Option<i64>, Option<i64>) =
        sqlx::query_as("select age_declared_at_ms, deletion_requested_at_ms from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let r = &st.cfg.retention;
    Ok(Json(json!({
        "age_band": p.band.map(AgeBand::as_str),
        "age_declared_at_ms": declared,
        "account_kind": if p.managed { "managed" } else { "personal" },
        "org_id": p.org_id,
        "education": p.education,
        "ai_enabled": p.ai_enabled,
        "ai_restriction": ai_restriction(&p),
        "gallery_allowed": p.band == Some(AgeBand::Adult),
        "deletion_requested_at_ms": deletion,
        "deletion_at_ms": deletion.map(|d| d + r.deletion_grace_days * DAY),
        "retention": r.to_json(st.cfg.trash_retention_days, st.cfg.history_retention_days),
    })))
}

async fn my_events(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let rows: Vec<(i64, String, String, Value, i64)> =
        sqlx::query_as("select event_id, kind, actor, detail, at_ms from privacy_events where user_id = $1 order by event_id desc limit 200").bind(user.user_id).fetch_all(&st.db).await?;
    Ok(Json(json!({ "items": rows.iter().map(|r| json!({ "id": r.0, "kind": r.1, "actor": r.2, "detail": r.3, "at_ms": r.4 })).collect::<Vec<_>>() })))
}

async fn get_retention(State(st): State<AppState>) -> Json<Value> {
    Json(st.cfg.retention.to_json(st.cfg.trash_retention_days, st.cfg.history_retention_days))
}

// ------------------------------------------------------------------------------- établissements

async fn require_org_admin(st: &AppState, org: Uuid, user: Uuid) -> ApiResult<()> {
    let role: Option<String> = sqlx::query_scalar(
        "select m.role from org_members m join orgs o on o.org_id = m.org_id where m.org_id = $1 and m.user_id = $2 and m.state = 'active' and o.deleted_at_ms is null",
    )
    .bind(org)
    .bind(user)
    .fetch_optional(&st.db)
    .await?;
    match role.as_deref() {
        None => Err(ApiError::not_found()),
        Some("member") => Err(ApiError::forbidden()),
        Some(_) => Ok(()),
    }
}

/// Le membre doit être un compte géré de cette organisation.
async fn require_managed_member(st: &AppState, org: Uuid, member: Uuid) -> ApiResult<()> {
    let p = profile(st, member).await?;
    if p.org_id != Some(org) {
        return Err(ApiError::not_found());
    }
    if !p.managed {
        return Err(ApiError::new(StatusCode::FORBIDDEN, "not_managed", "compte personnel : seul son titulaire peut exporter ou effacer ses données"));
    }
    Ok(())
}

async fn get_org_privacy(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    require_org_admin(&st, id, user.user_id).await?;
    let (edu, controls): (bool, Value) = sqlx::query_as("select education, controls from orgs where org_id = $1").bind(id).fetch_one(&st.db).await?;
    let p = controls.get("privacy").cloned().unwrap_or_else(|| json!({}));
    Ok(Json(json!({
        "education": edu,
        "minor_ai": p.get("minor_ai").and_then(Value::as_bool).unwrap_or(false),
        "departed_member_retention_days": p.get("departed_member_retention_days").cloned().unwrap_or(Value::Null),
    })))
}

/// Corps de `PUT /v1/orgs/{id}/privacy`.
#[derive(Deserialize)]
struct OrgPrivacyBody {
    education: Option<bool>,
    minor_ai: Option<bool>,
    /// Comptes gérés qui quittent l'établissement : effacement après N jours (`null` : jamais).
    #[serde(default, with = "double_option")]
    departed_member_retention_days: Option<Option<i64>>,
}

mod double_option {
    use serde::{Deserialize, Deserializer};
    pub fn deserialize<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<Option<T>>, D::Error> {
        Option::<T>::deserialize(d).map(Some)
    }
}

async fn put_org_privacy(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>, JsonBody(b): JsonBody<OrgPrivacyBody>) -> ApiResult<Json<Value>> {
    require_org_admin(&st, id, user.user_id).await?;
    if let Some(Some(d)) = b.departed_member_retention_days {
        if !(0..=3650).contains(&d) {
            return Err(ApiError::invalid("departed_member_retention_days : 0 à 3650"));
        }
    }
    let mut patch = serde_json::Map::new();
    if let Some(v) = b.minor_ai {
        patch.insert("minor_ai".into(), json!(v));
    }
    if let Some(v) = b.departed_member_retention_days {
        patch.insert("departed_member_retention_days".into(), json!(v));
    }
    sqlx::query(
        "update orgs set education = coalesce($2, education),
         controls = jsonb_set(controls, '{privacy}', coalesce(controls->'privacy', '{}'::jsonb) || $3::jsonb) where org_id = $1",
    )
    .bind(id)
    .bind(b.education)
    .bind(Value::Object(patch.clone()))
    .execute(&st.db)
    .await?;
    crate::orgs::audit_event(&st, id, "privacy.updated", Some(user.user_id), "org", &id.to_string(), json!({ "education": b.education, "privacy": patch })).await;
    get_org_privacy(State(st), user, Path(id)).await
}

/// Prévient l'élève (ou le membre) d'une action de son établissement.
async fn notify_member(st: &AppState, org: Uuid, member: Uuid, t: impl FnOnce(String) -> crate::mailer::Template) {
    let row: Option<(String, String)> = sqlx::query_as("select o.name, u.email from orgs o, users u where o.org_id = $1 and u.user_id = $2").bind(org).bind(member).fetch_optional(&st.db).await.ok().flatten();
    if let Some((name, email)) = row {
        let _ = crate::mailer::send(st, &email, t(name), None).await;
    }
}

async fn org_export(State(st): State<AppState>, user: AuthUser, Path((id, member)): Path<(Uuid, Uuid)>) -> ApiResult<(StatusCode, Json<Value>)> {
    require_org_admin(&st, id, user.user_id).await?;
    require_managed_member(&st, id, member).await?;
    let job = crate::jobs::enqueue(&st, "export", "gdpr_export", Some(member), json!({ "requested_by": user.user_id, "org_id": id })).await?;
    record(&st, member, "export_requested", &format!("org:{id}"), json!({ "job_id": job, "admin": user.user_id })).await;
    notify_member(&st, id, member, |org| crate::mailer::Template::SchoolExportNotice { org }).await;
    crate::orgs::audit_event(&st, id, "privacy.member_export", Some(user.user_id), "user", &member.to_string(), json!({ "job_id": job })).await;
    Ok((StatusCode::ACCEPTED, Json(json!({ "job_id": job, "state": "queued" }))))
}

async fn org_export_status(State(st): State<AppState>, user: AuthUser, Path((id, job)): Path<(Uuid, Uuid)>) -> ApiResult<Json<Value>> {
    require_org_admin(&st, id, user.user_id).await?;
    let row: Option<(String, Option<Value>, Option<Value>)> =
        sqlx::query_as("select state, result, error from jobs where job_id = $1 and queue = 'export' and input->>'org_id' = $2::text").bind(job).bind(id).fetch_optional(&st.db).await?;
    let (state, result, error) = row.ok_or_else(ApiError::not_found)?;
    let url = result.as_ref().and_then(|r| r["object_key"].as_str()).map(|k| crate::assets::signed_url(&st, "GET", &format!("/v1/blobs/{k}"), None, 3_600_000).0);
    Ok(Json(json!({ "job_id": job, "state": state, "url": url, "error": error })))
}

async fn org_erase(State(st): State<AppState>, user: AuthUser, Path((id, member)): Path<(Uuid, Uuid)>) -> ApiResult<Json<Value>> {
    require_org_admin(&st, id, user.user_id).await?;
    if member == user.user_id {
        return Err(ApiError::invalid("utilisez la suppression de votre propre compte"));
    }
    require_managed_member(&st, id, member).await?;
    let now = st.clock.now_ms();
    // Même délai de grâce qu'une demande du titulaire (erreur de manipulation réparable), puis
    // effacement complet par la maintenance.
    sqlx::query("update users set deletion_requested_at_ms = $2 where user_id = $1 and deleted_at_ms is null").bind(member).bind(now).execute(&st.db).await?;
    revoke_sessions(&st, RevokeFilter::User(member), "org_erasure").await?;
    record(&st, member, "erasure_requested", &format!("org:{id}"), json!({ "admin": user.user_id })).await;
    let at_ms = now + st.cfg.retention.deletion_grace_days * DAY;
    notify_member(&st, id, member, |org| crate::mailer::Template::SchoolErasure { org, at_ms }).await;
    crate::orgs::audit_event(&st, id, "privacy.member_erase", Some(user.user_id), "user", &member.to_string(), json!({})).await;
    Ok(Json(json!({ "deletion_at_ms": now + st.cfg.retention.deletion_grace_days * DAY })))
}

// ------------------------------------------------------------------------------- opérateur

/// Jeton d'opérateur (`DOWZE_NOTE_OPERATOR_TOKEN`).
pub(crate) fn require_operator(st: &AppState, headers: &HeaderMap) -> ApiResult<()> {
    let expected = st.rights.settings.operator_token.as_deref().ok_or_else(ApiError::not_found)?;
    let got = headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    if crate::rights::google_token_eq(expected, got) {
        Ok(())
    } else {
        Err(ApiError::new(StatusCode::UNAUTHORIZED, "unauthenticated", "jeton d'opérateur invalide"))
    }
}

/// Après une restauration de sauvegarde : ré-applique chaque effacement journalisé dont le
/// compte est réapparu (procédure de `docs/conformite/sauvegardes.md`).
async fn replay_deletions(State(st): State<AppState>, headers: HeaderMap) -> ApiResult<Json<Value>> {
    require_operator(&st, &headers)?;
    let n = replay_erasures(&st).await.map_err(|e| ApiError::internal(e.to_string()))?;
    Ok(Json(json!({ "replayed": n })))
}

/// Ré-applique les effacements journalisés (comptes non effacés dans la base restaurée).
pub async fn replay_erasures(st: &AppState) -> anyhow::Result<u64> {
    let users: Vec<Uuid> = sqlx::query_scalar(
        "select distinct e.user_id from privacy_events e join users u on u.user_id = e.user_id where e.kind = 'account_erased' and u.deleted_at_ms is null",
    )
    .fetch_all(&st.db)
    .await?;
    for u in &users {
        erase_user(st, *u, "operator").await?;
    }
    Ok(users.len() as u64)
}

// ------------------------------------------------------------------------------- effacement

/// Effacement complet d'un compte (après le délai de grâce, ou immédiat pour un enfant).
/// Idempotent. Renvoie le nombre de lignes et d'objets supprimés.
pub async fn erase_user(st: &AppState, user: Uuid, actor: &str) -> anyhow::Result<Value> {
    let now = st.clock.now_ms();
    let mut objects: Vec<String> = Vec::new();
    let mut rows: u64 = 0;
    revoke_sessions(st, RevokeFilter::User(user), "account_erased").await.map_err(|e| anyhow::anyhow!("{e:?}"))?;
    // Sign in with Apple : jetons révoqués chez Apple avant d'oublier l'identité.
    let (apple_revoked, apple_failed) = crate::auth::apple::revoke_user(st, user, None).await;
    let mut tx = st.db.begin().await?;
    // Objets à supprimer après validation : archives d'export, galerie.
    objects.extend(sqlx::query_scalar::<_, String>("select result->>'object_key' from jobs where user_id = $1 and result ? 'object_key' and queue = 'export'").bind(user).fetch_all(&mut *tx).await?);
    objects.extend(sqlx::query_scalar::<_, String>("select snapshot_key from gallery_items where user_id = $1").bind(user).fetch_all(&mut *tx).await?);
    // Espaces partagés possédés avec d'autres membres : transmis au plus ancien membre (le
    // contenu commun survit au départ de son créateur).
    let shared: Vec<Uuid> = sqlx::query_scalar("select workspace_id from workspaces where owner_id = $1 and kind = 'shared' and deleted_at_ms is null").bind(user).fetch_all(&mut *tx).await?;
    for ws in shared {
        let heir: Option<Uuid> = sqlx::query_scalar(
            "select user_id from workspace_members where workspace_id = $1 and user_id <> $2 order by (role = 'admin') desc, added_at_ms limit 1",
        )
        .bind(ws)
        .bind(user)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(h) = heir {
            sqlx::query("update workspaces set owner_id = $2 where workspace_id = $1").bind(ws).bind(h).execute(&mut *tx).await?;
            sqlx::query("update workspace_members set role = 'owner' where workspace_id = $1 and user_id = $2").bind(ws).bind(h).execute(&mut *tx).await?;
            sqlx::query("delete from workspace_members where workspace_id = $1 and user_id = $2").bind(ws).bind(user).execute(&mut *tx).await?;
        }
    }
    // Notes privées (et des espaces restés sans membre) : purgées et vidées tout de suite
    // (journal, instantanés, miniatures, index, titre). Notes des espaces partagés d'autrui :
    // transférées au propriétaire de l'espace.
    let private: Vec<Uuid> = sqlx::query_scalar(
        "update notes n set purged_at_ms = coalesce(n.purged_at_ms, $2), link_token = null, title = '' from workspaces w
         where w.workspace_id = n.workspace_id and n.owner_id = $1 and (w.kind = 'private' or w.owner_id = $1) returning n.note_id",
    )
    .bind(user)
    .bind(now)
    .fetch_all(&mut *tx)
    .await?;
    sqlx::query("update notes n set owner_id = w.owner_id from workspaces w where w.workspace_id = n.workspace_id and n.owner_id = $1 and w.kind = 'shared' and w.owner_id <> $1")
        .bind(user)
        .execute(&mut *tx)
        .await?;
    let mut assets: Vec<String> = Vec::new();
    for id in &private {
        rows += sqlx::query("delete from note_ops where note_id = $1").bind(id).execute(&mut *tx).await?.rows_affected();
        objects.extend(sqlx::query_scalar::<_, String>("delete from note_snapshots where note_id = $1 returning object_key").bind(id).fetch_all(&mut *tx).await?);
        objects.extend(sqlx::query_scalar::<_, String>("delete from thumbnails where note_id = $1 returning object_key").bind(id).fetch_all(&mut *tx).await?);
        assets.extend(sqlx::query_scalar::<_, String>("delete from asset_refs where note_id = $1 returning sha512").bind(id).fetch_all(&mut *tx).await?);
        for q in [
            "delete from search_indexes where note_id = $1",
            "delete from comments where note_id = $1",
            "delete from note_members where note_id = $1",
            "delete from note_invites where note_id = $1",
            "delete from note_user_state where note_id = $1",
            "delete from link_visits where note_id = $1",
            "delete from access_requests where note_id = $1",
            "delete from replicas where note_id = $1",
        ] {
            rows += sqlx::query(q).bind(id).execute(&mut *tx).await?.rows_affected();
        }
        sqlx::query("update notes set head_seq = 0, size_bytes = 0, field_clock = '{}'::jsonb, folder_id = null where note_id = $1").bind(id).execute(&mut *tx).await?;
    }
    // Espaces privés et partagés possédés : dossiers supprimés, nom effacé.
    rows += sqlx::query("delete from folders f using workspaces w where w.workspace_id = f.workspace_id and w.owner_id = $1").bind(user).execute(&mut *tx).await?.rows_affected();
    sqlx::query("update workspaces set name = '', description = null, deleted_at_ms = coalesce(deleted_at_ms, $2) where owner_id = $1").bind(user).bind(now).execute(&mut *tx).await?;
    // Contributions dans les notes d'autrui : conservées (contenu partagé), auteur pseudonymisé.
    sqlx::query("update comments set author_user_id = null where author_user_id = $1").bind(user).execute(&mut *tx).await?;
    sqlx::query("update note_invites set invited_by = null where invited_by = $1").bind(user).execute(&mut *tx).await?;
    sqlx::query("update replicas set user_id = null, device_id = null where user_id = $1").bind(user).execute(&mut *tx).await?;
    sqlx::query("update assets set created_by = null where created_by = $1").bind(user).execute(&mut *tx).await?;
    sqlx::query("update support_requests set user_id = null, message = '', attachments = '[]'::jsonb, diagnostics = null where user_id = $1").bind(user).execute(&mut *tx).await?;
    let email: Option<String> = sqlx::query_scalar("select email from users where user_id = $1").bind(user).fetch_optional(&mut *tx).await?;
    if let Some(e) = &email {
        rows += sqlx::query("delete from note_invites where email = $1").bind(e).execute(&mut *tx).await?.rows_affected();
    }
    // Tables propres à l'utilisateur.
    for q in [
        "delete from sessions where user_id = $1",
        "delete from auth_tokens where user_id = $1",
        "delete from oauth_codes where user_id = $1",
        "delete from oauth_states where user_id = $1",
        "delete from idempotency_keys where user_id = $1",
        "delete from usage_counters where user_id = $1",
        "delete from code_redemptions where user_id = $1",
        "delete from redeem_codes where owner_user_id = $1 and kind = 'referral'",
        "delete from org_members where user_id = $1",
        "delete from org_join_requests where user_id = $1",
        "delete from workspace_members where user_id = $1",
        "delete from note_user_state where user_id = $1",
        "delete from note_members where user_id = $1",
        "delete from link_visits where user_id = $1",
        "delete from access_requests where user_id = $1",
        "delete from library_log where user_id = $1",
        "delete from library_mutations where user_id = $1",
        "delete from jobs where user_id = $1",
        "delete from study_sessions where user_id = $1",
        "delete from chat_threads where user_id = $1",
        "delete from live_sessions where user_id = $1",
        "delete from calendar_connections where user_id = $1",
        "delete from calendar_links where user_id = $1",
        "delete from manual_events where user_id = $1",
        "delete from calendar_ics_subscriptions where user_id = $1",
        "delete from calendar_items where user_id = $1",
        "delete from calendar_seq where user_id = $1",
        "delete from syllabus_extractions where user_id = $1",
        "delete from ai_reports where user_id = $1",
        "delete from gallery_items where user_id = $1",
        "delete from stickers where user_id = $1",
        "delete from connected_apps where user_id = $1",
        "delete from mcp_auth_requests where user_id = $1",
        "delete from license_activations where user_id = $1",
        "delete from billing_accounts where user_id = $1",
        "delete from subscriptions where user_id = $1",
        "delete from federated_identities where user_id = $1",
        "delete from devices where user_id = $1",
    ] {
        rows += sqlx::query(q).bind(user).execute(&mut *tx).await?.rows_affected();
    }
    // Pierre tombale : aucune donnée personnelle (ni e-mail, ni nom, ni réglages, ni âge).
    sqlx::query(
        "update users set deleted_at_ms = coalesce(deleted_at_ms, $2), email = 'deleted+' || user_id::text || '@invalid', email_verified = false, display_name = '',
         password_hash = null, avatar_url = null, persona = null, timezone = 'UTC', settings = '{}'::jsonb, recovery_email = null, ai_enabled = false,
         age_band = null, age_declared_at_ms = null where user_id = $1",
    )
    .bind(user)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    // Assets devenus orphelins : supprimés tout de suite plutôt qu'après 30 jours.
    assets.sort();
    assets.dedup();
    let mut freed = 0u64;
    for sha in &assets {
        let gone: Option<String> = sqlx::query_scalar("delete from assets a where a.sha512 = $1 and not exists (select 1 from asset_refs r where r.sha512 = a.sha512) returning object_key")
            .bind(sha)
            .fetch_optional(&st.db)
            .await?;
        if let Some(k) = gone {
            objects.push(k);
            freed += 1;
        }
    }
    objects.extend(private.iter().map(|id| format!("thumbnails/{id}")));
    objects.sort();
    objects.dedup();
    let mut deleted_objects = 0u64;
    for k in &objects {
        match st.store.delete(k).await {
            Ok(()) => deleted_objects += 1,
            Err(e) => tracing::warn!(error = %e, key = %k, "effacement : objet non supprimé"),
        }
    }
    let report = json!({ "rows": rows, "notes": private.len(), "assets": freed, "objects": deleted_objects, "apple_tokens_revoked": apple_revoked, "apple_revocation_failures": apple_failed });
    record(st, user, "account_erased", actor, report.clone()).await;
    Ok(report)
}

// ------------------------------------------------------------------------------- rétention

/// Passe de rétention (appelée par la maintenance).
pub async fn sweep(st: &AppState) -> anyhow::Result<()> {
    let r = st.cfg.retention.clone();
    let now = st.clock.now_ms();
    // (Comptes dont la suppression est échue : `account::purge_deleted_accounts`.)
    // Comptes gérés ayant quitté un établissement qui fixe un délai.
    let departed: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "select m.user_id, o.org_id from org_members m join orgs o on o.org_id = m.org_id join users u on u.user_id = m.user_id
         where m.state = 'left' and u.account_kind = 'managed' and u.deleted_at_ms is null and u.deletion_requested_at_ms is null
           and (o.controls->'privacy'->>'departed_member_retention_days') is not null
           and m.left_at_ms < $1 - ((o.controls->'privacy'->>'departed_member_retention_days')::bigint * $2)
           and not exists (select 1 from org_members x where x.user_id = m.user_id and x.state = 'active')",
    )
    .bind(now)
    .bind(DAY)
    .fetch_all(&st.db)
    .await?;
    for (u, org) in departed {
        sqlx::query("update users set deletion_requested_at_ms = $2 where user_id = $1").bind(u).bind(now).execute(&st.db).await?;
        record(st, u, "erasure_requested", &format!("org:{org}"), json!({ "reason": "departed_member_retention" })).await;
    }
    // Archives d'export expirées.
    let old: Vec<(Uuid, String)> = sqlx::query_as(
        "select job_id, result->>'object_key' from jobs where queue = 'export' and result ? 'object_key' and updated_at_ms < $1 and not coalesce((result->>'object_deleted')::boolean, false)",
    )
    .bind(now - r.export_days * DAY)
    .fetch_all(&st.db)
    .await?;
    for (job, key) in old {
        let _ = st.store.delete(&key).await;
        sqlx::query("update jobs set result = result || '{\"object_deleted\": true}'::jsonb where job_id = $1").bind(job).execute(&st.db).await?;
    }
    sqlx::query("delete from jobs where state in ('succeeded', 'failed', 'cancelled') and updated_at_ms < $1").bind(now - r.finished_jobs_days * DAY).execute(&st.db).await?;
    sqlx::query("delete from support_requests where created_at_ms < $1").bind(now - r.support_days * DAY).execute(&st.db).await?;
    sqlx::query("delete from telemetry_events where at_ms < $1").bind(now - r.telemetry_days * DAY).execute(&st.db).await?;
    sqlx::query("delete from sessions where (revoked_at_ms is not null and revoked_at_ms < $1) or refresh_expires_at_ms < $1").bind(now - r.sessions_days * DAY).execute(&st.db).await?;
    sqlx::query("delete from privacy_events where at_ms < $1").bind(now - r.privacy_events_days * DAY).execute(&st.db).await?;
    if r.org_audit_days > 0 {
        sqlx::query("delete from audit_events where at_ms < $1").bind(now - r.org_audit_days * DAY).execute(&st.db).await?;
    }
    if r.ai_chat_days > 0 {
        sqlx::query("delete from chat_threads where updated_at_ms < $1").bind(now - r.ai_chat_days * DAY).execute(&st.db).await?;
    }
    Ok(())
}

// ------------------------------------------------------------------------------- export

/// Fichiers ajoutés à l'archive d'export (au-delà du profil, des appareils et des notes) :
/// `(chemin, contenu)`. Les secrets (jetons chiffrés, empreintes) sont exclus.
pub async fn export_extras(st: &AppState, user: Uuid, notes: &[Uuid]) -> anyhow::Result<Vec<(String, Vec<u8>)>> {
    async fn agg(st: &AppState, user: Uuid, q: &str) -> anyhow::Result<Value> {
        let sql = format!("select coalesce(jsonb_agg(j), '[]'::jsonb) from ({q}) s(j)");
        Ok(sqlx::query_scalar(&sql).bind(user).fetch_one(&st.db).await?)
    }
    let sets: [(&str, &str); 23] = [
        ("compte/sessions.json", "select to_jsonb(t) from sessions t where user_id = $1"),
        ("compte/comptes-lies.json", "select to_jsonb(t) from federated_identities t where user_id = $1"),
        ("compte/applications-connectees.json", "select to_jsonb(t) - 'token_hash' from connected_apps t where user_id = $1"),
        ("compte/confidentialite.json", "select to_jsonb(t) from privacy_events t where user_id = $1"),
        ("bibliotheque/espaces.json", "select to_jsonb(w) from workspaces w where w.owner_id = $1 or exists (select 1 from workspace_members m where m.workspace_id = w.workspace_id and m.user_id = $1)"),
        ("bibliotheque/dossiers.json", "select to_jsonb(f) from folders f join workspaces w on w.workspace_id = f.workspace_id where w.owner_id = $1"),
        ("bibliotheque/etat-par-note.json", "select to_jsonb(t) from note_user_state t where user_id = $1"),
        ("bibliotheque/partages-recus.json", "select to_jsonb(t) from note_members t where user_id = $1"),
        ("bibliotheque/commentaires-ailleurs.json", "select to_jsonb(c) from comments c join notes n on n.note_id = c.note_id where c.author_user_id = $1 and n.owner_id <> $1"),
        ("ia/discussions.json", "select to_jsonb(t) || jsonb_build_object('turns', (select coalesce(jsonb_agg(to_jsonb(x) order by x.turn_index), '[]'::jsonb) from chat_turns x where x.thread_id = t.thread_id)) from chat_threads t where user_id = $1"),
        ("ia/revisions.json", "select to_jsonb(t) from study_sessions t where user_id = $1"),
        ("ia/transcriptions-direct.json", "select to_jsonb(t) from live_sessions t where user_id = $1"),
        ("ia/syllabus.json", "select to_jsonb(t) from syllabus_extractions t where user_id = $1"),
        ("ia/compteurs.json", "select to_jsonb(t) from usage_counters t where user_id = $1"),
        ("ia/signalements.json", "select to_jsonb(t) from ai_reports t where user_id = $1"),
        ("calendrier/connexions.json", "select to_jsonb(t) - 'refresh_token_enc' from calendar_connections t where user_id = $1"),
        ("calendrier/abonnements-ics.json", "select to_jsonb(t) - 'url_enc' from calendar_ics_subscriptions t where user_id = $1"),
        ("calendrier/evenements.json", "select to_jsonb(t) from calendar_items t where user_id = $1"),
        ("calendrier/evenements-manuels.json", "select to_jsonb(t) from manual_events t where user_id = $1"),
        ("calendrier/liens.json", "select to_jsonb(t) from calendar_links t where user_id = $1"),
        ("organisation/adhesions.json", "select to_jsonb(m) || jsonb_build_object('org_name', o.name) from org_members m join orgs o on o.org_id = m.org_id where m.user_id = $1"),
        ("facturation/droits.json", "select to_jsonb(g) from entitlement_grants g where g.subject_kind = 'user' and g.subject_id = $1"),
        ("divers/galerie-autocollants-assistance.json", "select jsonb_build_object('galerie', (select coalesce(jsonb_agg(to_jsonb(g)), '[]'::jsonb) from gallery_items g where g.user_id = $1), 'autocollants', (select coalesce(jsonb_agg(to_jsonb(s)), '[]'::jsonb) from stickers s where s.user_id = $1), 'assistance', (select coalesce(jsonb_agg(to_jsonb(r)), '[]'::jsonb) from support_requests r where r.user_id = $1))"),
    ];
    let mut out = Vec::new();
    for (path, q) in sets {
        let v = agg(st, user, q).await?;
        out.push((path.to_string(), serde_json::to_vec_pretty(&v)?));
    }
    // Contenus binaires des notes (images, PDF, audio) : intégrés jusqu'au budget, liens signés
    // (validité de l'export) au-delà.
    let mut budget = st.cfg.retention.export_embed_bytes;
    let mut manifest = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for id in notes {
        let rows: Vec<(String, i64, String, String)> = sqlx::query_as(
            "select a.sha512, a.size_bytes, a.mime, a.object_key from asset_refs r join assets a on a.sha512 = r.sha512 where r.note_id = $1 and a.state = 'available'",
        )
        .bind(id)
        .fetch_all(&st.db)
        .await?;
        for (sha, size, mime, key) in rows {
            if !seen.insert(sha.clone()) {
                continue;
            }
            let size_u = size.max(0) as u64;
            let mut entry = json!({ "sha512": sha, "size_bytes": size, "mime": mime });
            if size_u <= budget {
                if let Ok(data) = st.store.get(&key).await {
                    budget -= size_u;
                    let p = format!("assets/{sha}");
                    entry["file"] = json!(p);
                    out.push((p, data.to_vec()));
                    manifest.push(entry);
                    continue;
                }
            }
            let (url, exp) = crate::assets::signed_url(st, "GET", &format!("/v1/blobs/{key}"), None, st.cfg.retention.export_days * DAY);
            entry["url"] = json!(url);
            entry["url_expires_at_ms"] = json!(exp);
            manifest.push(entry);
        }
    }
    out.push(("assets/manifeste.json".into(), serde_json::to_vec_pretty(&manifest)?));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(band: Option<AgeBand>, managed: bool, minor_ai: bool) -> Profile {
        Profile { band, managed, org_id: managed.then(Uuid::nil), education: managed, org_minor_ai: minor_ai, ai_enabled: true }
    }

    #[test]
    fn bands_and_ai_restrictions() {
        let r = Retention::default();
        assert_eq!(AgeBand::of_age(12, &r), AgeBand::Child);
        assert_eq!(AgeBand::of_age(13, &r), AgeBand::Minor);
        assert_eq!(AgeBand::of_age(15, &r), AgeBand::Minor);
        assert_eq!(AgeBand::of_age(16, &r), AgeBand::Adult);
        assert_eq!(ai_restriction(&p(None, false, false)), None);
        assert_eq!(ai_restriction(&p(Some(AgeBand::Adult), true, false)), None);
        assert_eq!(ai_restriction(&p(Some(AgeBand::Minor), false, false)), None, "mineur, compte personnel : choix explicite");
        assert_eq!(ai_restriction(&p(Some(AgeBand::Minor), true, false)), Some("ai_disabled_minor_org"));
        assert_eq!(ai_restriction(&p(Some(AgeBand::Minor), true, true)), None);
        assert_eq!(ai_restriction(&p(Some(AgeBand::Child), false, true)), Some("ai_disabled_minor"));
        assert_eq!(ai_restriction(&p(Some(AgeBand::Child), true, true)), None);
    }
}
