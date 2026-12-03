//! Service unique de droits (phase 6).
//!
//! Toutes les sources écrivent des **octrois** (`entitlement_grants`) : Stripe (web et desktop),
//! App Store (StoreKit 2), Google Play, essais, codes, parrainage, licences en volume, opérateur.
//! Un octroi appartient à un utilisateur **ou** à une organisation et porte un plan, un état et
//! des échéances. Après chaque changement, les droits effectifs sont recalculés :
//!
//! * utilisateur → ligne `subscriptions` (relue par [`crate::entitlements::load`]) : le meilleur
//!   plan parmi ses octrois vivants ;
//! * organisation → `orgs.plan`, `orgs.seats_max` (somme des sièges des octrois vivants),
//!   `orgs.billing_state` ; le plan de l'organisation s'applique aux membres **qui occupent un
//!   siège**.
//!
//! Un achat fait sur une plateforme débloque donc toutes les autres (les droits sont ceux du
//! compte). Les quotas existants (`entitlements::consume`, limite de notes, IA…) lisent le plan
//! effectif sans changement.
//!
//! États d'un octroi et accès :
//!
//! | État | Accès | Exemple |
//! |---|---|---|
//! | `active` | jusqu'à `expires_at` (+ 24 h de marge si renouvellement automatique) | abonnement payé, achat unique (sans échéance) |
//! | `trialing` | jusqu'à la fin d'essai | essai, offre d'essai d'un magasin |
//! | `grace`, `past_due` | jusqu'à `grace_until` | paiement en échec, nouvel essai du prestataire |
//! | `cancelled` | jusqu'à `expires_at` | résiliation à l'échéance |
//! | `on_hold`, `paused`, `pending` | non | suspension Google, achat en attente |
//! | `expired`, `refunded`, `revoked`, `replaced` | non | fin, remboursement, révocation, changement d'offre Google |

pub mod apple;
pub mod google;
pub mod orgadmin;
pub mod policies;
pub mod stripe;
pub mod x509;

use std::collections::BTreeMap;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::{new_id, JsonBody};
use crate::AppState;

/// Marge après l'échéance d'un abonnement à renouvellement automatique (webhook en retard).
pub const RENEWAL_LEEWAY_MS: i64 = 86_400_000;

/// Titulaire d'un octroi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// Utilisateur.
    User(Uuid),
    /// Organisation.
    Org(Uuid),
}

impl Subject {
    fn kind(self) -> &'static str {
        match self {
            Subject::User(_) => "user",
            Subject::Org(_) => "org",
        }
    }
    fn id(self) -> Uuid {
        match self {
            Subject::User(u) | Subject::Org(u) => u,
        }
    }
}

/// Octroi à écrire.
#[derive(Clone, Debug)]
pub struct GrantInput {
    /// Titulaire.
    pub subject: Subject,
    /// Plan (doit exister dans `plans`).
    pub plan: String,
    /// Source.
    pub source: String,
    /// Identifiant chez la source.
    pub external_id: String,
    /// État.
    pub state: String,
    /// Période.
    pub period: Option<String>,
    /// Produit du magasin.
    pub product_id: Option<String>,
    /// Sièges (organisations).
    pub seats: Option<i32>,
    /// Renouvellement automatique.
    pub auto_renew: bool,
    /// Début.
    pub starts_at_ms: Option<i64>,
    /// Prochain renouvellement.
    pub renews_at_ms: Option<i64>,
    /// Échéance.
    pub expires_at_ms: Option<i64>,
    /// Fin du délai de grâce.
    pub grace_until_ms: Option<i64>,
    /// Résiliation programmée.
    pub cancel_at_ms: Option<i64>,
    /// Fin d'essai.
    pub trial_ends_at_ms: Option<i64>,
    /// Environnement du magasin (`Production`, `Sandbox`…).
    pub environment: Option<String>,
    /// Horodatage de l'événement source (0 : inconnu, toujours appliqué).
    pub event_at_ms: i64,
    /// Motif (historique).
    pub reason: String,
}

impl GrantInput {
    /// Octroi minimal.
    pub fn new(subject: Subject, plan: &str, source: &str, external_id: &str, state: &str, reason: &str) -> Self {
        GrantInput {
            subject,
            plan: plan.into(),
            source: source.into(),
            external_id: external_id.into(),
            state: state.into(),
            period: None,
            product_id: None,
            seats: None,
            auto_renew: true,
            starts_at_ms: None,
            renews_at_ms: None,
            expires_at_ms: None,
            grace_until_ms: None,
            cancel_at_ms: None,
            trial_ends_at_ms: None,
            environment: None,
            event_at_ms: 0,
            reason: reason.into(),
        }
    }
}

/// Octroi stocké.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Grant {
    /// Identifiant.
    pub grant_id: Uuid,
    /// `user` ou `org`.
    pub subject_kind: String,
    /// Titulaire.
    pub subject_id: Uuid,
    /// Plan.
    pub plan: String,
    /// Source.
    pub source: String,
    /// Identifiant externe.
    pub external_id: String,
    /// État.
    pub state: String,
    /// Période.
    pub period: Option<String>,
    /// Produit.
    pub product_id: Option<String>,
    /// Sièges.
    pub seats: Option<i32>,
    /// Renouvellement automatique.
    pub auto_renew: bool,
    /// Début.
    pub starts_at_ms: i64,
    /// Renouvellement.
    pub renews_at_ms: Option<i64>,
    /// Échéance.
    pub expires_at_ms: Option<i64>,
    /// Grâce.
    pub grace_until_ms: Option<i64>,
    /// Résiliation.
    pub cancel_at_ms: Option<i64>,
    /// Fin d'essai.
    pub trial_ends_at_ms: Option<i64>,
    /// Environnement.
    pub environment: Option<String>,
    /// Dernier événement.
    pub last_event_at_ms: i64,
    /// Mise à jour.
    pub updated_at_ms: i64,
}

const GRANT_COLS: &str = "grant_id, subject_kind, subject_id, plan, source, external_id, state, period, product_id, seats, auto_renew, starts_at_ms, renews_at_ms, \
    expires_at_ms, grace_until_ms, cancel_at_ms, trial_ends_at_ms, environment, last_event_at_ms, updated_at_ms";

/// États connus.
pub const STATES: &[&str] = &["active", "trialing", "grace", "past_due", "on_hold", "paused", "pending", "cancelled", "expired", "refunded", "revoked", "replaced"];

impl Grant {
    /// Fin effective de l'accès (`None` : sans échéance) ; `Some(0)` : aucun accès.
    pub fn access_until(&self) -> Option<i64> {
        match self.state.as_str() {
            "active" => self.expires_at_ms.map(|e| if self.auto_renew { e + RENEWAL_LEEWAY_MS } else { e }),
            "trialing" => self.trial_ends_at_ms.or(self.expires_at_ms),
            "grace" | "past_due" => Some(self.grace_until_ms.or(self.expires_at_ms).unwrap_or(0)),
            "cancelled" => Some(self.expires_at_ms.unwrap_or(0)),
            _ => Some(0),
        }
    }

    /// Accès ouvert à `now`.
    pub fn is_live(&self, now: i64) -> bool {
        self.access_until().is_none_or(|t| t > now)
    }

    /// État présenté aux clients (`active`, `trialing`, `past_due`, `cancelled`, `expired`).
    pub fn api_state(&self, now: i64) -> &'static str {
        if !self.is_live(now) {
            return "expired";
        }
        match self.state.as_str() {
            "trialing" => "trialing",
            "grace" | "past_due" => "past_due",
            "cancelled" => "cancelled",
            _ => "active",
        }
    }

    /// Où gérer l'abonnement.
    pub fn manage(&self) -> &'static str {
        match self.source.as_str() {
            "stripe" | "fake" => "portal",
            "apple" => "app_store",
            "google" => "play_store",
            "license" | "operator" => "contact_admin",
            _ => "none",
        }
    }

    /// Représentation JSON.
    pub fn to_json(&self, now: i64) -> Value {
        json!({
            "grant_id": self.grant_id, "subject": self.subject_kind, "plan": self.plan, "source": self.source, "state": self.state,
            "api_state": self.api_state(now), "live": self.is_live(now), "period": self.period, "product_id": self.product_id, "seats": self.seats,
            "auto_renew": self.auto_renew, "renews_at_ms": self.renews_at_ms, "expires_at_ms": self.expires_at_ms,
            "grace_until_ms": self.grace_until_ms, "cancel_at_ms": self.cancel_at_ms, "trial_ends_at_ms": self.trial_ends_at_ms,
            "environment": self.environment, "manage": self.manage(),
        })
    }
}

/// Octroi par source et identifiant externe.
pub async fn find(st: &AppState, source: &str, external_id: &str) -> ApiResult<Option<Grant>> {
    Ok(sqlx::query_as::<_, Grant>(&format!("select {GRANT_COLS} from entitlement_grants where source = $1 and external_id = $2")).bind(source).bind(external_id).fetch_optional(&st.db).await?)
}

/// Octrois d'un titulaire.
pub async fn grants_of(st: &AppState, s: Subject) -> ApiResult<Vec<Grant>> {
    Ok(sqlx::query_as::<_, Grant>(&format!("select {GRANT_COLS} from entitlement_grants where subject_kind = $1 and subject_id = $2 order by created_at_ms"))
        .bind(s.kind())
        .bind(s.id())
        .fetch_all(&st.db)
        .await?)
}

/// Résultat d'une écriture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Upsert {
    /// Octroi créé ou modifié.
    Applied(Uuid),
    /// Rien à changer.
    Unchanged(Uuid),
    /// Événement plus ancien que le dernier appliqué : ignoré.
    Stale(Uuid),
}

impl Upsert {
    /// Identifiant de l'octroi.
    pub fn grant_id(&self) -> Uuid {
        match self {
            Upsert::Applied(g) | Upsert::Unchanged(g) | Upsert::Stale(g) => *g,
        }
    }
}

/// Écrit un octroi (idempotent par `(source, external_id)`), journalise la transition et
/// recalcule les droits du titulaire. Un achat déjà lié à un autre titulaire est refusé
/// (`409 purchase_linked_to_other_account`).
pub async fn upsert(st: &AppState, g: GrantInput) -> ApiResult<Upsert> {
    if !STATES.contains(&g.state.as_str()) {
        return Err(ApiError::internal(format!("état d'octroi inconnu : {}", g.state)));
    }
    if st.plans.get(&g.plan).is_none() {
        return Err(ApiError::invalid(format!("plan inconnu : {}", g.plan)));
    }
    let now = st.clock.now_ms();
    let mut tx = st.db.begin().await?;
    let existing: Option<Grant> = sqlx::query_as::<_, Grant>(&format!("select {GRANT_COLS} from entitlement_grants where source = $1 and external_id = $2 for update"))
        .bind(&g.source)
        .bind(&g.external_id)
        .fetch_optional(&mut *tx)
        .await?;
    let out = match existing {
        Some(e) => {
            if e.subject_kind != g.subject.kind() || e.subject_id != g.subject.id() {
                return Err(ApiError::conflict("purchase_linked_to_other_account", "achat déjà associé à un autre compte"));
            }
            if g.event_at_ms > 0 && g.event_at_ms < e.last_event_at_ms {
                tx.rollback().await?;
                return Ok(Upsert::Stale(e.grant_id));
            }
            let same = e.plan == g.plan
                && e.state == g.state
                && e.period == g.period.clone().or(e.period.clone())
                && e.expires_at_ms == g.expires_at_ms
                && e.grace_until_ms == g.grace_until_ms
                && e.cancel_at_ms == g.cancel_at_ms
                && e.trial_ends_at_ms == g.trial_ends_at_ms
                && e.renews_at_ms == g.renews_at_ms
                && e.seats == g.seats.or(e.seats)
                && e.auto_renew == g.auto_renew;
            if same {
                sqlx::query("update entitlement_grants set last_event_at_ms = greatest(last_event_at_ms, $2) where grant_id = $1").bind(e.grant_id).bind(g.event_at_ms).execute(&mut *tx).await?;
                tx.commit().await?;
                return Ok(Upsert::Unchanged(e.grant_id));
            }
            sqlx::query(
                "update entitlement_grants set plan = $2, state = $3, period = coalesce($4, period), product_id = coalesce($5, product_id), seats = coalesce($6, seats),
                 auto_renew = $7, renews_at_ms = $8, expires_at_ms = $9, grace_until_ms = $10, cancel_at_ms = $11, trial_ends_at_ms = $12,
                 environment = coalesce($13, environment), last_event_at_ms = greatest(last_event_at_ms, $14), updated_at_ms = $15 where grant_id = $1",
            )
            .bind(e.grant_id)
            .bind(&g.plan)
            .bind(&g.state)
            .bind(&g.period)
            .bind(&g.product_id)
            .bind(g.seats)
            .bind(g.auto_renew)
            .bind(g.renews_at_ms)
            .bind(g.expires_at_ms)
            .bind(g.grace_until_ms)
            .bind(g.cancel_at_ms)
            .bind(g.trial_ends_at_ms)
            .bind(&g.environment)
            .bind(g.event_at_ms)
            .bind(now)
            .execute(&mut *tx)
            .await?;
            if e.state != g.state || e.plan != g.plan {
                sqlx::query("insert into grant_transitions (grant_id, from_state, to_state, reason, at_ms) values ($1,$2,$3,$4,$5)")
                    .bind(e.grant_id)
                    .bind(&e.state)
                    .bind(&g.state)
                    .bind(&g.reason)
                    .bind(now)
                    .execute(&mut *tx)
                    .await?;
            }
            Upsert::Applied(e.grant_id)
        }
        None => {
            let id = new_id();
            sqlx::query(
                "insert into entitlement_grants (grant_id, subject_kind, subject_id, plan, source, external_id, state, period, product_id, seats, auto_renew,
                 starts_at_ms, renews_at_ms, expires_at_ms, grace_until_ms, cancel_at_ms, trial_ends_at_ms, environment, last_event_at_ms, created_at_ms, updated_at_ms)
                 values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$20)",
            )
            .bind(id)
            .bind(g.subject.kind())
            .bind(g.subject.id())
            .bind(&g.plan)
            .bind(&g.source)
            .bind(&g.external_id)
            .bind(&g.state)
            .bind(&g.period)
            .bind(&g.product_id)
            .bind(g.seats)
            .bind(g.auto_renew)
            .bind(g.starts_at_ms.unwrap_or(now))
            .bind(g.renews_at_ms)
            .bind(g.expires_at_ms)
            .bind(g.grace_until_ms)
            .bind(g.cancel_at_ms)
            .bind(g.trial_ends_at_ms)
            .bind(&g.environment)
            .bind(g.event_at_ms)
            .bind(now)
            .execute(&mut *tx)
            .await?;
            sqlx::query("insert into grant_transitions (grant_id, from_state, to_state, reason, at_ms) values ($1,null,$2,$3,$4)").bind(id).bind(&g.state).bind(&g.reason).bind(now).execute(&mut *tx).await?;
            Upsert::Applied(id)
        }
    };
    tx.commit().await?;
    recompute(st, g.subject).await?;
    Ok(out)
}

/// Change l'état d'un octroi existant (événement sans autre information) ; `None` si inconnu.
pub async fn transition(st: &AppState, source: &str, external_id: &str, state: &str, reason: &str, event_at_ms: i64, patch: impl FnOnce(&mut GrantInput)) -> ApiResult<Option<Upsert>> {
    let Some(g) = find(st, source, external_id).await? else { return Ok(None) };
    let mut input = input_of(&g);
    input.state = state.into();
    input.reason = reason.into();
    input.event_at_ms = event_at_ms;
    patch(&mut input);
    Ok(Some(upsert(st, input).await?))
}

/// Entrée équivalente à un octroi stocké.
pub fn input_of(g: &Grant) -> GrantInput {
    GrantInput {
        subject: if g.subject_kind == "org" { Subject::Org(g.subject_id) } else { Subject::User(g.subject_id) },
        plan: g.plan.clone(),
        source: g.source.clone(),
        external_id: g.external_id.clone(),
        state: g.state.clone(),
        period: g.period.clone(),
        product_id: g.product_id.clone(),
        seats: g.seats,
        auto_renew: g.auto_renew,
        starts_at_ms: Some(g.starts_at_ms),
        renews_at_ms: g.renews_at_ms,
        expires_at_ms: g.expires_at_ms,
        grace_until_ms: g.grace_until_ms,
        cancel_at_ms: g.cancel_at_ms,
        trial_ends_at_ms: g.trial_ends_at_ms,
        environment: g.environment.clone(),
        event_at_ms: 0,
        reason: String::new(),
    }
}

/// Recalcule les droits d'un titulaire.
pub async fn recompute(st: &AppState, s: Subject) -> ApiResult<bool> {
    match s {
        Subject::User(u) => recompute_user(st, u).await,
        Subject::Org(o) => recompute_org(st, o).await,
    }
}

fn best<'a>(st: &AppState, grants: &'a [Grant], now: i64) -> Option<&'a Grant> {
    grants
        .iter()
        .filter(|g| g.is_live(now))
        .max_by_key(|g| (st.plans.get(&g.plan).map(|p| p.sort).unwrap_or(-1), g.access_until().unwrap_or(i64::MAX), g.updated_at_ms))
}

/// Droits effectifs d'un utilisateur → `subscriptions` ; vrai si la ligne a changé. Un
/// utilisateur sans aucun octroi garde sa ligne telle quelle (plan réglé à la main, tests).
pub async fn recompute_user(st: &AppState, user: Uuid) -> ApiResult<bool> {
    let now = st.clock.now_ms();
    let grants = grants_of(st, Subject::User(user)).await?;
    if grants.is_empty() {
        return Ok(false);
    }
    let before: Option<(String, String, Option<Uuid>, Option<i64>)> =
        sqlx::query_as("select plan, state, grant_id, expires_at_ms from subscriptions where user_id = $1").bind(user).fetch_optional(&st.db).await?;
    let row = match best(st, &grants, now) {
        Some(g) => {
            let state = g.api_state(now);
            (
                g.plan.clone(),
                g.source.clone(),
                state.to_string(),
                g.period.clone(),
                (g.auto_renew && matches!(state, "active" | "trialing")).then_some(g.renews_at_ms.or(g.expires_at_ms)).flatten(),
                g.cancel_at_ms.or((state == "cancelled").then_some(g.expires_at_ms).flatten()),
                g.trial_ends_at_ms,
                g.access_until(),
                g.external_id.clone(),
                Some(g.grant_id),
                g.grace_until_ms.filter(|_| state == "past_due"),
            )
        }
        None => {
            let last = grants.iter().max_by_key(|g| g.updated_at_ms).expect("au moins un octroi");
            (st.cfg.default_plan.clone(), last.source.clone(), "expired".into(), None, None, None, None, last.access_until(), last.external_id.clone(), None, None)
        }
    };
    let changed = before.as_ref().is_none_or(|b| b.0 != row.0 || b.1 != row.2 || b.2 != row.9 || b.3 != row.7);
    sqlx::query(
        "insert into subscriptions (user_id, plan, source, state, period, renews_at_ms, cancel_at_ms, trial_ends_at_ms, expires_at_ms, external_id, grant_id, grace_until_ms, updated_at_ms)
         values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)
         on conflict (user_id) do update set plan = $2, source = $3, state = $4, period = $5, renews_at_ms = $6, cancel_at_ms = $7, trial_ends_at_ms = $8,
            expires_at_ms = $9, external_id = $10, grant_id = $11, grace_until_ms = $12, updated_at_ms = $13",
    )
    .bind(user)
    .bind(&row.0)
    .bind(&row.1)
    .bind(&row.2)
    .bind(&row.3)
    .bind(row.4)
    .bind(row.5)
    .bind(row.6)
    .bind(row.7)
    .bind(&row.8)
    .bind(row.9)
    .bind(row.10)
    .bind(now)
    .execute(&st.db)
    .await?;
    if changed {
        crate::entitlements::notify_changed(st, user).await;
    }
    Ok(changed)
}

/// Droits effectifs d'une organisation → `orgs` ; prévient les membres.
pub async fn recompute_org(st: &AppState, org: Uuid) -> ApiResult<bool> {
    let now = st.clock.now_ms();
    let grants = grants_of(st, Subject::Org(org)).await?;
    if grants.is_empty() {
        return Ok(false);
    }
    let live: Vec<&Grant> = grants.iter().filter(|g| g.is_live(now)).collect();
    let seats: i64 = live.iter().map(|g| i64::from(g.seats.unwrap_or(0))).sum();
    let before: (String, String, i32) = sqlx::query_as("select plan, billing_state, seats_max from orgs where org_id = $1").bind(org).fetch_one(&st.db).await?;
    let (plan, state, expires, trial, gid) = match best(st, &grants, now) {
        Some(g) => (g.plan.clone(), g.api_state(now).to_string(), g.access_until(), g.trial_ends_at_ms, Some(g.grant_id)),
        None => (before.0.clone(), "inactive".to_string(), None, None, None),
    };
    let seats = if gid.is_some() { seats.clamp(0, i64::from(i32::MAX)) as i32 } else { before.2 };
    sqlx::query("update orgs set plan = $2, billing_state = $3, plan_expires_at_ms = $4, trial_ends_at_ms = $5, grant_id = $6, seats_max = $7 where org_id = $1")
        .bind(org)
        .bind(&plan)
        .bind(&state)
        .bind(expires)
        .bind(trial)
        .bind(gid)
        .bind(seats)
        .execute(&st.db)
        .await?;
    let changed = before.0 != plan || before.1 != state || before.2 != seats;
    if changed {
        let members: Vec<Uuid> = sqlx::query_scalar("select user_id from org_members where org_id = $1 and state = 'active' and user_id is not null").bind(org).fetch_all(&st.db).await?;
        for m in members {
            crate::entitlements::notify_changed(st, m).await;
        }
    }
    Ok(changed)
}

/// Recalcule les titulaires dont un octroi vient d'expirer (tâche de fond).
pub async fn sweep(st: &AppState) -> ApiResult<usize> {
    let now = st.clock.now_ms();
    let users: Vec<Uuid> = sqlx::query_scalar("select user_id from subscriptions where state <> 'expired' and expires_at_ms is not null and expires_at_ms <= $1 and grant_id is not null limit 500")
        .bind(now)
        .fetch_all(&st.db)
        .await?;
    let orgs: Vec<Uuid> = sqlx::query_scalar("select org_id from orgs where billing_state <> 'inactive' and plan_expires_at_ms is not null and plan_expires_at_ms <= $1 limit 500")
        .bind(now)
        .fetch_all(&st.db)
        .await?;
    let n = users.len() + orgs.len();
    for u in users {
        recompute_user(st, u).await?;
    }
    for o in orgs {
        recompute_org(st, o).await?;
    }
    Ok(n)
}

/// Boucle de fond : expiration des octrois (toutes les 5 minutes).
pub fn spawn_background(st: &AppState) {
    let st = st.clone();
    tokio::spawn(async move {
        let mut t = tokio::time::interval(std::time::Duration::from_secs(300));
        loop {
            t.tick().await;
            if st.draining.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            if let Err(e) = sweep(&st).await {
                tracing::warn!(error = ?e, "droits : passe d'expiration en échec");
            }
        }
    });
}

// ------------------------------------------------------------------------------- comptes

/// Identifiants opaques de l'utilisateur pour les magasins (créés à la demande).
pub async fn account_ids(st: &AppState, user: Uuid) -> ApiResult<(Uuid, String)> {
    if let Some(r) = sqlx::query_as::<_, (Uuid, String)>("select app_account_token, obfuscated_id from billing_accounts where user_id = $1").bind(user).fetch_optional(&st.db).await? {
        return Ok(r);
    }
    // Identifiant Google : opaque (aucune donnée personnelle), 64 caractères au plus.
    let token = Uuid::new_v4();
    let obf = hex::encode(&crate::util::hash_token(&format!("{user}:{token}"))[..16]);
    sqlx::query("insert into billing_accounts (user_id, app_account_token, obfuscated_id) values ($1,$2,$3) on conflict (user_id) do nothing").bind(user).bind(token).bind(&obf).execute(&st.db).await?;
    Ok(sqlx::query_as("select app_account_token, obfuscated_id from billing_accounts where user_id = $1").bind(user).fetch_one(&st.db).await?)
}

/// Utilisateur d'un `appAccountToken`.
pub async fn user_by_app_token(st: &AppState, token: Uuid) -> ApiResult<Option<Uuid>> {
    Ok(sqlx::query_scalar("select user_id from billing_accounts where app_account_token = $1").bind(token).fetch_optional(&st.db).await?)
}

/// Utilisateur d'un identifiant Google obscurci.
pub async fn user_by_obfuscated(st: &AppState, id: &str) -> ApiResult<Option<Uuid>> {
    Ok(sqlx::query_scalar("select user_id from billing_accounts where obfuscated_id = $1").bind(id).fetch_optional(&st.db).await?)
}

/// Enregistre un événement de prestataire (idempotence) ; faux s'il a déjà été traité.
pub async fn first_seen(st: &AppState, provider: &str, event_id: &str, payload: &Value) -> ApiResult<bool> {
    let r = sqlx::query("insert into billing_events (event_id, provider, payload, received_at_ms) values ($1,$2,$3,$4) on conflict do nothing")
        .bind(format!("{provider}:{event_id}"))
        .bind(provider)
        .bind(payload)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await?;
    Ok(r.rows_affected() > 0)
}

/// Correspondance produit → `(plan, période)` (`DOWZE_NOTE_APPLE_PRODUCTS`, `DOWZE_NOTE_GOOGLE_PRODUCTS` :
/// `produit=plan:période,…`).
pub fn product_map(raw: &str) -> BTreeMap<String, (String, String)> {
    raw.split(',')
        .filter_map(|kv| {
            let (k, v) = kv.split_once('=')?;
            let (plan, period) = v.split_once(':').unwrap_or((v, "yearly"));
            Some((k.trim().to_string(), (plan.trim().to_string(), period.trim().to_string())))
        })
        .collect()
}

// ------------------------------------------------------------------------------- état

/// État du service de droits (dans `AppInner`).
pub struct Rights {
    /// Réglages.
    pub settings: Settings,
    /// Jeton d'accès Google mis en cache `(jeton, expiration)`.
    pub(crate) google_token: parking_lot::Mutex<Option<(String, i64)>>,
    /// Clés publiques de Google (push Pub/Sub) `(clés, chargées à)`.
    pub(crate) jwks: parking_lot::Mutex<Option<(jsonwebtoken::jwk::JwkSet, i64)>>,
}

impl Rights {
    /// Nouvel état.
    pub fn new(settings: Settings) -> Self {
        Rights { settings, google_token: parking_lot::Mutex::new(None), jwks: parking_lot::Mutex::new(None) }
    }
}

/// Comparaison de jetons à temps constant.
pub(crate) fn google_token_eq(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

// ------------------------------------------------------------------------------- réglages

/// Réglages des magasins et du paiement (environnement uniquement pour les secrets).
#[derive(Clone, Default)]
pub struct Settings {
    /// Stripe (API complète : clients, portail, changements, sièges).
    pub stripe: Option<stripe::StripeSettings>,
    /// App Store.
    pub apple: Option<apple::AppleSettings>,
    /// Google Play.
    pub google: Option<google::GoogleSettings>,
    /// Délai de grâce après un paiement en échec (Stripe).
    pub grace_days: i64,
    /// Essai d'organisation à la création (jours, sièges).
    pub org_trial_days: i64,
    /// Sièges de l'essai d'organisation.
    pub org_trial_seats: i32,
    /// Jeton de l'API d'opérateur (`/v1/operator/*`) ; absent : API désactivée.
    pub operator_token: Option<String>,
}

impl Settings {
    /// Depuis l'environnement et la configuration.
    pub fn from_env(cfg: &crate::config::Config) -> Settings {
        let env = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        Settings {
            stripe: stripe::StripeSettings::from_config(cfg),
            apple: apple::AppleSettings::from_env(),
            google: google::GoogleSettings::from_env(),
            grace_days: env("DOWZE_NOTE_BILLING_GRACE_DAYS").and_then(|v| v.parse().ok()).unwrap_or(7),
            org_trial_days: env("DOWZE_NOTE_ORG_TRIAL_DAYS").and_then(|v| v.parse().ok()).unwrap_or(30),
            org_trial_seats: env("DOWZE_NOTE_ORG_TRIAL_SEATS").and_then(|v| v.parse().ok()).unwrap_or(50),
            operator_token: env("DOWZE_NOTE_OPERATOR_TOKEN"),
        }
    }
}

// ------------------------------------------------------------------------------- routes

/// Routeur (s'ajoute à `billing.rs`).
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/billing/grants", get(list_grants))
        .route("/v1/billing/account-token", get(account_token))
        .route("/v1/billing/restore", post(restore))
        .route("/v1/billing/change", post(stripe::change_plan))
        .route("/v1/billing/cancel", post(stripe::cancel))
        .route("/v1/billing/resume", post(stripe::resume))
        .route("/v1/billing/apple/transactions", post(apple::submit))
        .route("/v1/billing/webhooks/apple", post(apple::notification))
        .route("/v1/billing/google/purchases", post(google::submit))
        .route("/v1/billing/webhooks/google", post(google::rtdn))
        .merge(orgadmin::router())
}

async fn list_grants(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let now = st.clock.now_ms();
    let mut items: Vec<Value> = grants_of(&st, Subject::User(user.user_id)).await?.iter().map(|g| g.to_json(now)).collect();
    let org: Option<(Uuid, String)> = sqlx::query_as("select org_id, role from org_members where user_id = $1 and state = 'active' limit 1").bind(user.user_id).fetch_optional(&st.db).await?;
    if let Some((org, role)) = org.filter(|(_, r)| r != "member") {
        let _ = role;
        items.extend(grants_of(&st, Subject::Org(org)).await?.iter().map(|g| g.to_json(now)));
    }
    Ok(Json(json!({ "items": items })))
}

async fn account_token(State(st): State<AppState>, user: AuthUser) -> ApiResult<Json<Value>> {
    let (token, obf) = account_ids(&st, user.user_id).await?;
    Ok(Json(json!({ "app_account_token": token, "obfuscated_account_id": obf })))
}

/// Corps de `POST /v1/billing/restore`.
#[derive(Deserialize)]
pub struct RestoreBody {
    /// Transactions StoreKit 2 (`jwsRepresentation`).
    #[serde(default)]
    pub apple: Vec<String>,
    /// Identifiants de transaction Apple (StoreKit 1), résolus côté serveur.
    #[serde(default)]
    pub apple_transaction_ids: Vec<String>,
    /// Achats Google Play `{product_id, purchase_token}`.
    #[serde(default)]
    pub google: Vec<google::PurchaseRef>,
}

/// « Restaurer les achats » : chaque achat est revérifié et rattaché au compte (s'il n'est pas
/// déjà lié à un autre). Les octrois Stripe, codes et licences sont déjà côté serveur.
async fn restore(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<RestoreBody>) -> ApiResult<Json<Value>> {
    let mut results = Vec::new();
    for jws in &b.apple {
        let r = apple::process_client_transaction(&st, user.user_id, Some(jws), None).await;
        results.push(json!({ "store": "apple", "ok": r.is_ok(), "error": r.err().map(|e| e.code) }));
    }
    if !b.apple_transaction_ids.is_empty() {
        results.extend(apple::restore_transaction_ids(&st, user.user_id, &b.apple_transaction_ids).await?);
    }
    for p in &b.google {
        let r = google::process_purchase(&st, Some(user.user_id), &p.purchase_token, p.product_id.as_deref(), "restore").await;
        results.push(json!({ "store": "google", "ok": r.is_ok(), "error": r.err().map(|e| e.code) }));
    }
    recompute_user(&st, user.user_id).await?;
    Ok(Json(json!({ "results": results, "entitlements": crate::entitlements::to_json(&st, user.user_id).await? })))
}
