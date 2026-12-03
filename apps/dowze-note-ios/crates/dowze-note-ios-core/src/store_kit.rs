//! Achats intégrés par le StoreKit d'origine (`SKPaymentQueue`, `SKProductsRequest`), seul
//! accessible depuis Rust : StoreKit 2 n'a pas d'API Objective-C et Dowze Note est 100 % Rust.
//!
//! Parcours : `BillingCommand::BeginPurchase` → `StoreAction::AppStorePurchase { product_id,
//! app_account_token }` → `SKMutablePayment` avec `applicationUsername` = le jeton (UUID : Apple
//! le recopie en `appAccountToken` dans la transaction signée) → transaction `purchased` →
//! **identifiant de transaction** envoyé au serveur (`POST /v1/billing/apple/transactions`
//! `{ "transaction_id" }`), qui obtient la transaction signée par l'App Store Server API (Get
//! Transaction Info) et renvoie les droits → `BillingCommand::EntitlementsPushed`.

use nb_app::billing::Product;

/// Produits App Store de Dowze Note : (identifiant, offre, période). À garder identiques à
/// `DOWZE_NOTE_APPLE_PRODUCTS` du serveur (`produit=offre:période`).
pub const PRODUCTS: [(&str, &str, &str); 6] = [
    ("ch.dowzenote.notes.monthly", "notes", "monthly"),
    ("ch.dowzenote.notes.yearly", "notes", "yearly"),
    ("ch.dowzenote.study.monthly", "study", "monthly"),
    ("ch.dowzenote.study.yearly", "study", "yearly"),
    ("ch.dowzenote.study_max.monthly", "study_max", "monthly"),
    ("ch.dowzenote.study_max.yearly", "study_max", "yearly"),
];

/// Produits pour `BillingCommand::SetStore`, avec le prix localisé quand le magasin l'a donné.
pub fn products(price_of: impl Fn(&str) -> Option<String>) -> Vec<Product> {
    PRODUCTS.iter().map(|(id, plan, period)| Product { product_id: (*id).into(), plan: (*plan).into(), period: (*period).into(), display_price: price_of(id) }).collect()
}

/// `applicationUsername` : le jeton du compte s'il a la forme d'un UUID (sinon Apple ne le
/// recopie pas en `appAccountToken` ; on n'envoie alors rien).
pub fn application_username(token: &str) -> Option<String> {
    let t = token.trim().to_ascii_lowercase();
    let parts: Vec<&str> = t.split('-').collect();
    let ok = t.len() == 36 && parts.iter().map(|p| p.len()).eq([8, 4, 4, 4, 12]) && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_hexdigit()));
    ok.then_some(t)
}

/// `SKErrorPaymentCancelled`.
pub const SK_ERROR_PAYMENT_CANCELLED: isize = 2;

/// Décision pour une transaction de la file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TxOutcome {
    /// En cours (rien à faire).
    Wait,
    /// Achat réussi : vérifier par le serveur puis terminer la transaction.
    Verify { transaction_id: String },
    /// Restauration : identifiant à rassembler (puis terminer).
    Restored { transaction_id: String },
    /// Différé (« Demander l'autorisation d'achat ») : `StoreResult::Pending`.
    Pending,
    Cancelled,
    Failed { message: String },
}

/// `SKPaymentTransactionState` (0 en cours, 1 acheté, 2 échec, 3 restauré, 4 différé).
pub fn outcome(state: isize, transaction_id: Option<&str>, original_id: Option<&str>, error_code: Option<isize>, error_text: Option<&str>) -> TxOutcome {
    match state {
        1 => match transaction_id {
            Some(id) if !id.is_empty() => TxOutcome::Verify { transaction_id: id.into() },
            _ => TxOutcome::Failed { message: crate::l10n::tk("ios-store-transaction-sans-identifiant").into() },
        },
        3 => match original_id.or(transaction_id) {
            Some(id) if !id.is_empty() => TxOutcome::Restored { transaction_id: id.into() },
            _ => TxOutcome::Wait,
        },
        2 if error_code == Some(SK_ERROR_PAYMENT_CANCELLED) => TxOutcome::Cancelled,
        2 => TxOutcome::Failed { message: error_text.unwrap_or(crate::l10n::tk("ios-store-achat-refuse-par-app-store")).into() },
        4 => TxOutcome::Pending,
        _ => TxOutcome::Wait,
    }
}

/// Requête de vérification : (méthode, chemin, corps JSON).
pub fn verify_request(transaction_id: &str) -> (&'static str, &'static str, String) {
    ("POST", "/v1/billing/apple/transactions", serde_json::json!({ "transaction_id": transaction_id }).to_string())
}

/// Droits renvoyés par le serveur (`{ "entitlements": … }`) en JSON pour
/// `BillingCommand::EntitlementsPushed`.
pub fn entitlements_json(body: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    let e = v.get("entitlements")?;
    e.is_object().then(|| e.to_string())
}

/// Identifiants restaurés (sans doublon, ordre d'arrivée).
#[derive(Clone, Debug, Default)]
pub struct RestoreCollector {
    ids: Vec<String>,
    pub active: bool,
}

impl RestoreCollector {
    pub fn start(&mut self) {
        self.ids.clear();
        self.active = true;
    }
    pub fn add(&mut self, id: &str) {
        if self.active && !self.ids.iter().any(|i| i == id) {
            self.ids.push(id.into());
        }
    }
    /// Fin (`paymentQueueRestoreCompletedTransactionsFinished:` ou échec) : identifiants.
    pub fn finish(&mut self) -> Vec<String> {
        self.active = false;
        std::mem::take(&mut self.ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_and_token() {
        let p = products(|id| (id == "ch.dowzenote.study.yearly").then(|| "59,99 €".into()));
        assert_eq!(p.len(), 6);
        assert_eq!(p[3].display_price.as_deref(), Some("59,99 €"));
        assert_eq!((p[3].plan.as_str(), p[3].period.as_str()), ("study", "yearly"));
        assert_eq!(application_username(" 3F2504E0-4F89-11D3-9A0C-0305E82C3301 "), Some("3f2504e0-4f89-11d3-9a0c-0305e82c3301".into()));
        assert_eq!(application_username("pas-un-uuid"), None);
    }

    #[test]
    fn transactions() {
        assert_eq!(outcome(0, None, None, None, None), TxOutcome::Wait);
        assert_eq!(outcome(1, Some("2000001"), None, None, None), TxOutcome::Verify { transaction_id: "2000001".into() });
        assert_eq!(outcome(3, Some("2000002"), Some("1000001"), None, None), TxOutcome::Restored { transaction_id: "1000001".into() });
        assert_eq!(outcome(2, None, None, Some(SK_ERROR_PAYMENT_CANCELLED), None), TxOutcome::Cancelled);
        assert!(matches!(outcome(2, None, None, Some(0), Some("réseau")), TxOutcome::Failed { message } if message == "réseau"));
        assert_eq!(outcome(4, None, None, None, None), TxOutcome::Pending);
        let (m, path, body) = verify_request("42");
        assert_eq!((m, path), ("POST", "/v1/billing/apple/transactions"));
        assert_eq!(body, r#"{"transaction_id":"42"}"#);
        assert_eq!(entitlements_json(br#"{"grant_id":"g","entitlements":{"plan":"study"}}"#).as_deref(), Some(r#"{"plan":"study"}"#));
        assert_eq!(entitlements_json(b"{}"), None);
        let mut r = RestoreCollector::default();
        r.add("ignoré");
        r.start();
        r.add("a");
        r.add("b");
        r.add("a");
        assert_eq!(r.finish(), vec!["a".to_string(), "b".to_string()]);
        assert!(!r.active);
    }
}
