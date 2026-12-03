//! Authentification (§2) : lien magique, mot de passe, rotation des jetons longs et révocation
//! de la famille en cas de réutilisation, appareils, OIDC contre un fournisseur simulé
//! (RS256 + JWKS) avec OAuth 2.1 + PKCE pour l'application, suppression différée et export.

mod common;

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Form, Query, State};
use axum::response::{IntoResponse, Redirect};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use common::*;
use dowze_note_server::config::OidcProviderConfig;
use parking_lot::Mutex;
use reqwest::Method;
use rsa::pkcs1::EncodeRsaPrivateKey;
use rsa::traits::PublicKeyParts;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

#[derive(Clone)]
struct Mock {
    issuer: String,
    pem: String,
    n: String,
    e: String,
    codes: Arc<Mutex<HashMap<String, (String, String)>>>, // code → (nonce, challenge)
}

async fn mock_provider() -> (String, tokio::task::JoinHandle<()>) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let issuer = format!("http://{}", l.local_addr().unwrap());
    let key = tokio::task::spawn_blocking(|| rsa::RsaPrivateKey::new(&mut rand::thread_rng(), 2048).unwrap()).await.unwrap();
    let pem = key.to_pkcs1_pem(rsa::pkcs1::LineEnding::LF).unwrap().to_string();
    let m = Mock {
        issuer: issuer.clone(),
        pem,
        n: URL_SAFE_NO_PAD.encode(key.n().to_bytes_be()),
        e: URL_SAFE_NO_PAD.encode(key.e().to_bytes_be()),
        codes: Default::default(),
    };
    let app = Router::new()
        .route("/.well-known/openid-configuration", get(|State(m): State<Mock>| async move {
            Json(json!({ "issuer": m.issuer, "authorization_endpoint": format!("{}/authorize", m.issuer),
                "token_endpoint": format!("{}/token", m.issuer), "jwks_uri": format!("{}/jwks", m.issuer) }))
        }))
        .route("/jwks", get(|State(m): State<Mock>| async move {
            Json(json!({ "keys": [{ "kty": "RSA", "kid": "k1", "alg": "RS256", "use": "sig", "n": m.n, "e": m.e }] }))
        }))
        .route("/authorize", get(|State(m): State<Mock>, Query(q): Query<HashMap<String, String>>| async move {
            let code = format!("code-{}", uuid::Uuid::new_v4());
            m.codes.lock().insert(code.clone(), (q["nonce"].clone(), q["code_challenge"].clone()));
            Redirect::to(&format!("{}?code={code}&state={}", q["redirect_uri"], q["state"])).into_response()
        }))
        .route("/token", post(|State(m): State<Mock>, Form(f): Form<HashMap<String, String>>| async move {
            let (nonce, challenge) = m.codes.lock().remove(&f["code"]).expect("code inconnu");
            let v = URL_SAFE_NO_PAD.encode(Sha256::digest(f["code_verifier"].as_bytes()));
            assert_eq!(v, challenge, "PKCE du serveur Dowze Note vers le fournisseur");
            assert_eq!(f["client_secret"], "secret");
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
            let claims = json!({ "iss": m.issuer, "aud": "dowze-note-client", "sub": "sujet-42", "email": "Fed@Example.com",
                "email_verified": true, "name": "Fédéré", "nonce": nonce, "iat": now, "exp": now + 300 });
            let mut h = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
            h.kid = Some("k1".into());
            let t = jsonwebtoken::encode(&h, &claims, &jsonwebtoken::EncodingKey::from_rsa_pem(m.pem.as_bytes()).unwrap()).unwrap();
            Json(json!({ "id_token": t, "access_token": "at", "token_type": "Bearer" }))
        }))
        .with_state(m);
    let h = tokio::spawn(async move {
        axum::serve(l, app).await.unwrap();
    });
    (issuer, h)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn oidc_federated_login_with_pkce() {
    let (issuer, _h) = mock_provider().await;
    let iss = issuer.clone();
    let srv = start_with(Options {
        configure: Some(Box::new(move |cfg, p| {
            let c = OidcProviderConfig {
                name: "google".into(),
                issuer: iss,
                client_id: "dowze-note-client".into(),
                client_secret: Some("secret".into()),
                scopes: "openid email profile".into(),
                apple_team_id: None,
                apple_key_id: None,
                apple_private_key: None,
                multi_tenant: false,
                native_client_ids: Vec::new(),
            };
            cfg.oidc.push(c.clone());
            p.oidc.insert(c, &dowze_note_server::http_client());
        })),
        ..Default::default()
    })
    .await;
    let providers: Value = srv.http.get(srv.url("/v1/auth/providers")).send().await.unwrap().json().await.unwrap();
    assert_eq!(providers["providers"], json!(["google"]));
    // Application native : PKCE vers Dowze Note.
    let verifier = "verifier-de-l-application-assez-long-0123456789";
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let start = srv
        .http
        .get(srv.url(&format!("/v1/auth/federated/google/start?client_id=desktop&redirect_uri=http://127.0.0.1:9/cb&code_challenge={challenge}&state=xyz")))
        .send()
        .await
        .unwrap();
    assert_eq!(start.status(), 303);
    let to_provider = start.headers()["location"].to_str().unwrap().to_string();
    assert!(to_provider.starts_with(&issuer));
    // Le navigateur suit : fournisseur → rappel Dowze Note → application.
    let r = srv.http.get(&to_provider).send().await.unwrap();
    let callback = r.headers()["location"].to_str().unwrap().to_string();
    let r = srv.http.get(&callback).send().await.unwrap();
    assert_eq!(r.status(), 303, "{}", r.text().await.unwrap());
    let to_app = url::Url::parse(r.headers()["location"].to_str().unwrap()).unwrap();
    assert_eq!(to_app.path(), "/cb");
    let q: HashMap<String, String> = to_app.query_pairs().into_owned().collect();
    assert_eq!(q["state"], "xyz");
    // Mauvais vérificateur : refusé, et le code est consommé.
    let tok = |v: &str| {
        srv.http
            .post(srv.url("/v1/oauth/token"))
            .form(&[("grant_type", "authorization_code"), ("code", q["code"].as_str()), ("code_verifier", v), ("client_id", "desktop"), ("redirect_uri", "http://127.0.0.1:9/cb")])
            .send()
    };
    let r = tok("mauvais").await.unwrap();
    assert_eq!(r.status(), 401);
    // Nouveau parcours complet, bon vérificateur.
    let start = srv
        .http
        .get(srv.url(&format!("/v1/auth/federated/google/start?client_id=desktop&redirect_uri=http://127.0.0.1:9/cb&code_challenge={challenge}")))
        .send()
        .await
        .unwrap();
    let r = srv.http.get(start.headers()["location"].to_str().unwrap()).send().await.unwrap();
    let r = srv.http.get(r.headers()["location"].to_str().unwrap()).send().await.unwrap();
    let to_app = url::Url::parse(r.headers()["location"].to_str().unwrap()).unwrap();
    let code = to_app.query_pairs().find(|(k, _)| k == "code").unwrap().1.to_string();
    let r = srv
        .http
        .post(srv.url("/v1/oauth/token"))
        .form(&[("grant_type", "authorization_code"), ("code", code.as_str()), ("code_verifier", verifier), ("client_id", "desktop")])
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let t: Value = r.json().await.unwrap();
    let me: Value = srv.http.get(srv.url("/v1/me")).bearer_auth(t["access_token"].as_str().unwrap()).send().await.unwrap().json().await.unwrap();
    assert_eq!(me["email"], "fed@example.com");
    assert_eq!(me["display_name"], "Fédéré");
    let fed: Value = srv.http.get(srv.url("/v1/me/federated")).bearer_auth(t["access_token"].as_str().unwrap()).send().await.unwrap().json().await.unwrap();
    assert_eq!(fed["items"][0]["provider"], "google");
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn passwords_refresh_rotation_devices_deletion_export() {
    let srv = start().await;
    // Mot de passe.
    let r = srv.http.post(srv.url("/v1/auth/register")).json(&json!({ "email": "pw@example.com", "password": "court" })).send().await.unwrap();
    assert_eq!(r.status(), 400);
    let r: Value = srv
        .http
        .post(srv.url("/v1/auth/register"))
        .json(&json!({ "email": "pw@example.com", "password": "un mot de passe long", "display_name": "P" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let refresh1 = r["tokens"]["refresh_token"].as_str().unwrap().to_string();
    let r = srv.http.post(srv.url("/v1/auth/login")).json(&json!({ "email": "pw@example.com", "password": "faux" })).send().await.unwrap();
    assert_eq!(r.status(), 401);
    let r = srv.http.post(srv.url("/v1/auth/login")).json(&json!({ "email": "PW@example.com", "password": "un mot de passe long" })).send().await.unwrap();
    assert_eq!(r.status(), 200);
    // En-tête Dowze-Note-Client obligatoire.
    let r = reqwest::Client::new().post(srv.url("/v1/auth/login")).json(&json!({})).send().await.unwrap();
    assert_eq!(r.status(), 400);

    // Rotation : l'ancien jeton long réutilisé révoque toute la famille.
    let r: Value = srv.http.post(srv.url("/v1/auth/refresh")).json(&json!({ "refresh_token": refresh1 })).send().await.unwrap().json().await.unwrap();
    let refresh2 = r["tokens"]["refresh_token"].as_str().unwrap().to_string();
    let access2 = r["tokens"]["access_token"].as_str().unwrap().to_string();
    assert_eq!(srv.http.get(srv.url("/v1/me")).bearer_auth(&access2).send().await.unwrap().status(), 200);
    let r = srv.http.post(srv.url("/v1/auth/refresh")).json(&json!({ "refresh_token": refresh1 })).send().await.unwrap();
    assert_eq!(r.status(), 401);
    let r = srv.http.post(srv.url("/v1/auth/refresh")).json(&json!({ "refresh_token": refresh2 })).send().await.unwrap();
    assert_eq!(r.status(), 401, "famille révoquée");
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    // Le cache de session (10 s) est vidé à la révocation.
    assert_eq!(srv.http.get(srv.url("/v1/me")).bearer_auth(&access2).send().await.unwrap().status(), 401);

    // Appareils : suppression = déconnexion à distance.
    let u = srv.user("dev@example.com").await;
    let devs = u.get("/v1/devices").await;
    assert_eq!(devs["items"][0]["current"], true);
    let (s, _) = u.status(Method::DELETE, &format!("/v1/devices/{}", u.device_id), None).await;
    assert_eq!(s, 204);
    let (s, _) = u.status(Method::GET, "/v1/me", None).await;
    assert_eq!(s, 401);

    // Export RGPD puis suppression différée, annulée par une reconnexion.
    let u = srv.user("gdpr@example.com").await;
    let note = u.create_note("Données").await;
    let job = u.post("/v1/me/export", json!({})).await["job_id"].as_str().unwrap().to_string();
    let mut url = None;
    for _ in 0..100 {
        let s = u.get(&format!("/v1/me/export/{job}")).await;
        if s["state"] == "succeeded" {
            url = s["url"].as_str().map(String::from);
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let zip = srv.http.get(url.expect("export prêt")).send().await.unwrap().bytes().await.unwrap();
    let mut a = zip::ZipArchive::new(std::io::Cursor::new(zip.to_vec())).unwrap();
    assert!(a.by_name(&format!("notes/{note}/journal.dowzenote")).is_ok());
    assert!(a.by_name("profil.json").is_ok());
    assert!(srv.mailer.last_for("gdpr@example.com").unwrap().subject.contains("export"));
    let d = u.status(Method::DELETE, "/v1/me", None).await;
    assert_eq!(d.0, 200);
    let (s, _) = u.status(Method::GET, "/v1/me", None).await;
    assert_eq!(s, 401);
    let u2 = srv.user("gdpr@example.com").await; // reconnexion par lien magique
    let me = u2.get("/v1/me").await;
    assert!(me["deletion_requested_at_ms"].is_null(), "suppression annulée");
    // Suppression effective après 30 jours.
    u2.status(Method::DELETE, "/v1/me", None).await;
    srv.clock.advance(31 * 86_400_000);
    let n = dowze_note_server::account::purge_deleted_accounts(&srv.st).await.unwrap();
    assert_eq!(n, 1);
    let purged: Option<i64> = sqlx::query_scalar("select purged_at_ms from notes where note_id = $1").bind(note).fetch_one(&srv.st.db).await.unwrap();
    assert!(purged.is_some());
    srv.stop().await;
}
