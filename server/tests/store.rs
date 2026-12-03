//! Exigences des magasins (phase 7) : Sign in with Apple (natif et Web, nonce, relais privé,
//! nom à la première autorisation, jeton de rafraîchissement chiffré, révocation à
//! l'effacement, notifications serveur à serveur), e-mails réels (SMTP vers un puits local écrit
//! en Rust, API HTTP), signalement des réponses de l'IA.

#![allow(clippy::type_complexity)]

mod common;

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Form, State};
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use common::*;
use dowze_note_server::config::OidcProviderConfig;
use dowze_note_server::mailer::{self, HttpFormat, HttpMailer, Mailer, SmtpMailer, Template};
use parking_lot::Mutex;
use reqwest::Method;
use rsa::pkcs1::EncodeRsaPrivateKey;
use rsa::traits::PublicKeyParts;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const BUNDLE: &str = "ch.dowzenote.DowzeNote";
const SERVICES_ID: &str = "ch.dowzenote.web";

fn now_s() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64
}

fn jwt_claims(t: &str) -> Value {
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(t.split('.').nth(1).unwrap()).unwrap()).unwrap()
}

// ------------------------------------------------------------------------------- Apple simulé

#[derive(Clone, Default)]
struct Apple {
    issuer: String,
    pem: String,
    n: String,
    e: String,
    /// code → (nonce, sujet)
    codes: Arc<Mutex<HashMap<String, (Option<String>, String)>>>,
    /// (client_id, jeton, sub du secret client)
    revoked: Arc<Mutex<Vec<(String, String, String)>>>,
}

impl Apple {
    fn sign(&self, claims: &Value) -> String {
        let mut h = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
        h.kid = Some("apple-1".into());
        jsonwebtoken::encode(&h, claims, &jsonwebtoken::EncodingKey::from_rsa_pem(self.pem.as_bytes()).unwrap()).unwrap()
    }
    fn id_token(&self, aud: &str, sub: &str, nonce: Option<&str>) -> String {
        let mut c = json!({ "iss": self.issuer, "aud": aud, "sub": sub, "iat": now_s(), "exp": now_s() + 600,
            "email": "abc123@privaterelay.appleid.com", "email_verified": "true", "is_private_email": "true", "nonce_supported": true });
        if let Some(n) = nonce {
            c["nonce"] = json!(n);
        }
        self.sign(&c)
    }
}

async fn apple_mock() -> Apple {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let issuer = format!("http://{}", l.local_addr().unwrap());
    let key = tokio::task::spawn_blocking(|| rsa::RsaPrivateKey::new(&mut rand::thread_rng(), 2048).unwrap()).await.unwrap();
    let m = Apple {
        issuer: issuer.clone(),
        pem: key.to_pkcs1_pem(rsa::pkcs1::LineEnding::LF).unwrap().to_string(),
        n: URL_SAFE_NO_PAD.encode(key.n().to_bytes_be()),
        e: URL_SAFE_NO_PAD.encode(key.e().to_bytes_be()),
        ..Default::default()
    };
    let app = Router::new()
        .route("/.well-known/openid-configuration", get(|State(m): State<Apple>| async move {
            Json(json!({ "issuer": m.issuer, "authorization_endpoint": format!("{}/auth/authorize", m.issuer), "token_endpoint": format!("{}/auth/token", m.issuer),
                "jwks_uri": format!("{}/auth/keys", m.issuer), "revocation_endpoint": format!("{}/auth/revoke", m.issuer) }))
        }))
        .route("/auth/keys", get(|State(m): State<Apple>| async move { Json(json!({ "keys": [{ "kty": "RSA", "kid": "apple-1", "alg": "RS256", "use": "sig", "n": m.n, "e": m.e }] })) }))
        .route("/auth/token", post(|State(m): State<Apple>, Form(f): Form<HashMap<String, String>>| async move {
            let (nonce, sub) = m.codes.lock().remove(&f["code"]).expect("code inconnu");
            let secret = jwt_claims(&f["client_secret"]);
            assert_eq!((secret["sub"].as_str(), secret["aud"].as_str()), (Some(f["client_id"].as_str()), Some("https://appleid.apple.com")), "secret client signé pour ce client");
            Json(json!({ "id_token": m.id_token(&f["client_id"], &sub, nonce.as_deref()), "access_token": "at", "refresh_token": format!("rt-{sub}"), "token_type": "Bearer", "expires_in": 3600 }))
        }))
        .route("/auth/revoke", post(|State(m): State<Apple>, Form(f): Form<HashMap<String, String>>| async move {
            assert_eq!(f["token_type_hint"], "refresh_token");
            let sub = jwt_claims(&f["client_secret"])["sub"].as_str().unwrap().to_string();
            m.revoked.lock().push((f["client_id"].clone(), f["token"].clone(), sub));
            axum::http::StatusCode::OK
        }))
        .with_state(m.clone());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    m
}

async fn apple_server(apple: &Apple) -> TestServer {
    let issuer = apple.issuer.clone();
    let pem = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).unwrap().serialize_pem();
    start_with(Options {
        configure: Some(Box::new(move |cfg, p| {
            let c = OidcProviderConfig {
                name: "apple".into(),
                issuer,
                client_id: SERVICES_ID.into(),
                client_secret: None,
                scopes: "openid email name".into(),
                apple_team_id: Some("TEAM123456".into()),
                apple_key_id: Some("KEY1234567".into()),
                apple_private_key: Some(pem),
                multi_tenant: false,
                native_client_ids: vec![BUNDLE.into()],
            };
            cfg.oidc.push(c.clone());
            p.oidc.insert(c, &dowze_note_server::http_client());
            p.rights.operator_token = Some("op-secret".into());
        })),
        ..Default::default()
    })
    .await
}

fn hashed(raw: &str) -> String {
    hex::encode(Sha256::digest(raw.as_bytes()))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sign_in_with_apple_native_web_revocation_and_notifications() {
    let apple = apple_mock().await;
    let srv = apple_server(&apple).await;
    let native = |body: Value| srv.http.post(srv.url("/v1/auth/apple/native")).json(&body).send();

    // Natif, première autorisation : nom transmis, relais privé, code échangé.
    let raw = "nonce-brut-de-l-app-0123456789";
    apple.codes.lock().insert("c1".into(), (None, "000111.apple".into()));
    let r = native(json!({ "identity_token": apple.id_token(BUNDLE, "000111.apple", Some(&hashed(raw))), "authorization_code": "c1", "nonce": raw,
        "given_name": "Camille", "family_name": "Durand" })).await.unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["apple"]["private_email"], true);
    assert_eq!(v["user"]["display_name"], "Camille Durand");
    assert_eq!(v["user"]["email"], "abc123@privaterelay.appleid.com");
    let user: uuid::Uuid = v["user"]["user_id"].as_str().unwrap().parse().unwrap();
    let (enc, client, private): (Option<Vec<u8>>, Option<String>, bool) =
        sqlx::query_as("select refresh_token_enc, token_client_id, private_email from federated_identities where provider = 'apple' and subject = '000111.apple'").fetch_one(&srv.st.db).await.unwrap();
    let enc = enc.expect("jeton enregistré");
    assert!(!String::from_utf8_lossy(&enc).contains("rt-000111"), "chiffré");
    assert_eq!((client.as_deref(), private), (Some(BUNDLE), true));

    // Connexions suivantes : nom absent ou différent → nom conservé.
    let r: Value = native(json!({ "identity_token": apple.id_token(BUNDLE, "000111.apple", Some(&hashed("autre"))), "nonce": "autre", "given_name": "X" })).await.unwrap().json().await.unwrap();
    assert_eq!(r["user"]["display_name"], "Camille Durand");
    // Nonce faux, audience fausse, client non déclaré : refus.
    let bad = native(json!({ "identity_token": apple.id_token(BUNDLE, "000111.apple", Some(&hashed(raw))), "nonce": "pas-le-bon" })).await.unwrap();
    assert_eq!(bad.status(), 401);
    let bad = native(json!({ "identity_token": apple.id_token("ch.autre.app", "000111.apple", Some(&hashed(raw))), "nonce": raw })).await.unwrap();
    assert_eq!(bad.status(), 401);
    let bad = native(json!({ "identity_token": apple.id_token(BUNDLE, "000111.apple", Some(&hashed(raw))), "nonce": raw, "client_id": "ch.autre.app" })).await.unwrap();
    assert_eq!(bad.status(), 400);
    // Code d'un autre compte Apple : refusé.
    apple.codes.lock().insert("c2".into(), (None, "999.autre".into()));
    let bad = native(json!({ "identity_token": apple.id_token(BUNDLE, "000111.apple", Some(&hashed(raw))), "nonce": raw, "authorization_code": "c2" })).await.unwrap();
    assert_eq!(bad.status(), 401);

    // Web (`form_post`) : le nom arrive dans `user` à la première autorisation.
    let verifier = "verifier-de-l-application-assez-long-0123456789";
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let start = srv.http.get(srv.url(&format!("/v1/auth/federated/apple/start?client_id=web&redirect_uri=http://127.0.0.1:9/cb&code_challenge={challenge}"))).send().await.unwrap();
    let loc = url::Url::parse(start.headers()["location"].to_str().unwrap()).unwrap();
    let q: HashMap<String, String> = loc.query_pairs().into_owned().collect();
    assert_eq!(q["response_mode"], "form_post");
    apple.codes.lock().insert("w1".into(), (Some(q["nonce"].clone()), "222.web".into()));
    let r = srv
        .http
        .post(srv.url("/v1/auth/federated/apple/callback"))
        .form(&[("code", "w1"), ("state", q["state"].as_str()), ("user", r#"{"name":{"firstName":"Inès","lastName":"Martin"},"email":"abc123@privaterelay.appleid.com"}"#)])
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 303, "{}", r.text().await.unwrap_or_default());
    let (name, client): (String, Option<String>) = sqlx::query_as("select u.display_name, f.token_client_id from federated_identities f join users u on u.user_id = f.user_id where f.subject = '222.web'")
        .fetch_one(&srv.st.db)
        .await
        .unwrap();
    // Même adresse de relais, vérifiée : même compte, nom existant conservé.
    assert_eq!((name.as_str(), client.as_deref()), ("Camille Durand", Some(SERVICES_ID)));

    // Effacement du compte : chaque jeton révoqué chez Apple avec son identifiant client.
    let token = v["tokens"]["access_token"].as_str().unwrap().to_string();
    let r = srv.http.delete(srv.url("/v1/me")).bearer_auth(&token).send().await.unwrap();
    assert_eq!(r.status(), 200);
    srv.clock.advance(31 * 86_400_000);
    dowze_note_server::account::purge_deleted_accounts(&srv.st).await.unwrap();
    let mut revoked = apple.revoked.lock().clone();
    revoked.sort();
    assert_eq!(revoked, vec![
        (BUNDLE.to_string(), "rt-000111.apple".to_string(), BUNDLE.to_string()),
        (SERVICES_ID.to_string(), "rt-222.web".to_string(), SERVICES_ID.to_string()),
    ]);
    let report: Value = sqlx::query_scalar("select detail from privacy_events where user_id = $1 and kind = 'account_erased'").bind(user).fetch_one(&srv.st.db).await.unwrap();
    assert_eq!(report["apple_tokens_revoked"], 2);

    // Notifications serveur à serveur : consentement retiré → identité dissociée.
    let raw2 = "n2";
    let r: Value = native(json!({ "identity_token": apple.id_token(BUNDLE, "333.notif", Some(&hashed(raw2))), "nonce": raw2 })).await.unwrap().json().await.unwrap();
    let u2: uuid::Uuid = r["user"]["user_id"].as_str().unwrap().parse().unwrap();
    let forged = srv.http.post(srv.url("/v1/auth/apple/notifications")).json(&json!({ "payload": "x.y.z" })).send().await.unwrap();
    assert_eq!(forged.status(), 400);
    let ev = |kind: &str| apple.sign(&json!({ "iss": apple.issuer, "aud": BUNDLE, "iat": now_s(), "exp": now_s() + 600, "jti": "j",
        "events": json!({ "type": kind, "sub": "333.notif", "event_time": now_s() * 1000 }).to_string() }));
    let r = srv.http.post(srv.url("/v1/auth/apple/notifications")).json(&json!({ "payload": ev("email-disabled") })).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let disabled: bool = sqlx::query_scalar("select email_disabled from federated_identities where subject = '333.notif'").fetch_one(&srv.st.db).await.unwrap();
    assert!(disabled);
    srv.http.post(srv.url("/v1/auth/apple/notifications")).json(&json!({ "payload": ev("account-delete") })).send().await.unwrap();
    let n: i64 = sqlx::query_scalar("select count(*) from federated_identities where subject = '333.notif'").fetch_one(&srv.st.db).await.unwrap();
    assert_eq!(n, 0);
    let pending: Option<i64> = sqlx::query_scalar("select deletion_requested_at_ms from users where user_id = $1").bind(u2).fetch_one(&srv.st.db).await.unwrap();
    assert!(pending.is_some(), "compte Apple supprimé : suppression programmée");
    srv.stop().await;
}

// ------------------------------------------------------------------------------- e-mails

/// Puits SMTP minimal (RFC 5321, sans TLS) : rend chaque message reçu.
async fn smtp_sink() -> (u16, Arc<Mutex<Vec<String>>>) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    let got: Arc<Mutex<Vec<String>>> = Default::default();
    let g = got.clone();
    tokio::spawn(async move {
        loop {
            let (sock, _) = l.accept().await.unwrap();
            let g = g.clone();
            tokio::spawn(async move {
                let (r, mut w) = sock.into_split();
                let mut r = BufReader::new(r);
                w.write_all(b"220 puits ESMTP\r\n").await.unwrap();
                let mut line = String::new();
                loop {
                    line.clear();
                    if r.read_line(&mut line).await.unwrap() == 0 {
                        return;
                    }
                    let cmd = line.trim_end().to_ascii_uppercase();
                    if cmd.starts_with("EHLO") || cmd.starts_with("HELO") {
                        w.write_all(b"250-puits\r\n250 8BITMIME\r\n").await.unwrap();
                    } else if cmd.starts_with("DATA") {
                        w.write_all(b"354 fin par <CRLF>.<CRLF>\r\n").await.unwrap();
                        let mut data = String::new();
                        loop {
                            line.clear();
                            r.read_line(&mut line).await.unwrap();
                            if line == ".\r\n" {
                                break;
                            }
                            data.push_str(&line);
                        }
                        g.lock().push(data);
                        w.write_all(b"250 OK\r\n").await.unwrap();
                    } else if cmd.starts_with("QUIT") {
                        w.write_all(b"221 au revoir\r\n").await.unwrap();
                        return;
                    } else {
                        w.write_all(b"250 OK\r\n").await.unwrap();
                    }
                }
            });
        }
    });
    (port, got)
}

/// Texte des parties d'un message MIME (base64 et quoted-printable décodés).
fn decoded_parts(raw: &str) -> String {
    let mut out = String::new();
    for part in raw.split("\r\n\r\n").collect::<Vec<_>>().windows(2) {
        let (head, body) = (part[0].to_ascii_lowercase(), part[1]);
        let body = body.split("\r\n--").next().unwrap_or("");
        if head.contains("content-transfer-encoding: base64") {
            out.push_str(&String::from_utf8_lossy(&STANDARD.decode(body.replace("\r\n", "")).unwrap_or_default()));
        } else if head.contains("quoted-printable") {
            let s = body.replace("=\r\n", "");
            let mut bytes = Vec::new();
            let b = s.as_bytes();
            let mut i = 0;
            while i < b.len() {
                if b[i] == b'=' && i + 2 < b.len() {
                    if let Ok(x) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                        bytes.push(x);
                        i += 3;
                        continue;
                    }
                }
                bytes.push(b[i]);
                i += 1;
            }
            out.push_str(&String::from_utf8_lossy(&bytes));
        } else {
            out.push_str(body);
        }
        out.push('\n');
    }
    out
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn smtp_and_http_transports_deliver_rendered_templates() {
    // SMTP : modèle FR rendu, multipart texte + HTML, remis au puits local.
    let (port, got) = smtp_sink().await;
    let smtp = SmtpMailer::new(&format!("smtp://127.0.0.1:{port}"), "Dowze Note <no-reply@dowze-note.test>").unwrap();
    let m = mailer::render("eleve@example.com", "fr", Some("Lou"), &Template::SignIn { link: "https://dowze-note.test/v1/auth/magic-link/callback?token=abc".into() });
    smtp.send(m).await.unwrap();
    let raw = got.lock().pop().expect("message reçu");
    assert!(raw.contains("To: eleve@example.com") && raw.to_ascii_lowercase().contains("multipart/alternative"), "{raw}");
    let text = decoded_parts(&raw);
    assert!(text.contains("Bonjour Lou,") && text.contains("token=abc") && text.contains("Se connecter"), "{text}");

    // Serveur complet branché sur le puits : lien de connexion et suppression programmée,
    // dans la langue du compte.
    let srv = start_with(Options {
        configure: Some(Box::new(move |_cfg, p| {
            p.mailer = Arc::new(SmtpMailer::new(&format!("smtp://127.0.0.1:{port}"), "Dowze Note <no-reply@dowze-note.test>").unwrap());
        })),
        ..Default::default()
    })
    .await;
    let r = srv.http.post(srv.url("/v1/auth/magic-link")).json(&json!({ "email": "nouveau@example.com" })).send().await.unwrap();
    assert_eq!(r.status(), 204);
    let text = decoded_parts(&got.lock().pop().unwrap());
    assert!(text.contains("magic-link/callback?token=") && text.contains("15 minutes"), "{text}");

    // API HTTP (format Resend et Postmark).
    let seen: Arc<Mutex<Vec<(Option<String>, Option<String>, Value)>>> = Default::default();
    let s2 = seen.clone();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let app = Router::new().route("/send", post(move |h: HeaderMap, Json(v): Json<Value>| {
        let s2 = s2.clone();
        async move {
            let hv = |k: &str| h.get(k).and_then(|x| x.to_str().ok()).map(String::from);
            s2.lock().push((hv("authorization"), hv("x-postmark-server-token"), v));
            Json(json!({ "id": "m1" }))
        }
    }));
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let http = HttpMailer::new(dowze_note_server::http_client(), format!("{base}/send"), "tok".into(), "Dowze Note <no-reply@dowze-note.test>".into(), HttpFormat::Resend);
    http.send(mailer::render("a@example.com", "en", None, &Template::ExportReady { link: "https://x/e".into(), days: 7 })).await.unwrap();
    let pm = HttpMailer::new(dowze_note_server::http_client(), format!("{base}/send"), "pm-tok".into(), "Dowze Note <no-reply@dowze-note.test>".into(), HttpFormat::Postmark);
    pm.send(mailer::render("b@example.com", "fr", None, &Template::DeletionCancelled)).await.unwrap();
    let seen = seen.lock().clone();
    assert_eq!(seen[0].0.as_deref(), Some("Bearer tok"));
    assert_eq!((seen[0].2["to"][0].as_str(), seen[0].2["subject"].as_str()), (Some("a@example.com"), Some("Your Dowze Note export is ready")));
    assert!(seen[0].2["text"].as_str().unwrap().contains("7 days") && seen[0].2["html"].as_str().unwrap().contains("https://x/e"));
    assert_eq!(seen[1].1.as_deref(), Some("pm-tok"));
    assert_eq!(seen[1].2["Subject"], "Suppression de votre compte annulée");
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn deletion_emails_follow_the_account_language() {
    let srv = start().await;
    let u = srv.user("compte@example.com").await;
    u.req(Method::PATCH, "/v1/me").json(&json!({ "locale": "en-GB" })).send().await.unwrap();
    let (s, _) = u.status(Method::DELETE, "/v1/me", None).await;
    assert_eq!(s, 200);
    let m = srv.mailer.last_for("compte@example.com").unwrap();
    assert_eq!(m.subject, "Your Dowze Note account is scheduled for deletion");
    assert!(m.body.contains("2026") || m.body.contains("2027"));
    // Reconnexion : annulation, e-mail dédié.
    let _ = srv.user("compte@example.com").await;
    assert_eq!(srv.mailer.last_for("compte@example.com").unwrap().subject, "Account deletion cancelled");
    srv.stop().await;
}

// ------------------------------------------------------------------------------- IA

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ai_answers_can_be_reported_and_moderated() {
    let apple = apple_mock().await;
    let srv = apple_server(&apple).await;
    let u = srv.user("ia@example.com").await;
    let other = srv.user("autre@example.com").await;
    let thread = uuid::Uuid::now_v7();
    sqlx::query("insert into chat_threads (thread_id, user_id, scope, title, created_at_ms, updated_at_ms) values ($1,$2,'library','',0,0)").bind(thread).bind(u.user_id).execute(&srv.st.db).await.unwrap();
    sqlx::query("insert into chat_turns (thread_id, turn_index, role, content, created_at_ms) values ($1,0,'user','{\"blocks\":[{\"type\":\"text\",\"text\":\"Question\"}]}',0), ($1,1,'assistant','{\"blocks\":[{\"type\":\"text\",\"text\":\"Réponse douteuse\"}]}',0)")
        .bind(thread)
        .execute(&srv.st.db)
        .await
        .unwrap();
    let body = json!({ "target": "chat", "thread_id": thread, "turn_index": 1, "reason": "inaccurate", "comment": "Date fausse" });
    let (s, r) = u.status(Method::POST, "/v1/ai/reports", Some(body.clone())).await;
    assert_eq!(s, 201, "{r}");
    let (s, again) = u.status(Method::POST, "/v1/ai/reports", Some(body.clone())).await;
    assert_eq!((s, again["already_reported"].as_bool(), &again["report_id"]), (200, Some(true), &r["report_id"]));
    // Tour de l'utilisateur, fil d'autrui, motif inconnu : refus.
    assert_eq!(u.status(Method::POST, "/v1/ai/reports", Some(json!({ "target": "chat", "thread_id": thread, "turn_index": 0, "reason": "harmful" }))).await.0, 404);
    assert_eq!(other.status(Method::POST, "/v1/ai/reports", Some(body.clone())).await.0, 404);
    assert_eq!(u.status(Method::POST, "/v1/ai/reports", Some(json!({ "target": "chat", "thread_id": thread, "turn_index": 1, "reason": "boring" }))).await.0, 400);
    // Tâche Learn.
    let job = uuid::Uuid::now_v7();
    sqlx::query("insert into jobs (job_id, queue, kind, user_id, state, input, result, run_after_ms, created_at_ms, updated_at_ms) values ($1,'ai','summary',$2,'succeeded','{}','{\"text\":\"Résumé\"}',0,0,0)")
        .bind(job)
        .bind(u.user_id)
        .execute(&srv.st.db)
        .await
        .unwrap();
    assert_eq!(u.status(Method::POST, "/v1/ai/reports", Some(json!({ "target": "job", "job_id": job, "reason": "harmful" }))).await.0, 201);
    // Limite quotidienne.
    for _ in 0..18 {
        sqlx::query("insert into ai_reports (report_id, user_id, target_kind, target_id, reason, created_at_ms) values ($1,$2,'job',$3,'other',$4)")
            .bind(uuid::Uuid::now_v7())
            .bind(u.user_id)
            .bind(uuid::Uuid::now_v7())
            .bind(srv.st.clock.now_ms())
            .execute(&srv.st.db)
            .await
            .unwrap();
    }
    let (s, e) = u.status(Method::POST, "/v1/ai/reports", Some(json!({ "target": "chat", "thread_id": thread, "turn_index": 1, "reason": "harmful", "comment": "x" }))).await;
    assert_eq!(s, 200, "doublon d'abord : {e}");
    sqlx::query("insert into chat_turns (thread_id, turn_index, role, content, created_at_ms) values ($1,2,'assistant','\"Autre\"',0)").bind(thread).execute(&srv.st.db).await.unwrap();
    let (s, e) = u.status(Method::POST, "/v1/ai/reports", Some(json!({ "target": "chat", "thread_id": thread, "turn_index": 2, "reason": "harmful" }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (429, Some("rate_limited")));
    // Modération.
    assert_eq!(srv.http.get(srv.url("/v1/operator/ai/reports")).send().await.unwrap().status(), 401);
    let list: Value = srv.http.get(srv.url("/v1/operator/ai/reports?limit=5")).bearer_auth("op-secret").send().await.unwrap().json().await.unwrap();
    let first = &list["items"][0];
    assert_eq!((first["excerpt"].as_str(), first["comment"].as_str()), (Some("Réponse douteuse"), Some("Date fausse")));
    assert!(list["open_by_reason"]["inaccurate"].as_i64() == Some(1));
    let id = first["report_id"].as_str().unwrap();
    let r = srv.http.patch(srv.url(&format!("/v1/operator/ai/reports/{id}"))).bearer_auth("op-secret").json(&json!({ "state": "reviewed" })).send().await.unwrap();
    assert_eq!(r.status(), 204);
    let mine = u.get("/v1/ai/reports").await;
    assert!(mine["items"].as_array().unwrap().iter().any(|x| x["state"] == "reviewed"));
    srv.stop().await;
}
