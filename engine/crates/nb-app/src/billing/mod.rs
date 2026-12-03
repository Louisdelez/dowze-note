//! Abonnements et droits (fonction `billing`, phase 6) : état des droits et modèle de vue de
//! l'offre, portes et incitations ([`gates`]), parcours d'achat indépendant du magasin, restauration,
//! configuration gérée et politiques ([`managed`]).
//!
//! Sans E/S, comme le calendrier : le contrôleur produit des requêtes au serveur
//! ([`BillingController::take_requests`], réponses par [`BillingCommand::HttpResponse`]) et des
//! **actions de magasin** ([`StoreAction`]) que la coquille exécute avec son magasin :
//!
//! | Coquille | Magasin | Achat | Restaurer |
//! |---|---|---|---|
//! | iPad, iPhone (StoreKit 1, objc2) | `SKPaymentQueue` (`applicationUsername` = jeton du compte) | `SKPaymentTransaction.transactionIdentifier` → `StoreResult::AppStoreTransaction { transaction_id }` | `restoreCompletedTransactions` → `RestoreAppleTransactions { transaction_ids }` |
//! | iPad, iPhone, Mac App Store | StoreKit 2 | `Product.purchase(options: [.appAccountToken(…)])` → `StoreResult::AppStore { signed_transaction: jwsRepresentation }` | `Transaction.currentEntitlements` → `RestoreCollected` |
//! | Android | Play Billing | `BillingFlowParams.setObfuscatedAccountId(…)` → `StoreResult::Play { product_id, purchase_token }` | `queryPurchasesAsync` → `RestoreCollected` |
//! | Ordinateur, Web | Stripe Checkout | URL demandée au serveur, ouverte dans le navigateur ; retour `dowze-note://billing/success` → `StripeReturned` | relecture des droits |
//!
//! Le serveur vérifie tout achat ; l'app n'accorde rien elle-même.

pub mod gates;
pub mod managed;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use gates::{check, paywall_from_error, plan_name, plan_name_key, plan_view, suggested_plan, Decision, Entitlements, Gate, Paywall, PlanName, PlanView};
pub use managed::{Feature, JsonSource, ManagedConfig, ManagedConfigSource, ManagedValue, Policies, Unmanaged};

use crate::store::LibraryStore;

/// Magasin de la coquille.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoreKind {
    AppStore,
    PlayStore,
    /// Paiement web (ordinateur, Web).
    Stripe,
}

/// Produit proposé par la coquille (identifiants du magasin, prix localisé par le magasin).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    /// Identifiant du magasin (vide pour Stripe : `plan:période`).
    pub product_id: String,
    pub plan: String,
    /// `monthly`, `yearly`, `once`.
    pub period: String,
    #[serde(default)]
    pub display_price: Option<String>,
}

/// Requête au serveur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BillingRequest {
    pub id: u64,
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub body: Option<Vec<u8>>,
}

/// Action à exécuter par le magasin de la coquille.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StoreAction {
    /// StoreKit 2 : acheter avec `appAccountToken`.
    AppStorePurchase { product_id: String, app_account_token: String },
    /// Play Billing : acheter avec `obfuscatedAccountId`.
    PlayPurchase { product_id: String, obfuscated_account_id: String },
    /// Rassembler les achats courants puis répondre `RestoreCollected`.
    CollectRestore,
    /// Ouvrir la gestion des abonnements du magasin (`showManageSubscriptions`, page Play).
    OpenStoreSubscriptions { product_id: Option<String> },
}

/// Résultat d'un achat dans le magasin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StoreResult {
    AppStore { signed_transaction: String },
    /// StoreKit 1 (pas de JWS) : identifiant de transaction, résolu par le serveur
    /// (App Store Server API, production puis Sandbox).
    AppStoreTransaction { transaction_id: String },
    Play { product_id: String, purchase_token: String },
    /// L'utilisateur a annulé.
    Cancelled,
    /// En attente (Demander l'autorisation d'achat, paiement différé).
    Pending,
    Failed { message: String },
}

/// Échec d'achat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum PurchaseError {
    Cancelled,
    /// Achats interdits (configuration gérée) ou organisation.
    NotAllowed,
    ProductUnavailable,
    /// Achat lié à un autre compte Dowze Note.
    LinkedToOtherAccount,
    /// Reçu refusé par le serveur (`invalidPlayStorePurchaseToken`…).
    InvalidReceipt,
    StoreUnavailable,
    Network,
    /// Session Stripe expirée (`stripeSessionExpired`).
    SessionExpired,
    Other { code: String },
}

/// État du parcours d'achat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PurchaseState {
    Idle,
    /// Attente du magasin ou de l'URL Checkout.
    Starting { plan: String, period: String },
    /// Vérification par le serveur.
    Verifying,
    /// Retour de Stripe : « Activation de l'abonnement… » jusqu'à l'arrivée des droits.
    Activating { since_ms: i64 },
    /// En attente d'autorisation (achat différé).
    Pending,
    Failed { error: PurchaseError },
    /// Confirmé : modale `subscribed` (« Bienvenue dans … »).
    Succeeded { plan: String },
}

/// Commandes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum BillingCommand {
    /// Magasin et produits de la coquille.
    SetStore { store: StoreKind, products: Vec<Product> },
    /// Configuration gérée lue par la coquille (au lancement et à chaque changement).
    SetManagedConfig { config: ManagedConfig },
    /// Compte connecté (requêtes au serveur permises).
    SetServerEnabled { enabled: bool },
    /// Relit les droits.
    Refresh,
    /// `entitlements.changed` (WebSocket), JSON des droits.
    EntitlementsPushed { json: String },
    /// « Débloquer » / « Passer à l'offre supérieure ».
    BeginPurchase { plan: String, period: String },
    /// Résultat du magasin.
    StoreResult { result: StoreResult },
    /// Retour du navigateur après Checkout (`dowze-note://billing/success` ou `…/cancel`).
    StripeReturned { url: String },
    /// « Restaurer les achats ».
    Restore,
    /// Achats rassemblés par la coquille.
    RestoreCollected { apple: Vec<String>, google: Vec<(String, String)> },
    /// StoreKit 1 : identifiants des transactions restaurées (`restoreCompletedTransactions`),
    /// vérifiés par le serveur en un seul appel (`apple_transaction_ids`).
    RestoreAppleTransactions { transaction_ids: Vec<String> },
    /// « Gérer l'abonnement ».
    Manage { action: Option<String> },
    StartTrial,
    RedeemCode { code: String },
    /// Fermeture de la modale de confirmation ou de l'échec.
    Dismiss,
    /// Réponse d'une requête (`status = 0` : réseau).
    HttpResponse { id: u64, status: u16, body: Vec<u8> },
}

/// Réponses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BillingReply {
    Ok,
    /// Ouvrir dans le navigateur (Checkout, portail).
    OpenUrl { url: String },
    Store { action: StoreAction },
    /// Organisation : « contactez votre administrateur ».
    ContactAdmin,
    Error { message: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Purpose {
    Entitlements,
    AccountToken,
    Checkout,
    Portal,
    Verify,
    Restore,
    Trial,
    Redeem,
    License,
}

/// Vue d'un produit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProductView {
    pub product: Product,
    /// Nom localisé de l'offre du produit.
    pub plan_name: String,
    /// Offre en cours.
    pub current: bool,
}

/// Vue de l'abonnement pour les coquilles.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BillingView {
    pub plan: PlanView,
    pub purchase: PurchaseState,
    pub products: Vec<ProductView>,
    pub policies: Policies,
    /// Boutons d'achat visibles.
    pub can_purchase: bool,
    /// « Restaurer les achats » (magasins natifs).
    pub can_restore: bool,
    pub store: Option<StoreKind>,
    /// Clé de licence gérée en attente d'activation.
    pub license_pending: bool,
}

/// Réglage de persistance.
pub const SETTING_KEY: &str = "billing.entitlements";

/// Contrôleur.
pub struct BillingController {
    pub entitlements: Entitlements,
    pub managed: ManagedConfig,
    store: Option<StoreKind>,
    products: Vec<Product>,
    purchase: PurchaseState,
    server_enabled: bool,
    account: Option<(String, String)>,
    license_done: bool,
    next_id: u64,
    pending: BTreeMap<u64, Purpose>,
    outbox: Vec<BillingRequest>,
    pub revision: u64,
}

fn err(m: impl Into<String>) -> BillingReply {
    BillingReply::Error { message: m.into() }
}

impl BillingController {
    /// Contrôleur avec les derniers droits connus (hors ligne).
    pub fn load(store: &dyn LibraryStore) -> Self {
        let entitlements = store.setting(SETTING_KEY).ok().flatten().and_then(|b| Entitlements::from_json(&b)).unwrap_or_default();
        BillingController {
            entitlements,
            managed: ManagedConfig::default(),
            store: None,
            products: Vec::new(),
            purchase: PurchaseState::Idle,
            server_enabled: false,
            account: None,
            license_done: false,
            next_id: 1,
            pending: BTreeMap::new(),
            outbox: Vec::new(),
            revision: 0,
        }
    }

    /// Politiques effectives.
    pub fn policies(&self) -> Policies {
        Policies::effective(&self.managed, self.entitlements.policies.as_ref(), !self.entitlements.ai_disabled_by_org)
    }

    /// Décision d'accès.
    pub fn check(&self, gate: &Gate) -> Decision {
        gates::check(&self.entitlements, &self.policies(), gate)
    }

    /// Offre à proposer pour une incitation (identifiant et nom localisé).
    pub fn upgrade_for(&self, d: &Decision) -> Option<PlanName> {
        d.upgrade_plan(&self.entitlements.plan)
    }

    /// Décision depuis un refus du serveur.
    pub fn from_error(&self, status: u16, body: &[u8]) -> Option<Decision> {
        gates::paywall_from_error(&self.entitlements, &self.policies(), status, body)
    }

    /// Requêtes à exécuter (vidées).
    pub fn take_requests(&mut self) -> Vec<BillingRequest> {
        std::mem::take(&mut self.outbox)
    }

    fn send(&mut self, method: &str, path: &str, body: Option<serde_json::Value>, purpose: Purpose) {
        let id = self.next_id;
        self.next_id += 1;
        self.pending.insert(id, purpose);
        self.outbox.push(BillingRequest { id, method: method.into(), path: path.into(), body: body.map(|b| serde_json::to_vec(&b).unwrap_or_default()) });
    }

    fn purchases_allowed(&self) -> bool {
        self.policies().allows(Feature::Purchases) && !self.entitlements.in_org()
    }

    /// Vue courante.
    pub fn view(&self, owned_notes: i64, now: i64) -> BillingView {
        let p = self.policies();
        BillingView {
            plan: plan_view(&self.entitlements, &p, owned_notes, now),
            purchase: self.purchase.clone(),
            products: self.products.iter().map(|x| ProductView { product: x.clone(), plan_name: plan_name(&x.plan, None), current: x.plan == self.entitlements.plan }).collect(),
            can_purchase: self.purchases_allowed() && self.store.is_some(),
            can_restore: matches!(self.store, Some(StoreKind::AppStore | StoreKind::PlayStore)),
            store: self.store,
            license_pending: p.license_key.is_some() && !self.license_done && self.server_enabled,
            policies: p,
        }
    }

    fn set_entitlements(&mut self, store: &dyn LibraryStore, raw: &[u8]) {
        let Some(e) = Entitlements::from_json(raw) else { return };
        let became_paid = e.paid && (e.plan != self.entitlements.plan || !self.entitlements.paid);
        if became_paid && matches!(self.purchase, PurchaseState::Verifying | PurchaseState::Activating { .. } | PurchaseState::Starting { .. }) {
            self.purchase = PurchaseState::Succeeded { plan: e.plan.clone() };
        }
        self.entitlements = e;
        let _ = store.set_setting(SETTING_KEY, raw);
    }

    fn maybe_activate_license(&mut self) {
        if let (Some(key), true, false) = (self.policies().license_key, self.server_enabled, self.license_done) {
            self.license_done = true;
            self.send("POST", "/v1/licenses/activate", Some(serde_json::json!({ "license_key": key })), Purpose::License);
        }
    }

    /// Exécute une commande.
    pub fn dispatch(&mut self, store: &dyn LibraryStore, cmd: BillingCommand, now: i64) -> BillingReply {
        self.revision += 1;
        use BillingCommand as C;
        match cmd {
            C::SetStore { store: s, products } => {
                self.store = Some(s);
                self.products = products;
                // Magasin connu après la connexion : jeton du compte pour l'achat.
                if self.server_enabled && self.account.is_none() && matches!(s, StoreKind::AppStore | StoreKind::PlayStore) && !self.pending.values().any(|p| *p == Purpose::AccountToken) {
                    self.send("GET", "/v1/billing/account-token", None, Purpose::AccountToken);
                }
                BillingReply::Ok
            }
            C::SetManagedConfig { config } => {
                self.managed = config;
                self.maybe_activate_license();
                BillingReply::Ok
            }
            C::SetServerEnabled { enabled } => {
                self.server_enabled = enabled;
                if enabled {
                    self.send("GET", "/v1/me/entitlements", None, Purpose::Entitlements);
                    if matches!(self.store, Some(StoreKind::AppStore | StoreKind::PlayStore)) {
                        self.send("GET", "/v1/billing/account-token", None, Purpose::AccountToken);
                    }
                    self.maybe_activate_license();
                } else {
                    self.account = None;
                }
                BillingReply::Ok
            }
            C::Refresh => {
                if self.server_enabled {
                    self.send("GET", "/v1/me/entitlements", None, Purpose::Entitlements);
                }
                BillingReply::Ok
            }
            C::EntitlementsPushed { json } => {
                self.set_entitlements(store, json.as_bytes());
                BillingReply::Ok
            }
            C::BeginPurchase { plan, period } => {
                if self.entitlements.in_org() {
                    return BillingReply::ContactAdmin;
                }
                if !self.purchases_allowed() {
                    self.purchase = PurchaseState::Failed { error: PurchaseError::NotAllowed };
                    return err(crate::i18n::t("purchase-error-not-allowed"));
                }
                if !self.server_enabled {
                    self.purchase = PurchaseState::Failed { error: PurchaseError::Network };
                    return err(crate::i18n::t("purchase-error-network"));
                }
                let Some(s) = self.store else { return err("aucun magasin") };
                self.purchase = PurchaseState::Starting { plan: plan.clone(), period: period.clone() };
                match s {
                    StoreKind::Stripe => {
                        self.send("POST", "/v1/billing/checkout", Some(serde_json::json!({ "plan": plan, "period": period })), Purpose::Checkout);
                        BillingReply::Ok
                    }
                    StoreKind::AppStore | StoreKind::PlayStore => {
                        let Some(p) = self.products.iter().find(|x| x.plan == plan && x.period == period).cloned() else {
                            self.purchase = PurchaseState::Failed { error: PurchaseError::ProductUnavailable };
                            return err(crate::i18n::t("purchase-error-unavailable"));
                        };
                        let Some((token, obf)) = self.account.clone() else {
                            self.send("GET", "/v1/billing/account-token", None, Purpose::AccountToken);
                            self.purchase = PurchaseState::Failed { error: PurchaseError::Network };
                            return err("identifiant de compte en cours de chargement, réessayez");
                        };
                        BillingReply::Store {
                            action: if s == StoreKind::AppStore {
                                StoreAction::AppStorePurchase { product_id: p.product_id, app_account_token: token }
                            } else {
                                StoreAction::PlayPurchase { product_id: p.product_id, obfuscated_account_id: obf }
                            },
                        }
                    }
                }
            }
            C::StoreResult { result } => {
                match result {
                    StoreResult::AppStore { signed_transaction } => {
                        self.purchase = PurchaseState::Verifying;
                        self.send("POST", "/v1/billing/apple/transactions", Some(serde_json::json!({ "signed_transaction": signed_transaction })), Purpose::Verify);
                    }
                    StoreResult::AppStoreTransaction { transaction_id } => {
                        self.purchase = PurchaseState::Verifying;
                        self.send("POST", "/v1/billing/apple/transactions", Some(serde_json::json!({ "transaction_id": transaction_id })), Purpose::Verify);
                    }
                    StoreResult::Play { product_id, purchase_token } => {
                        self.purchase = PurchaseState::Verifying;
                        self.send("POST", "/v1/billing/google/purchases", Some(serde_json::json!({ "product_id": product_id, "purchase_token": purchase_token })), Purpose::Verify);
                    }
                    StoreResult::Cancelled => self.purchase = PurchaseState::Idle,
                    StoreResult::Pending => self.purchase = PurchaseState::Pending,
                    StoreResult::Failed { message } => self.purchase = PurchaseState::Failed { error: PurchaseError::Other { code: message } },
                }
                BillingReply::Ok
            }
            C::StripeReturned { url } => {
                if url.contains("cancel") {
                    self.purchase = PurchaseState::Idle;
                } else {
                    self.purchase = PurchaseState::Activating { since_ms: now };
                    self.send("GET", "/v1/me/entitlements", None, Purpose::Entitlements);
                }
                BillingReply::Ok
            }
            C::Restore => match self.store {
                Some(StoreKind::AppStore | StoreKind::PlayStore) => BillingReply::Store { action: StoreAction::CollectRestore },
                _ => {
                    self.send("GET", "/v1/me/entitlements", None, Purpose::Entitlements);
                    BillingReply::Ok
                }
            },
            C::RestoreCollected { apple, google } => {
                self.purchase = PurchaseState::Verifying;
                let google: Vec<serde_json::Value> = google.into_iter().map(|(p, t)| serde_json::json!({ "product_id": p, "purchase_token": t })).collect();
                self.send("POST", "/v1/billing/restore", Some(serde_json::json!({ "apple": apple, "google": google })), Purpose::Restore);
                BillingReply::Ok
            }
            C::RestoreAppleTransactions { transaction_ids } => {
                self.purchase = PurchaseState::Verifying;
                let mut ids = transaction_ids;
                ids.sort();
                ids.dedup();
                self.send("POST", "/v1/billing/restore", Some(serde_json::json!({ "apple_transaction_ids": ids })), Purpose::Restore);
                BillingReply::Ok
            }
            C::Manage { action } => {
                let view = plan_view(&self.entitlements, &self.policies(), 0, now);
                match view.manage {
                    gates::Manage::Portal => {
                        self.send("POST", "/v1/billing/portal", Some(serde_json::json!({ "action": action })), Purpose::Portal);
                        BillingReply::Ok
                    }
                    gates::Manage::AppStore | gates::Manage::PlayStore => BillingReply::Store { action: StoreAction::OpenStoreSubscriptions { product_id: self.products.iter().find(|p| p.plan == self.entitlements.plan).map(|p| p.product_id.clone()) } },
                    gates::Manage::ContactAdmin => BillingReply::ContactAdmin,
                    gates::Manage::None => err(crate::i18n::t("purchase-error-no-subscription")),
                }
            }
            C::StartTrial => {
                self.send("POST", "/v1/billing/trial", Some(serde_json::json!({})), Purpose::Trial);
                BillingReply::Ok
            }
            C::RedeemCode { code } => {
                self.send("POST", "/v1/billing/codes/redeem", Some(serde_json::json!({ "code": code })), Purpose::Redeem);
                BillingReply::Ok
            }
            C::Dismiss => {
                self.purchase = PurchaseState::Idle;
                BillingReply::Ok
            }
            C::HttpResponse { id, status, body } => self.on_response(store, id, status, &body),
        }
    }

    fn on_response(&mut self, store: &dyn LibraryStore, id: u64, status: u16, body: &[u8]) -> BillingReply {
        let Some(purpose) = self.pending.remove(&id) else { return err("réponse inconnue") };
        let ok = (200..300).contains(&status);
        let v: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
        let fail = |code: &str| -> PurchaseError {
            match (status, code) {
                (0, _) => PurchaseError::Network,
                (_, "purchase_linked_to_other_account") => PurchaseError::LinkedToOtherAccount,
                (_, "invalid_receipt" | "invalid_purchase_token") => PurchaseError::InvalidReceipt,
                (_, "unknown_product") => PurchaseError::ProductUnavailable,
                (_, "store_unconfigured") => PurchaseError::StoreUnavailable,
                (_, c) => PurchaseError::Other { code: c.to_string() },
            }
        };
        let code = v["error"]["code"].as_str().unwrap_or("").to_string();
        match purpose {
            Purpose::Entitlements => {
                if ok {
                    self.set_entitlements(store, body);
                }
            }
            Purpose::AccountToken => {
                if let (Some(t), Some(o)) = (v["app_account_token"].as_str(), v["obfuscated_account_id"].as_str()) {
                    self.account = Some((t.to_string(), o.to_string()));
                }
            }
            Purpose::Checkout => {
                if let Some(url) = v["checkout_url"].as_str().filter(|_| ok) {
                    return BillingReply::OpenUrl { url: url.to_string() };
                }
                self.purchase = PurchaseState::Failed { error: fail(&code) };
            }
            Purpose::Portal => {
                if let Some(url) = v["portal_url"].as_str().filter(|_| ok) {
                    return BillingReply::OpenUrl { url: url.to_string() };
                }
                return err(code);
            }
            Purpose::Verify | Purpose::Restore => {
                if ok {
                    let e = v.get("entitlements").cloned().unwrap_or(v.clone());
                    if let Ok(raw) = serde_json::to_vec(&e) {
                        self.set_entitlements(store, &raw);
                    }
                    if !matches!(self.purchase, PurchaseState::Succeeded { .. }) {
                        self.purchase = PurchaseState::Idle;
                    }
                } else {
                    self.purchase = PurchaseState::Failed { error: fail(&code) };
                }
            }
            Purpose::Trial | Purpose::Redeem | Purpose::License => {
                if ok {
                    if let Some(e) = v.get("entitlements") {
                        if let Ok(raw) = serde_json::to_vec(e) {
                            self.set_entitlements(store, &raw);
                        }
                    }
                    self.send("GET", "/v1/me/entitlements", None, Purpose::Entitlements);
                } else {
                    if purpose == Purpose::License {
                        // Nouvel essai au prochain lancement.
                        self.license_done = status == 409 || status == 404;
                    }
                    return err(code);
                }
            }
        }
        BillingReply::Ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::memory_server;
    use serde_json::json;

    fn respond(c: &mut BillingController, store: &dyn LibraryStore, path: &str, status: u16, body: serde_json::Value) -> BillingReply {
        let reqs = c.take_requests();
        let r = reqs.iter().find(|r| r.path == path).unwrap_or_else(|| panic!("pas de requête {path} : {reqs:?}")).clone();
        c.outbox.extend(reqs.into_iter().filter(|x| x.id != r.id));
        c.dispatch(store, BillingCommand::HttpResponse { id: r.id, status, body: serde_json::to_vec(&body).unwrap() }, 0)
    }

    fn free() -> serde_json::Value {
        json!({ "plan": "free", "paid": false, "plan_source": "none", "capabilities": { "ai_chat": false }, "limits": { "max_notes": 5 }, "counters": [] })
    }

    #[test]
    fn app_store_purchase_and_offline_cache() {
        let srv = memory_server();
        let store = srv.client();
        let mut c = BillingController::load(&store);
        c.dispatch(&store, BillingCommand::SetStore { store: StoreKind::AppStore, products: vec![Product { product_id: "ch.dowzenote.study.yearly".into(), plan: "study".into(), period: "yearly".into(), display_price: Some("39,99 €".into()) }] }, 0);
        c.dispatch(&store, BillingCommand::SetServerEnabled { enabled: true }, 0);
        respond(&mut c, &store, "/v1/me/entitlements", 200, free());
        respond(&mut c, &store, "/v1/billing/account-token", 200, json!({ "app_account_token": "T", "obfuscated_account_id": "O" }));
        let r = c.dispatch(&store, BillingCommand::BeginPurchase { plan: "study".into(), period: "yearly".into() }, 0);
        assert_eq!(r, BillingReply::Store { action: StoreAction::AppStorePurchase { product_id: "ch.dowzenote.study.yearly".into(), app_account_token: "T".into() } });
        c.dispatch(&store, BillingCommand::StoreResult { result: StoreResult::AppStore { signed_transaction: "jws".into() } }, 0);
        assert_eq!(c.view(0, 0).purchase, PurchaseState::Verifying);
        respond(&mut c, &store, "/v1/billing/apple/transactions", 200, json!({ "entitlements": { "plan": "study", "paid": true, "plan_source": "apple", "renews_at_ms": 9 } }));
        assert_eq!(c.view(0, 0).purchase, PurchaseState::Succeeded { plan: "study".into() });
        assert_eq!(c.view(0, 0).plan.manage, gates::Manage::AppStore);
        // Relancement hors ligne : dernière offre connue.
        let again = BillingController::load(&store);
        assert_eq!(again.entitlements.plan, "study");
        // Restaurer : la coquille rassemble les transactions.
        assert_eq!(c.dispatch(&store, BillingCommand::Restore, 0), BillingReply::Store { action: StoreAction::CollectRestore });
        c.dispatch(&store, BillingCommand::RestoreCollected { apple: vec!["a".into()], google: vec![] }, 0);
        respond(&mut c, &store, "/v1/billing/restore", 409, json!({ "error": { "code": "purchase_linked_to_other_account" } }));
        assert_eq!(c.view(0, 0).purchase, PurchaseState::Failed { error: PurchaseError::LinkedToOtherAccount });
    }

    #[test]
    fn storekit1_transaction_ids_are_verified_by_the_server() {
        let srv = memory_server();
        let store = srv.client();
        let mut c = BillingController::load(&store);
        c.dispatch(&store, BillingCommand::SetStore { store: StoreKind::AppStore, products: vec![] }, 0);
        c.dispatch(&store, BillingCommand::SetServerEnabled { enabled: true }, 0);
        respond(&mut c, &store, "/v1/me/entitlements", 200, free());
        respond(&mut c, &store, "/v1/billing/account-token", 200, json!({ "app_account_token": "T", "obfuscated_account_id": "O" }));
        c.dispatch(&store, BillingCommand::StoreResult { result: StoreResult::AppStoreTransaction { transaction_id: "2000000123".into() } }, 0);
        assert_eq!(c.view(0, 0).purchase, PurchaseState::Verifying, "« Vérification… » pendant l'appel au serveur");
        let reqs = c.take_requests();
        let r = reqs.iter().find(|r| r.path == "/v1/billing/apple/transactions").unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(r.body.as_ref().unwrap()).unwrap(), json!({ "transaction_id": "2000000123" }));
        c.outbox.extend(reqs);
        respond(&mut c, &store, "/v1/billing/apple/transactions", 200, json!({ "entitlements": { "plan": "study", "paid": true, "plan_source": "apple" } }));
        assert_eq!(c.view(0, 0).purchase, PurchaseState::Succeeded { plan: "study".into() });
        // Restauration StoreKit 1 : un seul appel, identifiants dédoublonnés.
        c.dispatch(&store, BillingCommand::Dismiss, 0);
        c.dispatch(&store, BillingCommand::RestoreAppleTransactions { transaction_ids: vec!["b".into(), "a".into(), "b".into()] }, 0);
        assert_eq!(c.view(0, 0).purchase, PurchaseState::Verifying);
        let reqs = c.take_requests();
        assert_eq!(reqs.len(), 1);
        assert_eq!(serde_json::from_slice::<serde_json::Value>(reqs[0].body.as_ref().unwrap()).unwrap(), json!({ "apple_transaction_ids": ["a", "b"] }));
        c.outbox.extend(reqs);
        respond(&mut c, &store, "/v1/billing/restore", 200, json!({ "results": [], "entitlements": { "plan": "study", "paid": true, "plan_source": "apple" } }));
        assert_eq!(c.view(0, 0).purchase, PurchaseState::Idle);
    }

    #[test]
    fn stripe_checkout_activation_and_managed_policies() {
        let srv = memory_server();
        let store = srv.client();
        let mut c = BillingController::load(&store);
        c.dispatch(&store, BillingCommand::SetStore { store: StoreKind::Stripe, products: vec![] }, 0);
        c.dispatch(&store, BillingCommand::SetServerEnabled { enabled: true }, 0);
        respond(&mut c, &store, "/v1/me/entitlements", 200, free());
        c.dispatch(&store, BillingCommand::BeginPurchase { plan: "study".into(), period: "yearly".into() }, 0);
        let r = respond(&mut c, &store, "/v1/billing/checkout", 200, json!({ "checkout_url": "https://checkout.example/x" }));
        assert_eq!(r, BillingReply::OpenUrl { url: "https://checkout.example/x".into() });
        c.dispatch(&store, BillingCommand::StripeReturned { url: "dowze-note://billing/success?session_id=cs_1".into() }, 5);
        assert_eq!(c.view(0, 5).purchase, PurchaseState::Activating { since_ms: 5 });
        respond(&mut c, &store, "/v1/me/entitlements", 200, json!({ "plan": "study", "paid": true, "plan_source": "stripe" }));
        assert_eq!(c.view(0, 0).purchase, PurchaseState::Succeeded { plan: "study".into() });
        c.dispatch(&store, BillingCommand::Manage { action: Some("cancel".into()) }, 0);
        assert_eq!(respond(&mut c, &store, "/v1/billing/portal", 200, json!({ "portal_url": "https://portal" })), BillingReply::OpenUrl { url: "https://portal".into() });

        // Appareil d'élève : achats interdits, IA coupée, clé de licence activée.
        let m = ManagedConfig::read(&JsonSource(json!({ "PurchasesAllowed": false, "AiFeaturesAllowed": false, "LicenseKey": "DOWZENOTE-KEY" })));
        c.dispatch(&store, BillingCommand::SetManagedConfig { config: m }, 0);
        let reqs = c.take_requests();
        assert!(reqs.iter().any(|r| r.path == "/v1/licenses/activate" && String::from_utf8_lossy(r.body.as_ref().unwrap()).contains("DOWZENOTE-KEY")));
        let v = c.view(0, 0);
        assert!(!v.can_purchase && !v.plan.learn_visible);
        assert_eq!(c.check(&Gate::Chat), Decision::Hidden);
        assert!(matches!(c.dispatch(&store, BillingCommand::BeginPurchase { plan: "study_max".into(), period: "yearly".into() }, 0), BillingReply::Error { .. }));
        let d = c.from_error(403, br#"{"error":{"code":"note_limit_reached","details":{"max_notes":5}}}"#).unwrap();
        assert!(matches!(d, Decision::Paywall { upgrade: false, .. }), "achats interdits : pas de bouton d'achat");
    }
}
