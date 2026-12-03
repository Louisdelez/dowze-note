//! Phase 6 : service unique de droits contre des prestataires simulés (aucun compte réel).
//!
//! * Stripe : Checkout (client réutilisé), webhooks signés et idempotents, délai de grâce,
//!   événements hors d'ordre, résiliation et reprise, changement d'offre au prorata,
//!   remboursement, repli sur un achat unique.
//! * App Store : autorité de test générée ici (racine P-384 → intermédiaire → feuille P-256,
//!   extensions Apple), JWS StoreKit 2, App Store Server API simulée, notifications v2,
//!   `appAccountToken`, restauration ; chaînes non fiables refusées.
//! * Google Play : `subscriptionsv2`, accusé de réception, RTDN par Pub/Sub push authentifié
//!   (jeton OIDC RS256), changement d'offre (`linkedPurchaseToken`), achat annulé.
//! * Organisations : essai, licence en volume, sièges manuels (plafond, concurrence), clé de
//!   déploiement, politiques, SSO imposé et SSO OIDC de bout en bout.

mod common;

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Form, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use common::*;
use dowze_note_server::rights::apple::{AppleApiKey, AppleSettings};
use dowze_note_server::rights::google::{GoogleSettings, ServiceAccount};
use dowze_note_server::rights::stripe::StripeSettings;
use dowze_note_server::rights::x509::Trust;
use parking_lot::Mutex;
use reqwest::Method;
use rsa::pkcs1::EncodeRsaPrivateKey;
use rsa::traits::PublicKeyParts;
use serde_json::{json, Value};
use uuid::Uuid;

const DAY: i64 = 86_400_000;

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64
}

// ------------------------------------------------------------------------------- simulateur

#[derive(Default)]
struct MockState {
    stripe_customers: u32,
    stripe_requests: Vec<(String, HashMap<String, String>)>,
    stripe_subs: HashMap<String, Value>,
    apple_status: HashMap<String, (String, Option<String>)>,
    apple_api_calls: u32,
    /// `(environnement, transaction_id)` → JWS (`Get Transaction Info`).
    apple_txs: HashMap<(String, String), String>,
    /// Appels `Get Transaction Info` par environnement.
    apple_tx_calls: Vec<String>,
    google_subs: HashMap<String, Value>,
    google_get_calls: u32,
    google_acks: Vec<String>,
    google_token_calls: u32,
    jwks: Value,
    idp: Option<Idp>,
    idp_nonces: HashMap<String, String>,
}

#[derive(Clone)]
struct Idp {
    issuer: String,
    pem: String,
}

type Mock = Arc<Mutex<MockState>>;

fn form_map(f: &[(String, String)]) -> HashMap<String, String> {
    f.iter().cloned().collect()
}

async fn stripe_post(State(m): State<Mock>, Path(rest): Path<String>, h: HeaderMap, Form(f): Form<Vec<(String, String)>>) -> Response {
    assert!(h.get("authorization").unwrap().to_str().unwrap().starts_with("Basic "), "clé secrète en authentification de base");
    let mut s = m.lock();
    let f = form_map(&f);
    s.stripe_requests.push((format!("POST /{rest}"), f.clone()));
    match rest.as_str() {
        "customers" => {
            s.stripe_customers += 1;
            Json(json!({ "id": format!("cus_{}", s.stripe_customers) })).into_response()
        }
        "checkout/sessions" => Json(json!({ "id": "cs_1", "url": "https://checkout.stripe.test/c/cs_1" })).into_response(),
        "billing_portal/sessions" => Json(json!({ "url": "https://billing.stripe.test/p/1" })).into_response(),
        r if r.starts_with("subscriptions/") => {
            let id = r.trim_start_matches("subscriptions/").to_string();
            let sub = s.stripe_subs.entry(id.clone()).or_insert_with(|| json!({ "id": id, "status": "active", "metadata": {}, "items": { "data": [{ "id": "si_1", "price": { "id": "price_study_y" }, "quantity": 1 }] } }));
            if let Some(c) = f.get("cancel_at_period_end") {
                sub["cancel_at_period_end"] = json!(c == "true");
            }
            if let Some(p) = f.get("items[0][price]") {
                sub["items"]["data"][0]["price"]["id"] = json!(p);
            }
            if let Some(q) = f.get("items[0][quantity]") {
                sub["items"]["data"][0]["quantity"] = json!(q.parse::<i64>().unwrap());
            }
            for (k, v) in &f {
                if let Some(mk) = k.strip_prefix("metadata[").and_then(|x| x.strip_suffix(']')) {
                    sub["metadata"][mk] = json!(v);
                }
            }
            sub["current_period_end"] = json!(now_ms() / 1000 + 300 * 86_400);
            Json(sub.clone()).into_response()
        }
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn stripe_get(State(m): State<Mock>, Path(rest): Path<String>) -> Response {
    let s = m.lock();
    let id = rest.trim_start_matches("subscriptions/");
    Json(s.stripe_subs.get(id).cloned().unwrap_or_else(|| json!({ "id": id, "items": { "data": [{ "id": "si_1", "price": { "id": "price_study_y" } }] } }))).into_response()
}

fn jwt_payload(token: &str) -> Value {
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(token.split('.').nth(1).unwrap()).unwrap()).unwrap()
}

async fn apple_subs(State(m): State<Mock>, h: HeaderMap, Path(id): Path<String>) -> axum::response::Response {
    let auth = h.get("authorization").unwrap().to_str().unwrap().trim_start_matches("Bearer ").to_string();
    let claims = jwt_payload(&auth);
    assert_eq!((claims["aud"].as_str(), claims["bid"].as_str()), (Some("appstoreconnect-v1"), Some("ch.dowzenote.DowzeNote")));
    let mut s = m.lock();
    s.apple_api_calls += 1;
    match s.apple_status.get(&id).cloned() {
        Some((tx, renewal)) => Json(json!({ "data": [{ "subscriptionGroupIdentifier": "g1", "lastTransactions": [{
            "originalTransactionId": id, "status": 1, "signedTransactionInfo": tx, "signedRenewalInfo": renewal }] }] })).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// `Get Transaction Info` : 404 dans l'environnement qui ne connaît pas la transaction.
async fn apple_tx_info(State(m): State<Mock>, env: &'static str, Path(id): Path<String>) -> axum::response::Response {
    let mut s = m.lock();
    s.apple_tx_calls.push(format!("{env}:{id}"));
    match s.apple_txs.get(&(env.to_string(), id)).cloned() {
        Some(jws) => Json(json!({ "signedTransactionInfo": jws })).into_response(),
        None => (StatusCode::NOT_FOUND, Json(json!({ "errorCode": 4040010, "errorMessage": "Transaction id not found." }))).into_response(),
    }
}

async fn mock_server() -> (String, Mock) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let m: Mock = Arc::new(Mutex::new(MockState::default()));
    let app = Router::new()
        .route("/stripe/v1/{*rest}", post(stripe_post).get(stripe_get))
        .route("/apple/inApps/v1/subscriptions/{id}", get(|st: State<Mock>, h: HeaderMap, p: Path<String>| apple_subs(st, h, p)))
        .route("/apple-sandbox/inApps/v1/subscriptions/{id}", get(|st: State<Mock>, h: HeaderMap, p: Path<String>| apple_subs(st, h, p)))
        .route("/apple/inApps/v1/transactions/{id}", get(|st: State<Mock>, p: Path<String>| apple_tx_info(st, "Production", p)))
        .route("/apple-sandbox/inApps/v1/transactions/{id}", get(|st: State<Mock>, p: Path<String>| apple_tx_info(st, "Sandbox", p)))
        .route("/google/token", post(|State(m): State<Mock>, Form(f): Form<HashMap<String, String>>| async move {
            assert_eq!(f["grant_type"], "urn:ietf:params:oauth:grant-type:jwt-bearer");
            assert_eq!(jwt_payload(&f["assertion"])["scope"], "https://www.googleapis.com/auth/androidpublisher");
            m.lock().google_token_calls += 1;
            Json(json!({ "access_token": "g-at", "expires_in": 3600 }))
        }))
        .route("/google/androidpublisher/v3/applications/{pkg}/purchases/subscriptionsv2/tokens/{token}", get(|State(m): State<Mock>, h: HeaderMap, Path((pkg, token)): Path<(String, String)>| async move {
            assert_eq!(pkg, "ch.dowzenote.app");
            assert_eq!(h.get("authorization").unwrap(), "Bearer g-at");
            let mut s = m.lock();
            s.google_get_calls += 1;
            match s.google_subs.get(&token) {
                Some(v) => Json(v.clone()).into_response(),
                None => StatusCode::NOT_FOUND.into_response(),
            }
        }))
        .route("/google/androidpublisher/v3/applications/{pkg}/purchases/subscriptions/{*rest}", post(|State(m): State<Mock>, Path((_pkg, rest)): Path<(String, String)>| async move {
            m.lock().google_acks.push(rest);
            StatusCode::OK
        }))
        .route("/google/certs", get(|State(m): State<Mock>| async move { Json(m.lock().jwks.clone()) }))
        .route("/idp/.well-known/openid-configuration", get(|State(m): State<Mock>| async move {
            let i = m.lock().idp.clone().unwrap().issuer;
            Json(json!({ "issuer": i, "authorization_endpoint": format!("{i}/authorize"), "token_endpoint": format!("{i}/token"), "jwks_uri": format!("{i}/jwks") }))
        }))
        .route("/idp/jwks", get(|State(m): State<Mock>| async move { Json(m.lock().jwks["idp"].clone()) }))
        .route("/idp/token", post(|State(m): State<Mock>, Form(f): Form<HashMap<String, String>>| async move {
            let s = m.lock();
            let idp = s.idp.clone().unwrap();
            assert_eq!(f["client_id"], "org-client");
            assert_eq!(f["client_secret"], "org-secret");
            let nonce = s.idp_nonces.get(&f["code"]).cloned().expect("code inconnu");
            let now = now_ms() / 1000;
            let claims = json!({ "iss": idp.issuer, "aud": "org-client", "sub": "eleve-1", "email": "Eleve@Ecole.example", "email_verified": true, "nonce": nonce, "iat": now, "exp": now + 300 });
            let mut h = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
            h.kid = Some("idp1".into());
            let t = jsonwebtoken::encode(&h, &claims, &jsonwebtoken::EncodingKey::from_rsa_pem(idp.pem.as_bytes()).unwrap()).unwrap();
            Json(json!({ "id_token": t, "access_token": "x", "token_type": "Bearer" }))
        }))
        .with_state(m.clone());
    tokio::spawn(async move {
        axum::serve(l, app).await.unwrap();
    });
    (base, m)
}

// ------------------------------------------------------------------------------- autorité Apple de test

struct TestCa {
    root_der: Vec<u8>,
    chain_b64: Vec<String>,
    leaf_pem: String,
}

fn make_ca(apple_oids: bool) -> TestCa {
    use rcgen::{BasicConstraints, CertificateParams, CustomExtension, DnType, IsCa, KeyPair, PKCS_ECDSA_P256_SHA256, PKCS_ECDSA_P384_SHA384};
    let ext = |oid: &[u64]| CustomExtension::from_oid_content(oid, vec![0x05, 0x00]);
    let root_key = KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).unwrap();
    let mut rp = CertificateParams::new(Vec::<String>::new()).unwrap();
    rp.distinguished_name.push(DnType::CommonName, "Test Root CA - G3");
    rp.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let root = rp.self_signed(&root_key).unwrap();
    let int_key = KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).unwrap();
    let mut ip = CertificateParams::new(Vec::<String>::new()).unwrap();
    ip.distinguished_name.push(DnType::CommonName, "Test WWDR G6");
    ip.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    if apple_oids {
        ip.custom_extensions.push(ext(&[1, 2, 840, 113635, 100, 6, 2, 1]));
    }
    let int = ip.signed_by(&int_key, &root, &root_key).unwrap();
    let leaf_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
    let mut lp = CertificateParams::new(Vec::<String>::new()).unwrap();
    lp.distinguished_name.push(DnType::CommonName, "Test StoreKit Signing");
    if apple_oids {
        lp.custom_extensions.push(ext(&[1, 2, 840, 113635, 100, 6, 11, 1]));
    }
    let leaf = lp.signed_by(&leaf_key, &int, &int_key).unwrap();
    TestCa {
        root_der: root.der().to_vec(),
        chain_b64: vec![STANDARD.encode(leaf.der()), STANDARD.encode(int.der()), STANDARD.encode(root.der())],
        leaf_pem: leaf_key.serialize_pem(),
    }
}

fn sign_jws(ca: &TestCa, payload: &Value) -> String {
    let mut h = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::ES256);
    h.x5c = Some(ca.chain_b64.clone());
    jsonwebtoken::encode(&h, payload, &jsonwebtoken::EncodingKey::from_ec_pem(ca.leaf_pem.as_bytes()).unwrap()).unwrap()
}

fn apple_tx(original: &str, product: &str, token: Option<&str>, expires: Option<i64>) -> Value {
    let now = now_ms();
    let mut v = json!({
        "transactionId": format!("{original}-{}", now), "originalTransactionId": original, "bundleId": "ch.dowzenote.DowzeNote", "productId": product,
        "purchaseDate": now, "originalPurchaseDate": now, "type": if expires.is_some() { "Auto-Renewable Subscription" } else { "Non-Consumable" },
        "inAppOwnershipType": "PURCHASED", "signedDate": now, "environment": "Sandbox",
    });
    if let Some(e) = expires {
        v["expiresDate"] = json!(e);
    }
    if let Some(t) = token {
        v["appAccountToken"] = json!(t);
    }
    v
}

// ------------------------------------------------------------------------------- serveur

struct Keys {
    sa_pem: String,
    push_pem: String,
}

fn rsa_key() -> (String, Value) {
    let key = rsa::RsaPrivateKey::new(&mut rand::thread_rng(), 2048).unwrap();
    let pem = key.to_pkcs1_pem(rsa::pkcs1::LineEnding::LF).unwrap().to_string();
    let jwk = json!({ "kty": "RSA", "alg": "RS256", "use": "sig", "n": URL_SAFE_NO_PAD.encode(key.n().to_bytes_be()), "e": URL_SAFE_NO_PAD.encode(key.e().to_bytes_be()) });
    (pem, jwk)
}

async fn server(base: &str, m: &Mock, ca: &TestCa) -> (TestServer, Keys) {
    let (sa_pem, _) = tokio::task::spawn_blocking(rsa_key).await.unwrap();
    let (push_pem, mut push_jwk) = tokio::task::spawn_blocking(rsa_key).await.unwrap();
    let (idp_pem, mut idp_jwk) = tokio::task::spawn_blocking(rsa_key).await.unwrap();
    push_jwk["kid"] = json!("push1");
    idp_jwk["kid"] = json!("idp1");
    {
        let mut s = m.lock();
        s.jwks = json!({ "keys": [push_jwk], "idp": { "keys": [idp_jwk] } });
        s.idp = Some(Idp { issuer: format!("{base}/idp"), pem: idp_pem });
    }
    let iap_key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).unwrap().serialize_pem();
    let base = base.to_string();
    let root = ca.root_der.clone();
    let sa = sa_pem.clone();
    let srv = start_with(Options {
        configure: Some(Box::new(move |cfg, p| {
            let prices: std::collections::BTreeMap<String, String> = [("study:yearly", "price_study_y"), ("study_max:yearly", "price_max_y"), ("team:yearly", "price_team_y"), ("perpetual:once", "price_perp")]
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect();
            cfg.stripe_prices = prices.clone();
            p.billing.payment = Some(Arc::new(dowze_note_server::billing::StripeProvider::new(reqwest::Client::new(), "sk_test_x".into(), "whsec_test".into(), prices.clone(), cfg.public_url.clone())));
            p.rights.stripe = Some(StripeSettings {
                secret_key: "sk_test_x".into(),
                api_base: format!("{base}/stripe"),
                prices,
                success_url: "dowze-note://billing/success".into(),
                cancel_url: "dowze-note://billing/cancel".into(),
                portal_return_url: "dowze-note://billing".into(),
            });
            p.rights.apple = Some(AppleSettings {
                bundle_id: "ch.dowzenote.DowzeNote".into(),
                environments: vec!["Production".into(), "Sandbox".into()],
                trust: Trust { roots: vec![root], require_apple_oids: true },
                products: dowze_note_server::rights::product_map("ch.dowzenote.study.yearly=study:yearly,ch.dowzenote.perpetual=perpetual:once"),
                api_key: Some(AppleApiKey { key_id: "KEY123".into(), issuer_id: "issuer-1".into(), private_key_pem: iap_key }),
                api_base: format!("{base}/apple"),
                sandbox_api_base: format!("{base}/apple-sandbox"),
            });
            p.rights.google = Some(GoogleSettings {
                package_name: "ch.dowzenote.app".into(),
                products: dowze_note_server::rights::product_map("study_sub:yearly=study:yearly,max_sub=study_max:yearly"),
                service_account: Some(ServiceAccount { client_email: "play@dowze-note-test.iam.example".into(), private_key_pem: sa, token_uri: format!("{base}/google/token") }),
                api_base: format!("{base}/google"),
                rtdn_audience: Some("https://dowze-note.test/v1/billing/webhooks/google".into()),
                rtdn_service_account: Some("pubsub@dowze-note-test.iam.example".into()),
                rtdn_jwks_url: format!("{base}/google/certs"),
                rtdn_token: None,
            });
            p.rights.operator_token = Some("op-secret".into());
        })),
        ..Default::default()
    })
    .await;
    (srv, Keys { sa_pem, push_pem })
}

async fn ent(u: &TestUser) -> Value {
    u.get("/v1/me/entitlements").await
}

async fn stripe_event(srv: &TestServer, ev: Value) -> u16 {
    let body = serde_json::to_vec(&ev).unwrap();
    let sig = dowze_note_server::billing::stripe_signature("whsec_test", &body, srv.st.clock.now_ms() / 1000);
    srv.http.post(srv.url("/v1/billing/webhooks/stripe")).header("stripe-signature", sig).body(body).send().await.unwrap().status().as_u16()
}

// ------------------------------------------------------------------------------- Stripe

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stripe_lifecycle_grace_proration_refund() {
    let (base, m) = mock_server().await;
    let ca = make_ca(true);
    let (srv, _) = server(&base, &m, &ca).await;
    let u = srv.user("web@example.com").await;
    let uid = u.user_id.to_string();

    // Checkout : client Stripe créé une fois, puis réutilisé.
    let c = u.post("/v1/billing/checkout", json!({ "plan": "study", "period": "yearly" })).await;
    assert_eq!(c["checkout_url"], "https://checkout.stripe.test/c/cs_1");
    u.post("/v1/billing/checkout", json!({ "plan": "study", "period": "yearly" })).await;
    {
        let s = m.lock();
        assert_eq!(s.stripe_customers, 1);
        let (_, f) = s.stripe_requests.iter().rev().find(|(p, _)| p == "POST /checkout/sessions").unwrap();
        assert_eq!((f["customer"].as_str(), f["line_items[0][price]"].as_str(), f["mode"].as_str()), ("cus_1", "price_study_y", "subscription"));
        assert_eq!(f["subscription_data[metadata][user_id]"], uid);
    }
    let now_s = now_ms() / 1000;
    let completed = json!({ "id": "evt_c1", "created": now_s, "type": "checkout.session.completed", "data": { "object": {
        "mode": "subscription", "client_reference_id": uid, "customer": "cus_1", "subscription": "sub_1", "metadata": { "user_id": uid, "plan": "study", "period": "yearly" } } } });
    assert_eq!(stripe_event(&srv, completed.clone()).await, 200);
    assert_eq!(ent(&u).await["plan"], "study");
    // Rejeu du même événement : sans effet.
    assert_eq!(stripe_event(&srv, completed).await, 200);
    let n: i64 = sqlx::query_scalar("select count(*) from entitlement_grants where source = 'stripe'").fetch_one(&srv.st.db).await.unwrap();
    assert_eq!(n, 1);
    // Signature invalide.
    let r = srv.http.post(srv.url("/v1/billing/webhooks/stripe")).header("stripe-signature", "t=1,v1=00").body("{}").send().await.unwrap();
    assert_eq!(r.status(), 400);

    let sub = |status: &str, created: i64, extra: Value| {
        let mut o = json!({ "id": "sub_1", "customer": "cus_1", "status": status, "metadata": { "user_id": uid, "plan": "study", "period": "yearly" },
            "current_period_end": now_s + 365 * 86_400, "cancel_at_period_end": false, "items": { "data": [{ "id": "si_1", "price": { "id": "price_study_y" }, "quantity": 1 }] } });
        for (k, v) in extra.as_object().unwrap() {
            o[k] = v.clone();
        }
        json!({ "id": format!("evt_{status}_{created}"), "created": created, "type": "customer.subscription.updated", "data": { "object": o } })
    };
    // Paiement en échec : délai de grâce de 7 jours, accès conservé.
    stripe_event(&srv, sub("past_due", now_s + 10, json!({}))).await;
    let e = ent(&u).await;
    assert_eq!((e["plan"].as_str(), e["state"].as_str()), (Some("study"), Some("past_due")));
    let grace = e["grace_until_ms"].as_i64().unwrap();
    assert!((grace - (now_ms() + 7 * DAY)).abs() < 60_000, "{e}");
    // Un nouvel échec ne prolonge pas la grâce.
    stripe_event(&srv, json!({ "id": "evt_inv_fail", "created": now_s + 11, "type": "invoice.payment_failed", "data": { "object": { "id": "in_0", "subscription": "sub_1" } } })).await;
    assert_eq!(ent(&u).await["grace_until_ms"].as_i64().unwrap(), grace);
    // Paiement réussi : retour à actif.
    stripe_event(&srv, json!({ "id": "evt_inv_paid", "created": now_s + 20, "type": "invoice.paid", "data": { "object": {
        "id": "in_1", "subscription": "sub_1", "payment_intent": "pi_1", "lines": { "data": [{ "period": { "end": now_s + 400 * 86_400 } }] } } } })).await;
    let e = ent(&u).await;
    assert_eq!((e["state"].as_str(), e["grace_until_ms"].as_i64()), (Some("active"), None));
    // Événement plus ancien arrivé en retard : ignoré.
    stripe_event(&srv, sub("canceled", now_s - 100, json!({}))).await;
    assert_eq!(ent(&u).await["plan"], "study");

    // Résiliation à l'échéance puis reprise.
    let e = u.post("/v1/billing/cancel", json!({})).await;
    assert_eq!((e["plan"].as_str(), e["state"].as_str()), (Some("study"), Some("cancelled")));
    assert!(e["cancel_at_ms"].is_i64());
    let e = u.post("/v1/billing/resume", json!({})).await;
    assert_eq!(e["state"], "active");
    // Montée en gamme au prorata (facturée tout de suite).
    let e = u.post("/v1/billing/change", json!({ "plan": "study_max", "period": "yearly" })).await;
    assert_eq!(e["plan"], "study_max");
    {
        let s = m.lock();
        let (_, f) = s.stripe_requests.iter().rev().find(|(p, f)| p == "POST /subscriptions/sub_1" && f.contains_key("items[0][price]")).unwrap();
        assert_eq!((f["items[0][price]"].as_str(), f["proration_behavior"].as_str(), f["items[0][id]"].as_str()), ("price_max_y", "always_invoice", "si_1"));
    }
    // Achat unique (licence perpétuelle) en plus de l'abonnement.
    stripe_event(&srv, json!({ "id": "evt_perp", "created": now_s + 30, "type": "checkout.session.completed", "data": { "object": {
        "mode": "payment", "client_reference_id": uid, "customer": "cus_1", "payment_intent": "pi_perp", "metadata": { "user_id": uid, "plan": "perpetual", "period": "once" } } } })).await;
    assert_eq!(ent(&u).await["plan"], "study_max", "le meilleur plan vivant l'emporte");
    // Remboursement total de la facture de l'abonnement : accès retiré, repli sur l'achat unique.
    stripe_event(&srv, json!({ "id": "evt_refund", "created": now_s + 40, "type": "charge.refunded", "data": { "object": {
        "id": "ch_1", "payment_intent": "pi_1", "amount": 4000, "amount_refunded": 4000, "refunded": true } } })).await;
    let e = ent(&u).await;
    assert_eq!((e["plan"].as_str(), e["plan_source"].as_str()), (Some("perpetual"), Some("stripe")));
    let grants = u.get("/v1/billing/grants").await;
    let states: Vec<(&str, &str)> = grants["items"].as_array().unwrap().iter().map(|g| (g["external_id"].as_str().unwrap_or(g["period"].as_str().unwrap_or("")), g["state"].as_str().unwrap())).collect();
    assert!(states.iter().any(|(_, s)| *s == "refunded"), "{grants}");
    let transitions: i64 = sqlx::query_scalar("select count(*) from grant_transitions t join entitlement_grants g using (grant_id) where g.external_id = 'sub_1'").fetch_one(&srv.st.db).await.unwrap();
    assert!(transitions >= 5, "historique des transitions : {transitions}");
    // Portail client.
    assert_eq!(u.post("/v1/billing/portal", json!({ "action": "update_payment" })).await["portal_url"], "https://billing.stripe.test/p/1");
    srv.stop().await;
}

// ------------------------------------------------------------------------------- App Store

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn apple_storekit2_api_notifications_restore() {
    let (base, m) = mock_server().await;
    let ca = make_ca(true);
    let (srv, _) = server(&base, &m, &ca).await;
    let u = srv.user("ios@example.com").await;
    let v = srv.user("other@example.com").await;
    let token = u.get("/v1/billing/account-token").await["app_account_token"].as_str().unwrap().to_string();
    assert_eq!(u.get("/v1/billing/account-token").await["app_account_token"], token, "stable");
    let exp = now_ms() + 30 * DAY;
    let tx = apple_tx("1000001", "ch.dowzenote.study.yearly", Some(&token), Some(exp));
    let jws = sign_jws(&ca, &tx);
    let renewal = sign_jws(&ca, &json!({ "originalTransactionId": "1000001", "autoRenewStatus": 1, "productId": "ch.dowzenote.study.yearly", "signedDate": now_ms(), "environment": "Sandbox" }));
    m.lock().apple_status.insert("1000001".into(), (jws.clone(), Some(renewal)));

    let r = u.post("/v1/billing/apple/transactions", json!({ "signed_transaction": jws })).await;
    assert_eq!(r["entitlements"]["plan"], "study");
    assert_eq!(r["entitlements"]["plan_source"], "apple");
    assert_eq!(m.lock().apple_api_calls, 1, "statut faisant foi demandé à l'App Store Server API");
    // Un autre compte ne peut pas réclamer cet achat.
    let (s, e) = v.status(Method::POST, "/v1/billing/apple/transactions", Some(json!({ "signed_transaction": jws }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (409, Some("purchase_linked_to_other_account")));
    // Chaîne d'une autre autorité, ou sans marqueurs Apple : refusée.
    let rogue = make_ca(true);
    let (s, e) = u.status(Method::POST, "/v1/billing/apple/transactions", Some(json!({ "signed_transaction": sign_jws(&rogue, &tx) }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (422, Some("invalid_receipt")));
    let no_oid = make_ca(false);
    let (s, _) = u.status(Method::POST, "/v1/billing/apple/transactions", Some(json!({ "signed_transaction": sign_jws(&no_oid, &tx) }))).await;
    assert_eq!(s, 422);
    let mut tampered = jws.clone();
    tampered.replace_range(tampered.len() - 6.., "AAAAAA");
    let (s, _) = u.status(Method::POST, "/v1/billing/apple/transactions", Some(json!({ "signed_transaction": tampered }))).await;
    assert_eq!(s, 422);

    // Notification v2 : échec de renouvellement en délai de grâce.
    let notify = |ty: &str, sub: &str, uuid: &str, tx: &Value, renewal: Option<Value>| {
        let mut data = json!({ "bundleId": "ch.dowzenote.DowzeNote", "environment": "Sandbox", "signedTransactionInfo": sign_jws(&ca, tx) });
        if let Some(r) = renewal {
            data["signedRenewalInfo"] = json!(sign_jws(&ca, &r));
        }
        json!({ "signedPayload": sign_jws(&ca, &json!({ "notificationType": ty, "subtype": sub, "notificationUUID": uuid, "data": data, "version": "2.0", "signedDate": now_ms() })) })
    };
    let lapsed = apple_tx("1000001", "ch.dowzenote.study.yearly", Some(&token), Some(now_ms() - 1000));
    let grace_until = now_ms() + 16 * DAY;
    let renewal = json!({ "originalTransactionId": "1000001", "autoRenewStatus": 1, "gracePeriodExpiresDate": grace_until, "isInBillingRetryPeriod": true, "signedDate": now_ms() + 1 });
    let body = notify("DID_FAIL_TO_RENEW", "GRACE_PERIOD", "n-1", &lapsed, Some(renewal.clone()));
    let r = srv.http.post(srv.url("/v1/billing/webhooks/apple")).json(&body).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let e = ent(&u).await;
    assert_eq!((e["plan"].as_str(), e["state"].as_str(), e["grace_until_ms"].as_i64()), (Some("study"), Some("past_due"), Some(grace_until)));
    // Même notification rejouée : ignorée ; signature invalide : 400.
    assert_eq!(srv.http.post(srv.url("/v1/billing/webhooks/apple")).json(&body).send().await.unwrap().status(), 200);
    let forged = json!({ "signedPayload": sign_jws(&rogue, &json!({ "notificationType": "REFUND", "notificationUUID": "x" })) });
    assert_eq!(srv.http.post(srv.url("/v1/billing/webhooks/apple")).json(&forged).send().await.unwrap().status(), 400);
    // Remboursement : accès retiré.
    let mut refunded = apple_tx("1000001", "ch.dowzenote.study.yearly", Some(&token), Some(exp));
    refunded["revocationDate"] = json!(now_ms());
    refunded["revocationReason"] = json!(0);
    refunded["signedDate"] = json!(now_ms() + 5);
    let r = srv.http.post(srv.url("/v1/billing/webhooks/apple")).json(&notify("REFUND", "", "n-2", &refunded, None)).send().await.unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(ent(&u).await["plan"], "free");

    // « Restaurer les achats » : achat unique retrouvé, droits du compte sur toutes les plateformes.
    let perpetual = apple_tx("2000001", "ch.dowzenote.perpetual", None, None);
    let r = u.post("/v1/billing/restore", json!({ "apple": [sign_jws(&ca, &perpetual)] })).await;
    assert_eq!(r["results"][0]["ok"], true, "{r}");
    assert_eq!(r["entitlements"]["plan"], "perpetual");
    assert_eq!(ent(&u).await["capabilities"]["unlimited_notes"], true);
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn apple_sandbox_fallback_and_restore_by_transaction_ids() {
    let (base, m) = mock_server().await;
    let ca = make_ca(true);
    let (srv, _) = server(&base, &m, &ca).await;
    let u = srv.user("testflight@example.com").await;
    let token = u.get("/v1/billing/account-token").await["app_account_token"].as_str().unwrap().to_string();
    // Achat TestFlight : inconnu de la production (404), trouvé en Sandbox.
    let exp = now_ms() + 30 * DAY;
    let sub_tx = apple_tx("3000001", "ch.dowzenote.study.yearly", Some(&token), Some(exp));
    let sub_jws = sign_jws(&ca, &sub_tx);
    let renewal = sign_jws(&ca, &json!({ "originalTransactionId": "3000001", "autoRenewStatus": 1, "productId": "ch.dowzenote.study.yearly", "signedDate": now_ms(), "environment": "Sandbox" }));
    {
        let mut s = m.lock();
        s.apple_txs.insert(("Sandbox".into(), "t-1".into()), sub_jws.clone());
        s.apple_status.insert("3000001".into(), (sub_jws.clone(), Some(renewal)));
    }
    let r = u.post("/v1/billing/apple/transactions", json!({ "transaction_id": "t-1" })).await;
    assert_eq!(r["entitlements"]["plan"], "study", "{r}");
    assert_eq!(m.lock().apple_tx_calls, vec!["Production:t-1".to_string(), "Sandbox:t-1".to_string()], "production d'abord, Sandbox sur 404");
    // Inconnu des deux environnements : refus explicite.
    let (s, e) = u.status(Method::POST, "/v1/billing/apple/transactions", Some(json!({ "transaction_id": "absent" }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (422, Some("invalid_receipt")));

    // Restauration StoreKit 1 par identifiants : doublons et renouvellements d'un même achat
    // regroupés, achat unique en production, identifiant inconnu signalé.
    let perpetual = apple_tx("4000001", "ch.dowzenote.perpetual", None, None);
    let mut renewed = sub_tx.clone();
    renewed["transactionId"] = json!("t-2");
    renewed["signedDate"] = json!(now_ms() + 10);
    {
        let mut s = m.lock();
        s.apple_txs.insert(("Production".into(), "p-1".into()), sign_jws(&ca, &perpetual));
        s.apple_txs.insert(("Sandbox".into(), "t-2".into()), sign_jws(&ca, &renewed));
        s.apple_tx_calls.clear();
    }
    let ids = json!(["t-1", "t-2", "p-1", "t-1", "absent"]);
    let r = u.post("/v1/billing/restore", json!({ "apple_transaction_ids": ids })).await;
    let results = r["results"].as_array().unwrap();
    assert_eq!(results.len(), 3, "{r}");
    let sub = results.iter().find(|x| x["original_transaction_id"] == "3000001").unwrap();
    assert_eq!((sub["ok"].as_bool(), sub["transaction_ids"].as_array().map(Vec::len)), (Some(true), Some(2)));
    assert!(results.iter().any(|x| x["original_transaction_id"] == "4000001" && x["ok"] == true));
    assert!(results.iter().any(|x| x["transaction_id"] == "absent" && x["error"] == "invalid_receipt"));
    assert_eq!(m.lock().apple_tx_calls.iter().filter(|c| c.ends_with(":t-1")).count(), 2, "identifiant dédoublonné");
    assert_eq!(r["entitlements"]["plan"], "study");
    // Rejouée : même résultat, aucun octroi en double.
    let again = u.post("/v1/billing/restore", json!({ "apple_transaction_ids": ids })).await;
    assert_eq!(again["entitlements"], r["entitlements"]);
    let grants: i64 = sqlx::query_scalar("select count(*) from entitlement_grants where source = 'apple' and subject_id = $1").bind(u.user_id).fetch_one(&srv.st.db).await.unwrap();
    assert_eq!(grants, 2);
    srv.stop().await;
}

// ------------------------------------------------------------------------------- Google Play

fn push_jwt(pem: &str, aud: &str, email: &str) -> String {
    let now = now_ms() / 1000;
    let mut h = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
    h.kid = Some("push1".into());
    let claims = json!({ "iss": "https://accounts.google.com", "aud": aud, "email": email, "email_verified": true, "iat": now, "exp": now + 600, "sub": "1" });
    jsonwebtoken::encode(&h, &claims, &jsonwebtoken::EncodingKey::from_rsa_pem(pem.as_bytes()).unwrap()).unwrap()
}

fn rtdn(id: &str, data: Value) -> Value {
    json!({ "message": { "data": STANDARD.encode(data.to_string()), "messageId": id, "publishTime": "2026-11-14T00:00:00Z" }, "subscription": "projects/p/subscriptions/rtdn" })
}

fn play_sub(state: &str, product: &str, obf: &str, ack: &str, linked: Option<&str>) -> Value {
    let expiry = nb_calendar::time::utc(now_ms() + 30 * DAY).format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
    let mut v = json!({ "subscriptionState": state, "acknowledgementState": ack, "startTime": "2026-11-01T00:00:00Z", "testPurchase": {},
        "externalAccountIdentifiers": { "obfuscatedExternalAccountId": obf },
        "lineItems": [{ "productId": product, "expiryTime": expiry, "autoRenewingPlan": { "autoRenewEnabled": true }, "offerDetails": { "basePlanId": "yearly" } }] });
    if let Some(l) = linked {
        v["linkedPurchaseToken"] = json!(l);
    }
    v
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn google_play_purchase_rtdn_upgrade_void() {
    let (base, m) = mock_server().await;
    let ca = make_ca(true);
    let (srv, keys) = server(&base, &m, &ca).await;
    let _ = keys.sa_pem;
    let u = srv.user("droid@example.com").await;
    let v = srv.user("someone@example.com").await;
    let obf = u.get("/v1/billing/account-token").await["obfuscated_account_id"].as_str().unwrap().to_string();
    m.lock().google_subs.insert("tok1".into(), play_sub("SUBSCRIPTION_STATE_ACTIVE", "study_sub", &obf, "ACKNOWLEDGEMENT_STATE_PENDING", None));
    let r = u.post("/v1/billing/google/purchases", json!({ "product_id": "study_sub", "purchase_token": "tok1" })).await;
    assert_eq!(r["entitlements"]["plan"], "study");
    assert_eq!(m.lock().google_acks, ["study_sub/tokens/tok1:acknowledge"]);
    let (s, e) = v.status(Method::POST, "/v1/billing/google/purchases", Some(json!({ "purchase_token": "tok1" }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (409, Some("purchase_linked_to_other_account")));

    let aud = "https://dowze-note.test/v1/billing/webhooks/google";
    let post = |body: Value, jwt: Option<String>| {
        let mut r = srv.http.post(srv.url("/v1/billing/webhooks/google")).json(&body);
        if let Some(j) = jwt {
            r = r.bearer_auth(j);
        }
        r.send()
    };
    let good = || Some(push_jwt(&keys.push_pem, aud, "pubsub@dowze-note-test.iam.example"));
    // Délai de grâce annoncé par RTDN (le serveur relit l'achat).
    m.lock().google_subs.insert("tok1".into(), play_sub("SUBSCRIPTION_STATE_IN_GRACE_PERIOD", "study_sub", &obf, "ACKNOWLEDGEMENT_STATE_ACKNOWLEDGED", None));
    let msg = rtdn("m-1", json!({ "version": "1.0", "packageName": "ch.dowzenote.app", "eventTimeMillis": now_ms().to_string(), "subscriptionNotification": { "version": "1.0", "notificationType": 6, "purchaseToken": "tok1", "subscriptionId": "study_sub" } }));
    assert_eq!(post(msg.clone(), None).await.unwrap().status(), 401);
    assert_eq!(post(msg.clone(), Some(push_jwt(&keys.push_pem, "https://other", "pubsub@dowze-note-test.iam.example"))).await.unwrap().status(), 401);
    assert_eq!(post(msg.clone(), Some(push_jwt(&keys.push_pem, aud, "intrus@example.com"))).await.unwrap().status(), 401);
    let calls = m.lock().google_get_calls;
    assert_eq!(post(msg.clone(), good()).await.unwrap().status(), 200);
    assert_eq!(ent(&u).await["state"], "past_due");
    assert_eq!(post(msg, good()).await.unwrap().status(), 200);
    assert_eq!(m.lock().google_get_calls, calls + 1, "message rejoué : pas de nouvel appel");
    assert_eq!(m.lock().google_acks.len(), 1, "déjà accusé");
    // Montée en gamme : nouveau jeton lié à l'ancien.
    m.lock().google_subs.insert("tok2".into(), play_sub("SUBSCRIPTION_STATE_ACTIVE", "max_sub", &obf, "ACKNOWLEDGEMENT_STATE_PENDING", Some("tok1")));
    let msg = rtdn("m-2", json!({ "packageName": "ch.dowzenote.app", "subscriptionNotification": { "notificationType": 4, "purchaseToken": "tok2", "subscriptionId": "max_sub" } }));
    assert_eq!(post(msg, good()).await.unwrap().status(), 200);
    assert_eq!(ent(&u).await["plan"], "study_max");
    let old: String = sqlx::query_scalar("select state from entitlement_grants where source = 'google' and external_id = 'tok1'").fetch_one(&srv.st.db).await.unwrap();
    assert_eq!(old, "replaced");
    // Achat annulé (remboursé) : accès retiré.
    let msg = rtdn("m-3", json!({ "packageName": "ch.dowzenote.app", "voidedPurchaseNotification": { "purchaseToken": "tok2", "orderId": "GPA.1", "productType": 1, "refundType": 1 } }));
    assert_eq!(post(msg, good()).await.unwrap().status(), 200);
    assert_eq!(ent(&u).await["plan"], "free");
    // Notification d'un achat inconnu : acceptée sans effet (l'app l'enverra).
    m.lock().google_subs.insert("tok9".into(), play_sub("SUBSCRIPTION_STATE_ACTIVE", "study_sub", "inconnu", "ACKNOWLEDGEMENT_STATE_PENDING", None));
    let msg = rtdn("m-4", json!({ "packageName": "ch.dowzenote.app", "subscriptionNotification": { "notificationType": 4, "purchaseToken": "tok9" } }));
    assert_eq!(post(msg, good()).await.unwrap().status(), 200);
    assert_eq!(m.lock().google_token_calls, 1, "jeton d'accès Google mis en cache");
    srv.stop().await;
}

// ------------------------------------------------------------------------------- organisations

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn org_trial_license_seats_policies_sso() {
    let (base, m) = mock_server().await;
    let ca = make_ca(true);
    let (srv, _) = server(&base, &m, &ca).await;
    let owner = srv.user("admin@ecole.example").await;
    let org = owner.post("/v1/orgs", json!({ "name": "École" })).await["org_id"].as_str().unwrap().to_string();
    // Essai de 30 jours : plan d'équipe, propriétaire couvert.
    let b = owner.get(&format!("/v1/orgs/{org}/billing")).await;
    assert_eq!((b["billing_state"].as_str(), b["plan"].as_str(), b["seats_max"].as_i64()), (Some("trialing"), Some("team"), Some(50)));
    assert_eq!(ent(&owner).await["plan"], "team");
    let trial_grant = b["grants"][0]["grant_id"].as_str().unwrap().to_string();

    // Licence en volume (opérateur) : 2 sièges ; l'essai est retiré.
    let op = |path: &str, body: Value| srv.http.post(srv.url(path)).bearer_auth("op-secret").json(&body).send();
    assert_eq!(srv.http.post(srv.url(&format!("/v1/operator/orgs/{org}/licenses"))).bearer_auth("faux").json(&json!({ "plan": "team_max", "seats": 2 })).send().await.unwrap().status(), 401);
    assert_eq!(op(&format!("/v1/operator/orgs/{org}/licenses"), json!({ "plan": "team_max", "seats": 2, "reference": "PO-42" })).await.unwrap().status(), 201);
    assert_eq!(op(&format!("/v1/operator/grants/{trial_grant}/revoke"), json!({})).await.unwrap().status(), 204);
    let b = owner.get(&format!("/v1/orgs/{org}/billing")).await;
    assert_eq!((b["billing_state"].as_str(), b["plan"].as_str(), b["seats_max"].as_i64()), (Some("active"), Some("team_max"), Some(2)));

    // Sièges attribués à la main.
    let (s, _) = owner.status(Method::PUT, &format!("/v1/orgs/{org}/seats/mode"), Some(json!({ "mode": "manual" }))).await;
    assert_eq!(s, 204);
    let names = ["a@ecole.example", "b@ecole.example", "c@ecole.example"];
    let mut users = Vec::new();
    for n in names {
        users.push(srv.user(n).await);
    }
    let inv = owner.post(&format!("/v1/orgs/{org}/members"), json!({ "emails": names })).await;
    assert_eq!(inv["invited"].as_array().unwrap().len(), 3, "{inv}");
    for u in &users {
        let (s, _) = u.status(Method::PATCH, &format!("/v1/orgs/{org}/members/{}", u.user_id), Some(json!({ "action": "accept" }))).await;
        assert_eq!(s, 204);
        assert_eq!(ent(u).await["plan"], "free", "membre sans siège");
    }
    // 1 siège libre (le propriétaire en occupe un) : deux attributions simultanées, une seule passe.
    let (p0, p1) = (format!("/v1/orgs/{org}/seats/{}", users[0].user_id), format!("/v1/orgs/{org}/seats/{}", users[1].user_id));
    let (r1, r2) = tokio::join!(owner.status(Method::PUT, &p0, None), owner.status(Method::PUT, &p1, None));
    let mut codes = [r1.0, r2.0];
    codes.sort();
    assert_eq!(codes, [204, 409]);
    let winner = if r1.0 == 204 { &users[0] } else { &users[1] };
    let loser = if r1.0 == 204 { &users[1] } else { &users[0] };
    assert_eq!(if r1.0 == 409 { r1.1["error"]["code"].clone() } else { r2.1["error"]["code"].clone() }, "seat_limit_reached");
    let e = ent(winner).await;
    assert_eq!((e["plan"].as_str(), e["org"]["seat"].as_bool()), (Some("team_max"), Some(true)));
    assert_eq!(ent(loser).await["plan"], "free");
    let seats = owner.get(&format!("/v1/orgs/{org}/seats")).await;
    assert_eq!((seats["seats_used"].as_i64(), seats["seats_max"].as_i64()), (Some(2), Some(2)));

    // Clé de déploiement (MDM) : organisation pleine, puis siège libéré.
    let key = owner.post(&format!("/v1/orgs/{org}/licenses"), json!({ "seats": 5 })).await["license_key"].as_str().unwrap().to_string();
    let d = srv.user("d@ecole.example").await;
    let (s, e) = d.status(Method::POST, "/v1/licenses/activate", Some(json!({ "license_key": key }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (409, Some("seat_limit_reached")));
    let (s, _) = owner.status(Method::DELETE, &format!("/v1/orgs/{org}/seats/{}", winner.user_id), None).await;
    assert_eq!(s, 204);
    assert_eq!(ent(winner).await["plan"], "free");
    let r = d.post("/v1/licenses/activate", json!({ "license_key": key })).await;
    assert_eq!(r["entitlements"]["plan"], "team_max");
    let (s, e) = d.status(Method::POST, "/v1/licenses/activate", Some(json!({ "license_key": "DOWZENOTE-NOPE" }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (404, Some("invalid_license")));

    // Politiques : au moins une destination d'export ; IA coupée visible des membres.
    let (s, _) = owner.status(Method::PUT, &format!("/v1/orgs/{org}/controls"), Some(json!({ "export_targets": [] }))).await;
    assert_eq!(s, 400);
    let (s, _) = owner.status(Method::PUT, &format!("/v1/orgs/{org}/controls"), Some(json!({ "export_targets": ["email", "ftp"] }))).await;
    assert_eq!(s, 400);
    let (s, _) = owner.status(Method::PUT, &format!("/v1/orgs/{org}/controls"), Some(json!({ "ai": false, "export_targets": ["email", "print"] }))).await;
    assert_eq!(s, 200);
    let p = ent(&d).await["policies"].clone();
    assert_eq!((p["ai"].as_bool(), p["export_targets"].clone(), p["link_sharing"].as_bool()), (Some(false), json!(["email", "print"]), Some(true)));
    let (s, e) = d.status(Method::POST, "/v1/ai/jobs", Some(json!({ "kind": "summary", "sources": [{ "type": "text", "ref": "texte" }] }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("ai_disabled")));

    // Abonnement Stripe de l'organisation, au nombre de sièges.
    let c = owner.post(&format!("/v1/orgs/{org}/billing/checkout"), json!({ "plan": "team", "period": "yearly", "seats": 10 })).await;
    assert!(c["checkout_url"].is_string());
    {
        let s = m.lock();
        let (_, f) = s.stripe_requests.iter().rev().find(|(p, _)| p == "POST /checkout/sessions").unwrap();
        assert_eq!((f["line_items[0][quantity]"].as_str(), f["subscription_data[metadata][org_id]"].as_str()), ("10", org.as_str()));
    }
    let (s, e) = owner.status(Method::POST, &format!("/v1/orgs/{org}/billing/checkout"), Some(json!({ "plan": "team", "period": "yearly", "seats": 1 }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (409, Some("seats_in_use")));
    let now_s = now_ms() / 1000;
    let ev = json!({ "id": "evt_org", "created": now_s, "type": "customer.subscription.created", "data": { "object": {
        "id": "sub_org", "customer": "cus_9", "status": "active", "metadata": { "org_id": org, "plan": "team", "period": "yearly" }, "current_period_end": now_s + 365 * 86_400,
        "items": { "data": [{ "id": "si_o", "price": { "id": "price_team_y" }, "quantity": 10 }] } } } });
    assert_eq!(stripe_event(&srv, ev).await, 200);
    let b = owner.get(&format!("/v1/orgs/{org}/billing")).await;
    assert_eq!((b["seats_max"].as_i64(), b["plan"].as_str()), (Some(12), Some("team_max")), "sièges cumulés (licence + abonnement)");
    let b = owner.put_json(&format!("/v1/orgs/{org}/billing/seats"), json!({ "seats": 15 })).await;
    assert_eq!(b["seats_max"].as_i64(), Some(17));
    let (s, _) = d.status(Method::GET, &format!("/v1/orgs/{org}/billing"), None).await;
    assert_eq!(s, 403, "facturation réservée aux administrateurs");

    // SSO imposé (Google) : connexion par lien magique refusée pour les membres.
    owner.post(&format!("/v1/orgs/{org}/domains"), json!({ "domain": "ecole.example" })).await;
    owner.post(&format!("/v1/orgs/{org}/domains/ecole.example/verify"), json!({})).await;
    let r = owner.put_json(&format!("/v1/orgs/{org}/sso"), json!({ "mode": "google", "domains": ["ecole.example"] })).await;
    assert_eq!(r["mode"], "google");
    let (s, _) = d.status(Method::GET, "/v1/me/entitlements", None).await;
    assert_eq!(s, 401, "sessions des membres révoquées");
    let (s, e) = magic_login(&srv, "d@ecole.example").await;
    assert_eq!((s, e["error"]["code"].as_str(), e["error"]["details"]["mode"].as_str()), (403, Some("sso_required"), Some("google")));
    let (s, _) = magic_login(&srv, "admin@ecole.example").await;
    assert_eq!(s, 200, "accès de secours du propriétaire");
    let st = srv.http.post(srv.url("/v1/auth/sso/start")).json(&json!({ "email": "d@ecole.example" })).send().await.unwrap().json::<Value>().await.unwrap();
    assert_eq!(st["mode"], "google");

    // SSO OIDC propre à l'organisation, de bout en bout (fournisseur simulé).
    let r = owner
        .put_json(&format!("/v1/orgs/{org}/sso"), json!({ "mode": "oidc", "issuer": format!("{base}/idp"), "client_id": "org-client", "client_secret": "org-secret", "domains": ["ecole.example"] }))
        .await;
    assert_eq!((r["mode"].as_str(), r["has_client_secret"].as_bool()), (Some("oidc"), Some(true)));
    assert!(r.get("client_secret_enc").is_none());
    let verifier = "app-verifier-0123456789-abcdefghijklmnop";
    let challenge = URL_SAFE_NO_PAD.encode(<sha2::Sha256 as sha2::Digest>::digest(verifier.as_bytes()));
    let st = srv
        .http
        .post(srv.url("/v1/auth/sso/start"))
        .json(&json!({ "email": "nouvel.eleve@ecole.example", "client_id": "dowze-note-desktop", "redirect_uri": "dowze-note://auth", "code_challenge": challenge, "state": "app-state" }))
        .send()
        .await
        .unwrap()
        .json::<Value>()
        .await
        .unwrap();
    assert_eq!(st["mode"], "oidc");
    let auth = url::Url::parse(st["authorize_url"].as_str().unwrap()).unwrap();
    assert!(auth.as_str().starts_with(&format!("{base}/idp/authorize")));
    let q: HashMap<String, String> = auth.query_pairs().into_owned().collect();
    m.lock().idp_nonces.insert("idp-code".into(), q["nonce"].clone());
    let r = srv.http.get(format!("{}?code=idp-code&state={}", q["redirect_uri"], q["state"])).send().await.unwrap();
    assert_eq!(r.status(), 303, "{}", r.text().await.unwrap_or_default());
    let loc = url::Url::parse(r.headers()["location"].to_str().unwrap()).unwrap();
    let lq: HashMap<String, String> = loc.query_pairs().into_owned().collect();
    assert_eq!(lq["state"], "app-state");
    let tokens: Value = srv
        .http
        .post(srv.url("/v1/oauth/token"))
        .form(&[("grant_type", "authorization_code"), ("code", lq["code"].as_str()), ("code_verifier", verifier), ("client_id", "dowze-note-desktop"), ("redirect_uri", "dowze-note://auth")])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let at = tokens["access_token"].as_str().expect("jetons émis");
    let me: Value = srv.http.get(srv.url("/v1/me/entitlements")).bearer_auth(at).send().await.unwrap().json().await.unwrap();
    assert_eq!(me["org"]["org_id"].as_str(), Some(org.as_str()), "provisionné dans l'organisation : {me}");
    srv.stop().await;
}

async fn magic_login(srv: &TestServer, email: &str) -> (u16, Value) {
    let r = srv.http.post(srv.url("/v1/auth/magic-link")).json(&json!({ "email": email })).send().await.unwrap();
    assert_eq!(r.status(), 204);
    let link = srv.mailer.last_for(email).unwrap().link.unwrap();
    let token = link.split("token=").nth(1).unwrap().to_string();
    let r = srv.http.post(srv.url("/v1/auth/magic-link/verify")).json(&json!({ "token": token })).send().await.unwrap();
    let s = r.status().as_u16();
    (s, r.json().await.unwrap_or(Value::Null))
}

trait PutJson {
    async fn put_json(&self, path: &str, body: Value) -> Value;
}

impl PutJson for TestUser {
    async fn put_json(&self, path: &str, body: Value) -> Value {
        let (s, v) = self.status(Method::PUT, path, Some(body)).await;
        assert!((200..300).contains(&s), "PUT {path} → {s} {v}");
        v
    }
}

#[allow(dead_code)]
fn _uuid(_: Uuid) {}
