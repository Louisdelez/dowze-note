//! Droits reçus du serveur (`GET /v1/me/entitlements`, `entitlements.changed`), modèle de vue
//! de l'offre (Réglages → Abonnement, écran 43 §4.4) et décisions d'accès aux fonctions avec
//! incitations (paywalls, écran 43 §4.5). Le serveur reste l'autorité : ces décisions servent à
//! masquer, griser ou proposer une montée en gamme avant l'appel, et
//! [`paywall_from_error`] traduit les refus du serveur.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::managed::{Feature, Policies};

/// Compteur d'usage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Counter {
    pub key: String,
    #[serde(default)]
    pub used: i64,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub window: String,
    #[serde(default)]
    pub resets_at_ms: Option<i64>,
}

impl Counter {
    /// Pourcentage utilisé (0–100), `None` si illimité.
    pub fn percent(&self) -> Option<u32> {
        self.limit.map(|l| if l <= 0 { 100 } else { ((self.used.max(0) * 100) / l).min(100) as u32 })
    }
    /// Épuisé.
    pub fn exceeded(&self) -> bool {
        self.limit.is_some_and(|l| self.used >= l)
    }
    /// Unités restantes (`None` : illimité).
    pub fn remaining(&self) -> Option<i64> {
        self.limit.map(|l| (l - self.used).max(0))
    }
}

/// Organisation de l'utilisateur.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OrgInfo {
    pub org_id: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub seat: bool,
    #[serde(default)]
    pub billing_state: Option<String>,
    #[serde(default)]
    pub plan_applies: bool,
}

/// Droits (réponse de `GET /v1/me/entitlements`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entitlements {
    pub plan: String,
    #[serde(default)]
    pub plan_name: Option<String>,
    #[serde(default)]
    pub paid: bool,
    #[serde(default)]
    pub plan_source: String,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub renews_at_ms: Option<i64>,
    #[serde(default)]
    pub expires_at_ms: Option<i64>,
    #[serde(default)]
    pub cancel_at_ms: Option<i64>,
    #[serde(default)]
    pub grace_until_ms: Option<i64>,
    #[serde(default)]
    pub trial: Option<Value>,
    #[serde(default)]
    pub capabilities: BTreeMap<String, bool>,
    #[serde(default)]
    pub limits: BTreeMap<String, Value>,
    #[serde(default)]
    pub counters: Vec<Counter>,
    #[serde(default)]
    pub ai_disabled_by_org: bool,
    #[serde(default)]
    pub org: Option<OrgInfo>,
    #[serde(default)]
    pub policies: Option<Value>,
}

impl Default for Entitlements {
    /// Droits inconnus (premier lancement hors ligne) : offre gratuite par défaut.
    fn default() -> Self {
        let mut limits = BTreeMap::new();
        limits.insert("max_notes".into(), Value::from(5));
        limits.insert("history_days".into(), Value::from(7));
        Entitlements {
            plan: "free".into(),
            plan_name: None,
            paid: false,
            plan_source: "none".into(),
            state: None,
            renews_at_ms: None,
            expires_at_ms: None,
            cancel_at_ms: None,
            grace_until_ms: None,
            trial: None,
            capabilities: BTreeMap::new(),
            limits,
            counters: Vec::new(),
            ai_disabled_by_org: false,
            org: None,
            policies: None,
        }
    }
}

impl Entitlements {
    /// Lit la réponse JSON.
    pub fn from_json(v: &[u8]) -> Option<Entitlements> {
        serde_json::from_slice(v).ok()
    }
    /// Capacité.
    pub fn has(&self, cap: &str) -> bool {
        self.capabilities.get(cap).copied().unwrap_or(false)
    }
    /// Limite numérique (`None` : illimitée).
    pub fn limit(&self, key: &str) -> Option<i64> {
        self.limits.get(key).and_then(Value::as_i64)
    }
    /// Compteur.
    pub fn counter(&self, key: &str) -> Option<&Counter> {
        self.counters.iter().filter(|c| c.key == key).max_by_key(|c| c.percent().unwrap_or(0))
    }
    /// Membre d'une organisation (incitations remplacées par « contactez votre administrateur »).
    pub fn in_org(&self) -> bool {
        self.org.as_ref().is_some_and(|o| o.plan_applies)
    }
    /// Fin d'essai.
    pub fn trial_ends_at_ms(&self) -> Option<i64> {
        self.trial.as_ref().and_then(|t| t["ends_at_ms"].as_i64())
    }
}

// ------------------------------------------------------------------------------- modèle de vue

/// Où gérer l'abonnement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Manage {
    /// Portail Stripe (lien demandé au serveur).
    Portal,
    /// « Géré par Apple » : réglages d'abonnement de l'App Store (`appleSubscriptionExplainer`).
    AppStore,
    /// Abonnements Google Play.
    PlayStore,
    /// Organisation : « contactez votre administrateur ».
    ContactAdmin,
    None,
}

/// Ligne d'échéance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RenewalLine {
    /// « Renouvellement automatique le {{date}} ».
    Renews { at_ms: i64 },
    /// « Expire le {{date}} ».
    Expires { at_ms: i64 },
    /// Résilié : « se termine le {{date}} » (+ Se réabonner).
    Ends { at_ms: i64 },
    /// Essai : « se termine le {{date}} », jours restants.
    TrialEnds { at_ms: i64, days_left: i64 },
    /// Paiement en échec : « mettez à jour le moyen de paiement avant le {{date}} ».
    PaymentIssue { grace_until_ms: i64 },
    None,
}

/// Jauge de limite de notes (« Limite de notes · 3/5 notes »).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteLimitView {
    pub used: i64,
    pub limit: i64,
    pub percent: u32,
    pub reached: bool,
}

/// Jauge d'usage de l'IA (« Utilisation de l'IA · 42 % »).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiUsageView {
    pub percent: u32,
    /// `monthly` (« se réinitialise le {{date}} ») ou `lifetime` (« ne se réinitialise jamais »).
    pub window: String,
    pub resets_at_ms: Option<i64>,
}

// ------------------------------------------------------------------------------- noms d'offres

/// Clé du catalogue du nom d'une offre (identifiant du serveur) ; `None` pour une offre inconnue.
pub fn plan_name_key(plan: &str) -> Option<&'static str> {
    Some(match plan {
        "free" => "plan-name-free",
        "notes" => "plan-name-notes",
        "study" => "plan-name-study",
        "study_max" => "plan-name-study-max",
        "team" => "plan-name-team",
        "team_max" => "plan-name-team-max",
        "school" => "plan-name-school",
        "perpetual" => "plan-name-perpetual",
        "unlimited" => "plan-name-unlimited",
        _ => return None,
    })
}

/// Nom localisé d'une offre : catalogue d'après l'identifiant ; pour une offre inconnue, nom
/// affiché par le serveur (français), sinon l'identifiant.
pub fn plan_name(plan: &str, server_name: Option<&str>) -> String {
    match plan_name_key(plan) {
        Some(k) => crate::i18n::t(k),
        None => server_name.filter(|n| !n.is_empty()).unwrap_or(plan).to_string(),
    }
}

/// Offre proposée par une incitation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanName {
    /// Identifiant (`notes`, `study`, `study_max`…).
    pub plan: String,
    /// Nom localisé.
    pub name: String,
}

/// Offres individuelles, de la moins à la plus complète.
const LADDER: &[&str] = &["free", "notes", "study", "study_max"];

/// Offre au-dessus de `current`, au moins `at_least`.
fn above(current: &str, at_least: &str) -> Option<&'static str> {
    let cur = LADDER.iter().position(|p| *p == current).unwrap_or(0);
    let min = LADDER.iter().position(|p| *p == at_least).unwrap_or(0);
    LADDER.get((cur + 1).max(min)).copied()
}

/// Offre individuelle à proposer pour lever une incitation, depuis l'offre `current` (la plus
/// petite qui suffit, d'après les capacités et limites des offres du serveur). `None` : déjà au
/// sommet, ou incitation d'organisation.
pub fn suggested_plan(paywall: &Paywall, current: &str) -> Option<&'static str> {
    match paywall {
        Paywall::NoteLimit { .. } | Paywall::RecoverBlocked { .. } => above(current, "notes"),
        Paywall::FlashcardLimit { .. } => above(current, "study"),
        Paywall::HistoryLocked { .. } => above(current, "study"),
        Paywall::Quota { .. } => above(current, "notes"),
        Paywall::Capability { capability } => match capability.as_str() {
            "ai_chat" | "ai_realtime_notes" => above(current, "study_max"),
            "unlimited_notes" | "third_party_backup" => above(current, "notes"),
            _ => above(current, "study"),
        },
    }
}

impl Decision {
    /// Offre à proposer (identifiant et nom localisé) pour une incitation avec achat possible,
    /// depuis l'offre `current` (`Entitlements::plan`).
    pub fn upgrade_plan(&self, current: &str) -> Option<PlanName> {
        match self {
            Decision::Paywall { paywall, upgrade: true, .. } => suggested_plan(paywall, current).map(|p| PlanName { plan: p.into(), name: plan_name(p, None) }),
            _ => None,
        }
    }
}

/// Modèle de vue de l'offre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanView {
    pub plan: String,
    /// Nom localisé d'après l'identifiant (repli : nom du serveur).
    pub plan_name: String,
    pub paid: bool,
    pub source: String,
    pub renewal: RenewalLine,
    pub manage: Manage,
    pub note_limit: Option<NoteLimitView>,
    pub ai_usage: Option<AiUsageView>,
    /// Carte « Passer à l'offre supérieure » (montée possible et achats autorisés).
    pub show_upgrade: bool,
    /// Modale `inactiveBusinessSubscription` : abonnement d'organisation inactif.
    pub org_inactive: bool,
    /// Rôle dans l'organisation (propriétaire : « Ouvrir la facturation »).
    pub org_role: Option<String>,
    /// Learn et Chat visibles (IA autorisée).
    pub learn_visible: bool,
    pub chat_visible: bool,
}

const AI_COUNTERS: &[&str] = &["ai_actions", "ai_summaries", "ai_question_uploads", "live_transcription_seconds"];

/// Modèle de vue. `owned_notes` : notes possédées (bibliothèque locale), `now` : ms.
pub fn plan_view(e: &Entitlements, p: &Policies, owned_notes: i64, now: i64) -> PlanView {
    let renewal = if let Some(g) = e.grace_until_ms.filter(|g| *g > now) {
        RenewalLine::PaymentIssue { grace_until_ms: g }
    } else if let Some(t) = e.trial_ends_at_ms().filter(|t| *t > now) {
        RenewalLine::TrialEnds { at_ms: t, days_left: (t - now + 86_399_999) / 86_400_000 }
    } else if let Some(c) = e.cancel_at_ms.filter(|c| *c > now) {
        RenewalLine::Ends { at_ms: c }
    } else if let Some(r) = e.renews_at_ms {
        RenewalLine::Renews { at_ms: r }
    } else if let Some(x) = e.expires_at_ms {
        RenewalLine::Expires { at_ms: x }
    } else {
        RenewalLine::None
    };
    let manage = match e.plan_source.as_str() {
        "org" => Manage::ContactAdmin,
        _ if e.in_org() => Manage::ContactAdmin,
        "stripe" => Manage::Portal,
        "apple" => Manage::AppStore,
        "google" => Manage::PlayStore,
        "license" | "operator" => Manage::ContactAdmin,
        _ => Manage::None,
    };
    let note_limit = e.limit("max_notes").map(|l| NoteLimitView {
        used: owned_notes,
        limit: l,
        percent: if l <= 0 { 100 } else { ((owned_notes.max(0) * 100) / l).min(100) as u32 },
        reached: owned_notes >= l,
    });
    let ai = AI_COUNTERS.iter().filter_map(|k| e.counter(k)).filter(|c| c.limit.is_some()).max_by_key(|c| c.percent().unwrap_or(0));
    let ai_usage = ai.map(|c| AiUsageView { percent: c.percent().unwrap_or(0), window: c.window.clone(), resets_at_ms: c.resets_at_ms });
    let ai_on = p.allows(Feature::Ai) && !e.ai_disabled_by_org;
    PlanView {
        plan: e.plan.clone(),
        plan_name: plan_name(&e.plan, e.plan_name.as_deref()),
        paid: e.paid,
        source: e.plan_source.clone(),
        renewal,
        manage,
        note_limit,
        ai_usage,
        show_upgrade: !e.has("ai_chat") && !e.in_org() && p.allows(Feature::Purchases),
        org_inactive: e.org.as_ref().is_some_and(|o| o.billing_state.as_deref() == Some("inactive")),
        org_role: e.org.as_ref().map(|o| o.role.clone()),
        learn_visible: ai_on,
        // Chat masqué dans une organisation sans la capacité (Business : `none`), sinon
        // paywall à l'envoi pour les offres individuelles.
        chat_visible: ai_on && (e.has("ai_chat") || !e.in_org()),
    }
}

// ------------------------------------------------------------------------------- portes

/// Action à autoriser.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Gate {
    /// Création, import, duplication de `count` notes (`owned` : notes possédées).
    CreateNotes { count: i64, owned: i64 },
    /// Restauration depuis la corbeille.
    RestoreNotes { count: i64, owned: i64 },
    /// Envoi d'un message de chat.
    Chat,
    /// Action Learn (résumé, quiz, cartes, Finish my notes…) qui consomme `counter`.
    Learn { capability: String, counter: String },
    /// Transcription en direct.
    LiveTranscription,
    /// Import YouTube.
    YouTubeImport,
    /// Version de l'historique vieille de `age_days` jours.
    VersionHistory { age_days: i64 },
    /// Import de `cards` cartes.
    FlashcardImport { cards: i64 },
    /// Fonction soumise à une politique (partage par lien, galerie…).
    Feature { feature: Feature },
    /// Export vers une destination.
    Export { destination: String },
}

/// Incitation à afficher.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Paywall {
    /// `noteLimitReachedModal` : seules `allowed` notes peuvent encore être créées.
    NoteLimit { limit: i64, allowed: i64 },
    /// `noteLimitReachedRecover*`.
    RecoverBlocked { limit: i64 },
    /// Fonction absente de l'offre (`userNotSubscribedError`, Learn Plus → Pro…).
    Capability { capability: String },
    /// Quota épuisé (`aiUsageLimitMonthly` / `…Lifetime`).
    Quota { counter: String, window: String, resets_at_ms: Option<i64> },
    /// Ligne d'historique verrouillée (`versionHistoryUpsell*`).
    HistoryLocked { unlocked_days: i64 },
    /// Import de cartes au-delà du quota (`flashcardImportErrorQuotaExceeded`).
    FlashcardLimit { remaining: i64 },
}

/// Décision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum Decision {
    Allowed,
    /// Entrée masquée (politique d'organisation ou MDM, ou fonction absente en organisation).
    Hidden,
    /// Incitation : `contact_admin` remplace l'achat en organisation ou si les achats sont
    /// interdits ; `upgrade` : l'achat est possible.
    Paywall { paywall: Paywall, contact_admin: bool, upgrade: bool },
}

/// Fenêtre de conservation maximale de l'historique.
pub const HISTORY_MAX_DAYS: i64 = 90;

fn pay(e: &Entitlements, p: &Policies, paywall: Paywall) -> Decision {
    let admin = e.in_org();
    Decision::Paywall { paywall, contact_admin: admin, upgrade: !admin && p.allows(Feature::Purchases) }
}

/// Décide de l'accès à une action.
pub fn check(e: &Entitlements, p: &Policies, gate: &Gate) -> Decision {
    let ai_on = p.allows(Feature::Ai) && !e.ai_disabled_by_org;
    match gate {
        Gate::CreateNotes { count, owned } => match e.limit("max_notes") {
            Some(l) if owned + count > l => pay(e, p, Paywall::NoteLimit { limit: l, allowed: (l - owned).max(0) }),
            _ => Decision::Allowed,
        },
        Gate::RestoreNotes { count, owned } => match e.limit("max_notes") {
            Some(l) if owned + count > l => pay(e, p, Paywall::RecoverBlocked { limit: l }),
            _ => Decision::Allowed,
        },
        Gate::Chat => {
            if !ai_on {
                Decision::Hidden
            } else if e.has("ai_chat") {
                quota(e, p, "ai_actions")
            } else if e.in_org() {
                Decision::Hidden
            } else {
                pay(e, p, Paywall::Capability { capability: "ai_chat".into() })
            }
        }
        Gate::Learn { capability, counter } => {
            if !ai_on {
                Decision::Hidden
            } else if !e.has(capability) {
                pay(e, p, Paywall::Capability { capability: capability.clone() })
            } else {
                quota(e, p, counter)
            }
        }
        Gate::LiveTranscription => {
            if !ai_on {
                Decision::Hidden
            } else if !e.has("live_transcription") {
                pay(e, p, Paywall::Capability { capability: "live_transcription".into() })
            } else {
                quota(e, p, "live_transcription_seconds")
            }
        }
        Gate::YouTubeImport => {
            if !p.allows(Feature::WebClip) {
                Decision::Hidden
            } else if !e.has("youtube_import") {
                pay(e, p, Paywall::Capability { capability: "youtube_import".into() })
            } else {
                quota(e, p, "youtube_imports")
            }
        }
        Gate::VersionHistory { age_days } => {
            let unlocked = e.limit("history_days").unwrap_or(7);
            if *age_days < unlocked {
                Decision::Allowed
            } else if *age_days < HISTORY_MAX_DAYS {
                pay(e, p, Paywall::HistoryLocked { unlocked_days: unlocked })
            } else {
                Decision::Hidden
            }
        }
        Gate::FlashcardImport { cards } => match e.counter("flashcard_imports").and_then(Counter::remaining) {
            Some(r) if *cards > r => pay(e, p, Paywall::FlashcardLimit { remaining: r }),
            _ => Decision::Allowed,
        },
        Gate::Feature { feature } => {
            if !p.allows(*feature) {
                return Decision::Hidden;
            }
            let cap = match feature {
                Feature::LinkSharing => Some("link_sharing"),
                Feature::LiveCollaboration => Some("live_collaboration"),
                Feature::ThirdPartyBackup => Some("third_party_backup"),
                _ => None,
            };
            match cap {
                Some(c) if !e.capabilities.is_empty() && !e.has(c) => pay(e, p, Paywall::Capability { capability: c.into() }),
                _ => Decision::Allowed,
            }
        }
        Gate::Export { destination } => {
            if p.allows_export(destination) {
                Decision::Allowed
            } else {
                Decision::Hidden
            }
        }
    }
}

fn quota(e: &Entitlements, p: &Policies, counter: &str) -> Decision {
    match e.counter(counter) {
        Some(c) if c.exceeded() => pay(e, p, Paywall::Quota { counter: c.key.clone(), window: c.window.clone(), resets_at_ms: c.resets_at_ms }),
        _ => Decision::Allowed,
    }
}

/// Traduit un refus du serveur (`403 capability_required`, `quota_exceeded`,
/// `note_limit_reached`, `ai_disabled`, `blocked_by_org`) en décision.
pub fn paywall_from_error(e: &Entitlements, p: &Policies, status: u16, body: &[u8]) -> Option<Decision> {
    if status != 403 {
        return None;
    }
    let v: Value = serde_json::from_slice(body).ok()?;
    let err = &v["error"];
    let d = &err["details"];
    Some(match err["code"].as_str()? {
        "capability_required" => pay(e, p, Paywall::Capability { capability: d["capability"].as_str().unwrap_or("").into() }),
        "quota_exceeded" => {
            let counter = d["counter"].as_str().unwrap_or("").to_string();
            let window = e.counter(&counter).map(|c| c.window.clone()).unwrap_or_else(|| "monthly".into());
            pay(e, p, Paywall::Quota { counter, window, resets_at_ms: d["resets_at_ms"].as_i64() })
        }
        "note_limit_reached" => pay(e, p, Paywall::NoteLimit { limit: d["max_notes"].as_i64().or(e.limit("max_notes")).unwrap_or(0), allowed: 0 }),
        "ai_disabled" | "blocked_by_org" => Decision::Hidden,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {

    #[test]
    fn plan_names_come_from_the_catalogue_and_upgrades_are_minimal() {
        assert_eq!(super::plan_name("study_max", Some("Étude Max")), crate::i18n::t("plan-name-study-max"));
        assert_eq!(super::plan_name("study", Some("Study")), "Étude", "langue par défaut : français, nom du catalogue");
        assert_eq!(super::plan_name("edu_2027", Some("Établissement")), "Établissement", "offre inconnue : nom du serveur");
        assert_eq!(super::plan_name("edu_2027", None), "edu_2027");
        let cap = |c: &str| Paywall::Capability { capability: c.into() };
        assert_eq!(super::suggested_plan(&Paywall::NoteLimit { limit: 5, allowed: 0 }, "free"), Some("notes"));
        assert_eq!(super::suggested_plan(&cap("ai_chat"), "notes"), Some("study_max"));
        assert_eq!(super::suggested_plan(&cap("youtube_import"), "free"), Some("study"));
        assert_eq!(super::suggested_plan(&Paywall::Quota { counter: "ai_actions".into(), window: "monthly".into(), resets_at_ms: None }, "study"), Some("study_max"));
        assert_eq!(super::suggested_plan(&Paywall::Quota { counter: "ai_actions".into(), window: "monthly".into(), resets_at_ms: None }, "study_max"), None);
        let d = Decision::Paywall { paywall: cap("live_transcription"), contact_admin: false, upgrade: true };
        assert_eq!(d.upgrade_plan("free"), Some(super::PlanName { plan: "study".into(), name: crate::i18n::t("plan-name-study") }));
        let admin = Decision::Paywall { paywall: cap("ai_chat"), contact_admin: true, upgrade: false };
        assert_eq!(admin.upgrade_plan("free"), None);
    }

    use super::*;
    use crate::billing::managed::{JsonSource, ManagedConfig};
    use serde_json::json;

    fn ent(v: Value) -> Entitlements {
        serde_json::from_value(v).unwrap()
    }

    fn free() -> Entitlements {
        ent(json!({
            "plan": "free", "plan_name": "Gratuit", "paid": false, "plan_source": "none",
            "capabilities": { "ai_summaries": true, "ai_study": true, "ai_chat": false, "live_transcription": true, "link_sharing": true, "youtube_import": false },
            "limits": { "max_notes": 5, "history_days": 7 },
            "counters": [{ "key": "ai_actions", "used": 20, "limit": 20, "window": "lifetime", "resets_at_ms": null },
                         { "key": "ai_summaries", "used": 1, "limit": 3, "window": "lifetime" },
                         { "key": "flashcard_imports", "used": 2990, "limit": 3000, "window": "lifetime" }]
        }))
    }

    #[test]
    fn gates_for_free_plan() {
        let e = free();
        let p = Policies::default();
        assert_eq!(check(&e, &p, &Gate::CreateNotes { count: 3, owned: 4 }), Decision::Paywall { paywall: Paywall::NoteLimit { limit: 5, allowed: 1 }, contact_admin: false, upgrade: true });
        assert_eq!(check(&e, &p, &Gate::CreateNotes { count: 1, owned: 4 }), Decision::Allowed);
        assert!(matches!(check(&e, &p, &Gate::Chat), Decision::Paywall { paywall: Paywall::Capability { .. }, .. }));
        assert_eq!(check(&e, &p, &Gate::Learn { capability: "ai_summaries".into(), counter: "ai_summaries".into() }), Decision::Allowed);
        assert!(matches!(check(&e, &p, &Gate::Learn { capability: "ai_study".into(), counter: "ai_actions".into() }), Decision::Paywall { paywall: Paywall::Quota { .. }, .. }));
        assert_eq!(check(&e, &p, &Gate::VersionHistory { age_days: 3 }), Decision::Allowed);
        assert!(matches!(check(&e, &p, &Gate::VersionHistory { age_days: 20 }), Decision::Paywall { paywall: Paywall::HistoryLocked { unlocked_days: 7 }, .. }));
        assert_eq!(check(&e, &p, &Gate::VersionHistory { age_days: 120 }), Decision::Hidden);
        assert!(matches!(check(&e, &p, &Gate::FlashcardImport { cards: 20 }), Decision::Paywall { paywall: Paywall::FlashcardLimit { remaining: 10 }, .. }));
        assert!(matches!(check(&e, &p, &Gate::YouTubeImport), Decision::Paywall { .. }));
        let v = plan_view(&e, &p, 3, 0);
        assert_eq!(v.note_limit, Some(NoteLimitView { used: 3, limit: 5, percent: 60, reached: false }));
        assert_eq!(v.ai_usage.as_ref().map(|a| a.percent), Some(100));
        assert!(v.show_upgrade && v.learn_visible && v.chat_visible);
        assert_eq!(v.manage, Manage::None);
    }

    #[test]
    fn org_policies_hide_and_contact_admin() {
        let mut e = free();
        e.org = Some(OrgInfo { org_id: "o".into(), role: "member".into(), seat: true, billing_state: Some("active".into()), plan_applies: true });
        e.plan_source = "org".into();
        e.policies = Some(json!({ "ai": false, "export_targets": ["email"] }));
        let m = ManagedConfig::read(&JsonSource(json!({ "PurchasesAllowed": false })));
        let p = Policies::effective(&m, e.policies.as_ref(), true);
        assert_eq!(check(&e, &p, &Gate::Chat), Decision::Hidden, "IA coupée : Learn et Chat masqués");
        assert_eq!(check(&e, &p, &Gate::Learn { capability: "ai_summaries".into(), counter: "ai_summaries".into() }), Decision::Hidden);
        assert_eq!(check(&e, &p, &Gate::Export { destination: "dropbox".into() }), Decision::Hidden);
        assert_eq!(check(&e, &p, &Gate::Export { destination: "email".into() }), Decision::Allowed);
        assert_eq!(check(&e, &p, &Gate::CreateNotes { count: 10, owned: 0 }), Decision::Paywall { paywall: Paywall::NoteLimit { limit: 5, allowed: 5 }, contact_admin: true, upgrade: false });
        let v = plan_view(&e, &p, 0, 0);
        assert!(!v.learn_visible && !v.chat_visible && !v.show_upgrade);
        assert_eq!(v.manage, Manage::ContactAdmin);
        let d = paywall_from_error(&e, &p, 403, br#"{"error":{"code":"quota_exceeded","details":{"counter":"ai_actions","resets_at_ms":42}}}"#).unwrap();
        assert_eq!(d, Decision::Paywall { paywall: Paywall::Quota { counter: "ai_actions".into(), window: "lifetime".into(), resets_at_ms: Some(42) }, contact_admin: true, upgrade: false });
        assert_eq!(paywall_from_error(&e, &p, 404, b"{}"), None);
    }

    #[test]
    fn renewal_lines() {
        let p = Policies::default();
        let mut e = ent(json!({ "plan": "study", "paid": true, "plan_source": "apple", "renews_at_ms": 1000, "capabilities": { "ai_chat": false } }));
        assert_eq!(plan_view(&e, &p, 0, 0).renewal, RenewalLine::Renews { at_ms: 1000 });
        assert_eq!(plan_view(&e, &p, 0, 0).manage, Manage::AppStore);
        e.cancel_at_ms = Some(2000);
        assert_eq!(plan_view(&e, &p, 0, 0).renewal, RenewalLine::Ends { at_ms: 2000 });
        e.grace_until_ms = Some(5000);
        assert_eq!(plan_view(&e, &p, 0, 0).renewal, RenewalLine::PaymentIssue { grace_until_ms: 5000 });
        let t = ent(json!({ "plan": "study", "trial": { "ends_at_ms": 3 * 86_400_000 } }));
        assert_eq!(plan_view(&t, &p, 0, 0).renewal, RenewalLine::TrialEnds { at_ms: 3 * 86_400_000, days_left: 3 });
    }
}
