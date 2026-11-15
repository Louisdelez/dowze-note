//! Droits : plans, capacités, limites et compteurs d'usage (§3, `offres-quotas.md`).
//!
//! Le serveur est la seule autorité. Les plans sont lus dans la table `plans` (rechargée
//! toutes les minutes) ; le plan effectif d'un utilisateur est le meilleur de son abonnement
//! personnel et du plan de son organisation. Les compteurs sont incrémentés de façon atomique
//! (toutes les fenêtres d'une même clé sont vérifiées dans une transaction).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::bus::{BusEvent, UserEvent};
use crate::error::{ApiError, ApiResult};
use crate::AppState;

/// Définition d'un compteur dans un plan.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CounterDef {
    /// Clé (`ai_actions`…).
    pub key: String,
    /// Fenêtre.
    pub window: String,
    /// Plafond (`None` = illimité).
    pub limit: Option<i64>,
}

/// Plan.
#[derive(Clone, Debug, Serialize)]
pub struct Plan {
    /// Identifiant.
    pub plan: String,
    /// Nom affiché.
    pub display_name: String,
    /// Payant.
    pub paid: bool,
    /// Ordre (le plus grand l'emporte).
    pub sort: i32,
    /// Capacités.
    pub capabilities: BTreeMap<String, bool>,
    /// Limites.
    pub limits: BTreeMap<String, Value>,
    /// Compteurs.
    pub counters: Vec<CounterDef>,
    /// Prix.
    pub prices: Value,
}

impl Plan {
    /// Capacité présente.
    pub fn has(&self, cap: &str) -> bool {
        self.capabilities.get(cap).copied().unwrap_or(false)
    }
    /// Limite numérique (`None` = illimitée ou absente).
    pub fn limit(&self, key: &str) -> Option<i64> {
        self.limits.get(key).and_then(Value::as_i64)
    }
}

/// Liste fermée des capacités (§3).
pub const CAPABILITIES: &[&str] = &[
    "unlimited_notes", "third_party_backup", "handwriting_search", "handwriting_convert", "math_convert", "ai_summaries", "ai_study",
    "ai_chat", "ai_realtime_notes", "transcription", "live_transcription", "youtube_import", "link_sharing", "live_collaboration",
    "shared_workspaces", "audit_log", "admin_controls", "mdm",
];

/// Cache des plans.
#[derive(Default)]
pub struct Plans {
    inner: RwLock<HashMap<String, Arc<Plan>>>,
}

impl Plans {
    /// Recharge depuis la base.
    pub async fn reload(&self, db: &PgPool) -> anyhow::Result<()> {
        type Row = (String, String, bool, i32, Value, Value, Value, Value);
        let rows: Vec<Row> = sqlx::query_as("select plan, display_name, paid, sort, capabilities, limits, counters, prices from plans").fetch_all(db).await?;
        let mut m = HashMap::new();
        for (plan, display_name, paid, sort, caps, limits, counters, prices) in rows {
            let capabilities: BTreeMap<String, bool> = serde_json::from_value(caps).unwrap_or_default();
            let limits: BTreeMap<String, Value> = serde_json::from_value(limits).unwrap_or_default();
            let counters: Vec<CounterDef> = serde_json::from_value(counters).unwrap_or_default();
            m.insert(plan.clone(), Arc::new(Plan { plan, display_name, paid, sort, capabilities, limits, counters, prices }));
        }
        *self.inner.write() = m;
        Ok(())
    }
    /// Plan par nom.
    pub fn get(&self, name: &str) -> Option<Arc<Plan>> {
        self.inner.read().get(name).cloned()
    }
    /// Tous les plans, triés.
    pub fn all(&self) -> Vec<Arc<Plan>> {
        let mut v: Vec<Arc<Plan>> = self.inner.read().values().cloned().collect();
        v.sort_by_key(|p| p.sort);
        v
    }
}

/// Droits effectifs d'un utilisateur.
#[derive(Clone, Debug)]
pub struct Entitlements {
    /// Plan.
    pub plan: Arc<Plan>,
    /// Origine (`none`, `stripe`, `apple`, `google`, `org`, `code`, `trial`…).
    pub source: String,
    /// État de l'abonnement.
    pub state: Option<String>,
    /// Renouvellement.
    pub renews_at_ms: Option<i64>,
    /// Expiration.
    pub expires_at_ms: Option<i64>,
    /// Fin d'essai.
    pub trial_ends_at_ms: Option<i64>,
    /// IA coupée par l'organisation.
    pub org_ai_disabled: bool,
    /// Organisation active.
    pub org_id: Option<Uuid>,
    /// Contrôles de l'organisation (politiques appliquées aussi par les clients).
    pub org_controls: Option<Value>,
    /// Le membre occupe un siège et l'abonnement de l'organisation est actif : le plan de
    /// l'organisation s'applique.
    pub org_seat_active: bool,
    /// État de facturation de l'organisation (`trialing`, `active`, `past_due`, `cancelled`,
    /// `inactive`).
    pub org_billing_state: Option<String>,
    /// Délai de grâce (paiement en échec) en cours jusqu'à.
    pub grace_until_ms: Option<i64>,
    /// Résiliation programmée.
    pub cancel_at_ms: Option<i64>,
}

/// Début de la fenêtre courante et prochaine remise à zéro.
pub fn window_bounds(window: &str, now: i64) -> (i64, Option<i64>) {
    const H: i64 = 3_600_000;
    const D: i64 = 86_400_000;
    match window {
        "hourly" => {
            let s = now.div_euclid(H) * H;
            (s, Some(s + H))
        }
        "daily" => {
            let s = now.div_euclid(D) * D;
            (s, Some(s + D))
        }
        "monthly" => {
            // Mois calendaire UTC (le fuseau du compte n'est pas encore appliqué : voir README).
            let days = now.div_euclid(D);
            let (y, m, _) = civil_from_days(days);
            let start = days_from_civil(y, m, 1) * D;
            let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
            (start, Some(days_from_civil(ny, nm, 1) * D))
        }
        _ => (0, None),
    }
}

// Conversions de calendrier (algorithme de H. Hinnant, domaine public).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Calcule les droits effectifs.
pub async fn load(st: &AppState, user_id: Uuid) -> ApiResult<Entitlements> {
    let now = st.clock.now_ms();
    type SubRow = (String, String, String, Option<i64>, Option<i64>, Option<i64>, Option<i64>, Option<i64>);
    let sub: Option<SubRow> = sqlx::query_as(
        "select plan, source, state, renews_at_ms, expires_at_ms, trial_ends_at_ms, grace_until_ms, cancel_at_ms from subscriptions where user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(&st.db)
    .await?;
    // Droits expirés depuis la dernière évaluation : réévalués (repli sur un autre octroi).
    if let Some(r) = &sub {
        let stale = r.4.is_some_and(|x| x <= now) && r.2 != "expired" && r.1 != "none";
        if stale && Box::pin(crate::rights::recompute_user(st, user_id)).await.unwrap_or(false) {
            return Box::pin(load(st, user_id)).await;
        }
    }
    let org: Option<(Uuid, String, Value, bool, String, Option<i64>)> = sqlx::query_as(
        "select o.org_id, o.plan, o.controls, m.seat, o.billing_state, o.plan_expires_at_ms from org_members m join orgs o on o.org_id = m.org_id
         where m.user_id = $1 and m.state = 'active' and o.deleted_at_ms is null limit 1",
    )
    .bind(user_id)
    .fetch_optional(&st.db)
    .await?;
    let default = st.plans.get(&st.cfg.default_plan).or_else(|| st.plans.get("free")).ok_or_else(|| ApiError::internal("plan par défaut absent"))?;
    let mut e = Entitlements {
        plan: default,
        source: "none".into(),
        state: None,
        renews_at_ms: None,
        expires_at_ms: None,
        trial_ends_at_ms: None,
        org_ai_disabled: false,
        org_id: None,
        org_controls: None,
        org_seat_active: false,
        org_billing_state: None,
        grace_until_ms: None,
        cancel_at_ms: None,
    };
    if let Some((plan, source, state, renews, expires, trial_ends, grace, cancel_at)) = sub {
        let live = matches!(state.as_str(), "active" | "trialing" | "past_due" | "cancelled") && expires.is_none_or(|x| x > now)
            && (state != "trialing" || trial_ends.is_none_or(|t| t > now));
        if live {
            if let Some(p) = st.plans.get(&plan) {
                e.plan = p;
                e.source = source;
            }
        }
        e.state = Some(state);
        e.grace_until_ms = grace.filter(|g| *g > now);
        e.cancel_at_ms = cancel_at;
        e.renews_at_ms = renews;
        e.expires_at_ms = expires;
        e.trial_ends_at_ms = trial_ends;
    }
    if let Some((org_id, plan, controls, seat, billing_state, plan_expires)) = org {
        e.org_id = Some(org_id);
        e.org_ai_disabled = controls.get("ai").and_then(Value::as_bool) == Some(false);
        e.org_controls = Some(controls);
        // Le plan de l'organisation ne s'applique qu'avec un siège et un abonnement vivant.
        let live = billing_state != "inactive" && plan_expires.is_none_or(|x| x > now);
        e.org_seat_active = seat && live;
        e.org_billing_state = Some(billing_state);
        if let Some(p) = st.plans.get(&plan).filter(|_| e.org_seat_active) {
            if p.sort > e.plan.sort {
                e.plan = p;
                e.source = "org".into();
            }
        }
    }
    Ok(e)
}

/// Exige une capacité.
pub async fn require(st: &AppState, user_id: Uuid, cap: &str) -> ApiResult<Entitlements> {
    let e = load(st, user_id).await?;
    if !e.plan.has(cap) {
        return Err(ApiError::capability(cap));
    }
    Ok(e)
}

/// Exige que l'IA soit permise (compte et organisation), puis une capacité.
pub async fn require_ai(st: &AppState, user_id: Uuid, cap: &str) -> ApiResult<Entitlements> {
    let enabled: bool = sqlx::query_scalar("select ai_enabled from users where user_id = $1").bind(user_id).fetch_one(&st.db).await?;
    let e = load(st, user_id).await?;
    if !enabled || e.org_ai_disabled {
        return Err(ApiError::new(axum::http::StatusCode::FORBIDDEN, "ai_disabled", "IA désactivée"));
    }
    crate::compliance::require_ai_age(st, user_id).await?;
    if !e.plan.has(cap) {
        return Err(ApiError::capability(cap));
    }
    Ok(e)
}

/// Consomme `amount` unités d'un compteur (toutes fenêtres). Refus `quota_exceeded` sans
/// rien incrémenter si une fenêtre déborderait.
pub async fn consume(st: &AppState, ent: &Entitlements, user_id: Uuid, key: &str, amount: i64) -> ApiResult<()> {
    let now = st.clock.now_ms();
    let defs: Vec<&CounterDef> = ent.plan.counters.iter().filter(|c| c.key == key).collect();
    let mut tx = st.db.begin().await?;
    for d in &defs {
        let (start, resets) = window_bounds(&d.window, now);
        let ok: Option<i64> = sqlx::query_scalar(
            "insert into usage_counters (user_id, counter, window_start_ms, used) values ($1,$2,$3,$4)
             on conflict (user_id, counter, window_start_ms) do update set used = usage_counters.used + excluded.used
             where $5::bigint is null or usage_counters.used + excluded.used <= $5
             returning used",
        )
        .bind(user_id)
        .bind(key)
        .bind(start)
        .bind(amount)
        .bind(d.limit)
        .fetch_optional(&mut *tx)
        .await?;
        let over_on_insert = d.limit.is_some_and(|l| amount > l);
        if ok.is_none() || over_on_insert {
            tx.rollback().await?;
            return Err(ApiError::quota(key, resets));
        }
    }
    if defs.is_empty() {
        // Compteur non plafonné par ce plan : on garde l'usage pour l'affichage.
        sqlx::query(
            "insert into usage_counters (user_id, counter, window_start_ms, used) values ($1,$2,0,$3)
             on conflict (user_id, counter, window_start_ms) do update set used = usage_counters.used + excluded.used",
        )
        .bind(user_id)
        .bind(key)
        .bind(amount)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Vérifie sans consommer (pour les ops de commentaire : on consomme à l'acceptation).
pub async fn remaining(st: &AppState, ent: &Entitlements, user_id: Uuid, key: &str) -> ApiResult<Option<(i64, Option<i64>)>> {
    let now = st.clock.now_ms();
    let mut best: Option<(i64, Option<i64>)> = None;
    for d in ent.plan.counters.iter().filter(|c| c.key == key) {
        let Some(limit) = d.limit else { continue };
        let (start, resets) = window_bounds(&d.window, now);
        let used: Option<i64> = sqlx::query_scalar("select used from usage_counters where user_id = $1 and counter = $2 and window_start_ms = $3")
            .bind(user_id)
            .bind(key)
            .bind(start)
            .fetch_optional(&st.db)
            .await?;
        let left = limit - used.unwrap_or(0);
        if best.is_none_or(|(b, _)| left < b) {
            best = Some((left, resets));
        }
    }
    Ok(best)
}

/// Nombre de notes possédées non purgées.
pub async fn owned_notes(db: &PgPool, user_id: Uuid) -> ApiResult<i64> {
    Ok(sqlx::query_scalar("select count(*) from notes where owner_id = $1 and purged_at_ms is null").bind(user_id).fetch_one(db).await?)
}

/// Vérifie la limite de notes avant une création, duplication, importation ou restauration.
pub async fn check_note_limit(st: &AppState, user_id: Uuid, adding: i64) -> ApiResult<()> {
    let e = load(st, user_id).await?;
    if e.plan.has("unlimited_notes") {
        return Ok(());
    }
    if let Some(max) = e.plan.limit("max_notes") {
        if owned_notes(&st.db, user_id).await? + adding > max {
            return Err(ApiError::new(axum::http::StatusCode::FORBIDDEN, "note_limit_reached", "limite de notes atteinte")
                .with_details(json!({ "max_notes": max })));
        }
    }
    Ok(())
}

/// JSON de §3.
pub async fn to_json(st: &AppState, user_id: Uuid) -> ApiResult<Value> {
    let e = load(st, user_id).await?;
    let now = st.clock.now_ms();
    let mut counters = Vec::new();
    for d in &e.plan.counters {
        let (start, resets) = window_bounds(&d.window, now);
        let used: Option<i64> = sqlx::query_scalar("select used from usage_counters where user_id = $1 and counter = $2 and window_start_ms = $3")
            .bind(user_id)
            .bind(&d.key)
            .bind(start)
            .fetch_optional(&st.db)
            .await?;
        counters.push(json!({ "key": d.key, "used": used.unwrap_or(0), "limit": d.limit, "window": d.window, "resets_at_ms": resets }));
    }
    let caps: BTreeMap<&str, bool> = CAPABILITIES.iter().map(|c| (*c, e.plan.has(c))).collect();
    let trial = e.trial_ends_at_ms.filter(|t| *t > now && e.state.as_deref() == Some("trialing")).map(|t| json!({ "ends_at_ms": t }));
    let org = match e.org_id {
        Some(id) => {
            let (role, seat): (String, bool) = sqlx::query_as("select role, seat from org_members where org_id = $1 and user_id = $2 and state = 'active'").bind(id).bind(user_id).fetch_one(&st.db).await?;
            json!({ "org_id": id, "role": role, "seat": seat, "billing_state": e.org_billing_state, "plan_applies": e.org_seat_active })
        }
        None => Value::Null,
    };
    Ok(json!({
        "plan": e.plan.plan, "plan_name": e.plan.display_name, "paid": e.plan.paid, "plan_source": e.source, "state": e.state,
        "renews_at_ms": e.renews_at_ms, "expires_at_ms": e.expires_at_ms, "cancel_at_ms": e.cancel_at_ms, "grace_until_ms": e.grace_until_ms,
        "trial": trial, "capabilities": caps, "limits": e.plan.limits, "counters": counters,
        "ai_disabled_by_org": e.org_ai_disabled, "org": org,
        "policies": crate::rights::policies::effective(e.org_controls.as_ref()),
    }))
}

/// Publie `entitlements.changed` (§5.4).
pub async fn notify_changed(st: &AppState, user_id: Uuid) {
    if let Ok(j) = to_json(st, user_id).await {
        st.bus.publish(BusEvent::User { user_id, event: UserEvent::Entitlements { json: j.to_string() } }).await;
    }
}

async fn get_entitlements(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    Ok(Json(to_json(&st, user.user_id).await?))
}

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new().route("/v1/me/entitlements", get(get_entitlements))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monthly_window() {
        // 2026-11-13T12:00Z
        let now = days_from_civil(2026, 11, 13) * 86_400_000 + 43_200_000;
        let (s, r) = window_bounds("monthly", now);
        assert_eq!(s, days_from_civil(2026, 11, 1) * 86_400_000);
        assert_eq!(r, Some(days_from_civil(2026, 12, 1) * 86_400_000));
        let dec = days_from_civil(2026, 12, 31) * 86_400_000;
        assert_eq!(window_bounds("monthly", dec).1, Some(days_from_civil(2027, 1, 1) * 86_400_000));
        assert_eq!(civil_from_days(days_from_civil(2024, 2, 29)), (2024, 2, 29));
        assert_eq!(window_bounds("lifetime", now), (0, None));
    }
}
