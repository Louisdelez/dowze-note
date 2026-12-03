//! Conformité (phase 7) : export complet, effacement en cascade (stockage objet compris),
//! journal de confidentialité, âge déclaré, comptes gérés par un établissement, rétention,
//! rejeu des effacements après restauration.

mod common;

use common::{start_with, Options, TestServer, TestUser};
use reqwest::Method;
use serde_json::{json, Value};
use uuid::Uuid;

const DAY: i64 = 86_400_000;

async fn server() -> TestServer {
    start_with(Options {
        configure: Some(Box::new(|_cfg, p| {
            p.rights.operator_token = Some("op-secret".into());
        })),
        ..Default::default()
    })
    .await
}

async fn wait_export(u: &TestUser, path: &str) -> Value {
    for _ in 0..200 {
        let s = u.get(path).await;
        if s["state"] == "succeeded" || s["state"] == "failed" {
            return s;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("export trop long");
}

async fn count(srv: &TestServer, table: &str, col: &str, user: Uuid) -> i64 {
    sqlx::query_scalar(&format!("select count(*) from {table} where {col} = $1")).bind(user).fetch_one(&srv.st.db).await.unwrap()
}

/// Données réparties dans les tables de l'utilisateur (IA, calendrier, autocollants…).
async fn seed(srv: &TestServer, user: Uuid, note: Uuid) {
    let now = srv.st.clock.now_ms();
    let db = &srv.st.db;
    let thread = Uuid::now_v7();
    sqlx::query("insert into chat_threads (thread_id, user_id, scope, note_id, title, created_at_ms, updated_at_ms) values ($1,$2,'note',$3,'Révisions',$4,$4)")
        .bind(thread).bind(user).bind(note).bind(now).execute(db).await.unwrap();
    sqlx::query("insert into chat_turns (thread_id, turn_index, role, content, created_at_ms) values ($1,0,'user','{\"text\":\"Bonjour\"}'::jsonb,$2)").bind(thread).bind(now).execute(db).await.unwrap();
    sqlx::query("insert into manual_events (event_id, user_id, title, start_ms, end_ms, created_at_ms, updated_at_ms) values ($1,$2,'Partiel de chimie',$3,$3,$3,$3)")
        .bind(Uuid::now_v7()).bind(user).bind(now).execute(db).await.unwrap();
    sqlx::query("insert into calendar_connections (connection_id, user_id, provider, account_email, refresh_token_enc, created_at_ms) values ($1,$2,'google','eleve@example.com','\\x0102'::bytea,$3)")
        .bind(Uuid::now_v7()).bind(user).bind(now).execute(db).await.unwrap();
    sqlx::query("insert into stickers (sticker_id, user_id, name, sha512, created_at_ms) values ($1,$2,'étoile','00',$3)").bind(Uuid::now_v7()).bind(user).bind(now).execute(db).await.unwrap();
    sqlx::query("insert into study_sessions (session_id, user_id, note_id, mode, state, created_at_ms, updated_at_ms) values ($1,$2,$3,'quiz','done',$4,$4)")
        .bind(Uuid::now_v7()).bind(user).bind(note).bind(now).execute(db).await.unwrap();
}

const USER_TABLES: [&str; 12] =
    ["devices", "sessions", "chat_threads", "manual_events", "calendar_connections", "stickers", "study_sessions", "jobs", "workspace_members", "note_members", "library_log", "usage_counters"];

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn full_export_then_cascade_erasure_and_replay() {
    let srv = server().await;
    let r: Value = srv.http.get(srv.url("/v1/privacy/retention")).send().await.unwrap().json().await.unwrap();
    assert_eq!((r["account_deletion_grace_days"].as_i64(), r["export_link_days"].as_i64(), r["age"]["gallery_from"].as_i64()), (Some(30), Some(7), Some(16)));

    let u = srv.user("export@example.com").await;
    let other = srv.user("collegue@example.com").await;
    let note = u.create_note("Cours de chimie").await;
    seed(&srv, u.user_id, note).await;
    // Un commentaire laissé dans la note d'autrui : conservé, auteur pseudonymisé.
    let theirs = other.create_note("Note partagée").await;
    sqlx::query("insert into comments (note_id, comment_id, thread_id, author_user_id, text, anchor_summary, created_at_ms) values ($1,'1:1','1:1',$2,'Merci !','',0)")
        .bind(theirs).bind(u.user_id).execute(&srv.st.db).await.unwrap();

    // Export : toutes les catégories, sans secrets.
    let job = u.post("/v1/me/export", json!({})).await["job_id"].as_str().unwrap().to_string();
    let s = wait_export(&u, &format!("/v1/me/export/{job}")).await;
    assert_eq!(s["state"], "succeeded", "{s}");
    let zip = srv.http.get(s["url"].as_str().unwrap()).send().await.unwrap().bytes().await.unwrap();
    let mut a = zip::ZipArchive::new(std::io::Cursor::new(zip.to_vec())).unwrap();
    let names: Vec<String> = a.file_names().map(String::from).collect();
    for f in ["profil.json", "ia/discussions.json", "calendrier/evenements-manuels.json", "calendrier/connexions.json", "compte/confidentialite.json", "bibliotheque/commentaires-ailleurs.json", "assets/manifeste.json", "facturation/droits.json"] {
        assert!(names.iter().any(|n| n == f), "{f} absent de {names:?}");
    }
    let read = |a: &mut zip::ZipArchive<std::io::Cursor<Vec<u8>>>, n: &str| -> Value {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut a.by_name(n).unwrap(), &mut s).unwrap();
        serde_json::from_str(&s).unwrap()
    };
    let chats = read(&mut a, "ia/discussions.json");
    assert_eq!(chats[0]["turns"][0]["content"]["text"], "Bonjour");
    let conns = read(&mut a, "calendrier/connexions.json");
    assert!(conns[0].get("refresh_token_enc").is_none(), "jeton exclu : {conns}");
    assert_eq!(read(&mut a, "bibliotheque/commentaires-ailleurs.json")[0]["text"], "Merci !");
    let events = read(&mut a, "compte/confidentialite.json");
    assert!(events.as_array().unwrap().iter().any(|e| e["kind"] == "export_requested"));
    let key = format!("exports/{}/{job}.zip", u.user_id);
    assert!(srv.st.store.size(&key).await.unwrap().is_some());

    // Suppression : délai de grâce, puis cascade complète.
    let (s, d) = u.status(Method::DELETE, "/v1/me", None).await;
    assert_eq!(s, 200, "{d}");
    srv.clock.advance(29 * DAY);
    assert_eq!(dowze_note_server::account::purge_deleted_accounts(&srv.st).await.unwrap(), 0, "encore dans le délai");
    srv.clock.advance(2 * DAY);
    assert_eq!(dowze_note_server::account::purge_deleted_accounts(&srv.st).await.unwrap(), 1);
    for t in USER_TABLES {
        assert_eq!(count(&srv, t, "user_id", u.user_id).await, 0, "{t} non vidée");
    }
    let (email, name, deleted): (String, String, Option<i64>) = sqlx::query_as("select email, display_name, deleted_at_ms from users where user_id = $1").bind(u.user_id).fetch_one(&srv.st.db).await.unwrap();
    assert!(email.ends_with("@invalid") && name.is_empty() && deleted.is_some());
    let (title, head): (String, i64) = sqlx::query_as("select title, head_seq from notes where note_id = $1").bind(note).fetch_one(&srv.st.db).await.unwrap();
    assert_eq!((title.as_str(), head), ("", 0), "note privée vidée tout de suite");
    assert!(srv.st.store.size(&key).await.unwrap().is_none(), "archive d'export supprimée du stockage objet");
    let author: Option<Uuid> = sqlx::query_scalar("select author_user_id from comments where note_id = $1").bind(theirs).fetch_one(&srv.st.db).await.unwrap();
    assert_eq!(author, None);
    let erased: i64 = sqlx::query_scalar("select count(*) from privacy_events where user_id = $1 and kind = 'account_erased'").bind(u.user_id).fetch_one(&srv.st.db).await.unwrap();
    assert_eq!(erased, 1, "journal conservé après l'effacement");
    // Même adresse : nouveau compte, sans rien de l'ancien.
    let again = srv.user("export@example.com").await;
    assert_ne!(again.user_id, u.user_id);

    // Restauration d'une sauvegarde antérieure (simulée) : l'opérateur rejoue les effacements.
    sqlx::query("update users set deleted_at_ms = null, email = 'restaure@example.com', display_name = 'Ancien' where user_id = $1").bind(u.user_id).execute(&srv.st.db).await.unwrap();
    let r = srv.http.post(srv.url("/v1/operator/privacy/replay-deletions")).send().await.unwrap();
    assert_eq!(r.status(), 401);
    let r: Value = srv.http.post(srv.url("/v1/operator/privacy/replay-deletions")).bearer_auth("op-secret").send().await.unwrap().json().await.unwrap();
    assert_eq!(r["replayed"], 1);
    let name: String = sqlx::query_scalar("select display_name from users where user_id = $1").bind(u.user_id).fetch_one(&srv.st.db).await.unwrap();
    assert!(name.is_empty());

    // Rétention : archives d'export expirées supprimées.
    let later = srv.user("archive@example.com").await;
    let job = later.post("/v1/me/export", json!({})).await["job_id"].as_str().unwrap().to_string();
    assert_eq!(wait_export(&later, &format!("/v1/me/export/{job}")).await["state"], "succeeded");
    let key = format!("exports/{}/{job}.zip", later.user_id);
    srv.clock.advance(8 * DAY);
    dowze_note_server::compliance::sweep(&srv.st).await.unwrap();
    assert!(srv.st.store.size(&key).await.unwrap().is_none());
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn age_gate_minors_and_school_managed_accounts() {
    let srv = server().await;
    // Moins de 13 ans, compte personnel : refus et effacement immédiat.
    let kid = srv.user("enfant@example.com").await;
    let (s, e) = kid.status(Method::PUT, "/v1/me/age", Some(json!({ "age": 10 }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("parental_consent_required")), "{e}");
    let deleted: Option<i64> = sqlx::query_scalar("select deleted_at_ms from users where user_id = $1").bind(kid.user_id).fetch_one(&srv.st.db).await.unwrap();
    assert!(deleted.is_some());
    assert_eq!(kid.status(Method::GET, "/v1/me", None).await.0, 401);

    // 15 ans, compte personnel : IA désactivée par défaut (réactivable), galerie fermée.
    let teen = srv.user("ado@example.com").await;
    let note = teen.create_note("Exposé").await;
    let p = teen.req(Method::PUT, "/v1/me/age").json(&json!({ "age": 15 })).send().await.unwrap().json::<Value>().await.unwrap();
    assert_eq!((p["age_band"].as_str(), p["ai_enabled"].as_bool(), p["gallery_allowed"].as_bool()), (Some("minor"), Some(false), Some(false)), "{p}");
    let (s, e) = teen.status(Method::POST, "/v1/gallery", Some(json!({ "note_id": note }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("age_restricted")));
    let (s, _) = teen.status(Method::PATCH, "/v1/me", Some(json!({ "ai_enabled": true }))).await;
    assert_eq!(s, 200, "choix explicite sur un compte personnel");
    // Âge jamais déclaré : la galerie le demande.
    let adult = srv.user("adulte@example.com").await;
    let n2 = adult.create_note("Fiche").await;
    let (s, e) = adult.status(Method::POST, "/v1/gallery", Some(json!({ "note_id": n2 }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("age_declaration_required")));

    // Établissement : élève de 12 ans sur un compte géré.
    let admin = srv.user("direction@ecole.example").await;
    let org: Uuid = admin.post("/v1/orgs", json!({ "name": "Collège" })).await["org_id"].as_str().unwrap().parse().unwrap();
    let pupil = srv.user("eleve@ecole.example").await;
    let personal = srv.user("parent@example.com").await;
    for (u, managed) in [(&pupil, true), (&personal, false)] {
        sqlx::query("insert into org_members (org_id, email, user_id, role, state, invited_at_ms, joined_at_ms) values ($1,$2,$3,'member','active',0,0)")
            .bind(org).bind(&u.email).bind(u.user_id).execute(&srv.st.db).await.unwrap();
        if managed {
            sqlx::query("update users set account_kind = 'managed' where user_id = $1").bind(u.user_id).execute(&srv.st.db).await.unwrap();
        }
    }
    let (s, v) = pupil.status(Method::PUT, "/v1/me/age", Some(json!({ "age": 12 }))).await;
    assert_eq!(s, 200, "compte géré : autorisation de l'établissement {v}");
    assert_eq!((v["account_kind"].as_str(), v["ai_restriction"].as_str()), (Some("managed"), Some("ai_disabled_minor_org")));
    let (s, e) = pupil.status(Method::PATCH, "/v1/me", Some(json!({ "ai_enabled": true }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("ai_disabled_minor_org")));
    // Réglages de l'établissement (administrateur seulement).
    let (s, _) = pupil.status(Method::PUT, &format!("/v1/orgs/{org}/privacy"), Some(json!({ "minor_ai": true }))).await;
    assert_eq!(s, 403);
    let v = admin.req(Method::PUT, &format!("/v1/orgs/{org}/privacy")).json(&json!({ "education": true, "minor_ai": true, "departed_member_retention_days": 30 })).send().await.unwrap().json::<Value>().await.unwrap();
    assert_eq!((v["education"].as_bool(), v["minor_ai"].as_bool(), v["departed_member_retention_days"].as_i64()), (Some(true), Some(true), Some(30)), "{v}");
    assert!(pupil.get("/v1/me/privacy").await["ai_restriction"].is_null());

    // Export et effacement à la demande de l'établissement : comptes gérés seulement.
    let (s, e) = admin.status(Method::POST, &format!("/v1/orgs/{org}/members/{}/export", personal.user_id), Some(json!({}))).await;
    // Membre d'un établissement scolaire : géré lui aussi depuis `education = true`.
    assert_eq!(s, 202, "{e}");
    sqlx::query("update orgs set education = false where org_id = $1").bind(org).execute(&srv.st.db).await.unwrap();
    let (s, e) = admin.status(Method::POST, &format!("/v1/orgs/{org}/members/{}/export", personal.user_id), Some(json!({}))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("not_managed")));
    let job = admin.post(&format!("/v1/orgs/{org}/members/{}/export", pupil.user_id), json!({})).await["job_id"].as_str().unwrap().to_string();
    let s = wait_export(&admin, &format!("/v1/orgs/{org}/privacy/exports/{job}")).await;
    assert_eq!(s["state"], "succeeded", "{s}");
    assert!(srv.mailer.last_for("direction@ecole.example").unwrap().subject.contains("export"), "remis à l'administrateur");
    let r = admin.post(&format!("/v1/orgs/{org}/members/{}/erase", pupil.user_id), json!({})).await;
    assert!(r["deletion_at_ms"].as_i64().is_some());
    assert_eq!(pupil.status(Method::GET, "/v1/me", None).await.0, 401, "sessions révoquées");
    let audit: i64 = sqlx::query_scalar("select count(*) from audit_events where org_id = $1 and type like 'privacy.%'").bind(org).fetch_one(&srv.st.db).await.unwrap();
    assert!(audit >= 3);
    let mine = personal.get("/v1/me/privacy/events").await;
    assert!(mine["items"].as_array().unwrap().iter().any(|e| e["kind"] == "export_requested" && e["actor"] == format!("org:{org}")));
    srv.clock.advance(31 * DAY);
    dowze_note_server::account::purge_deleted_accounts(&srv.st).await.unwrap();
    assert_eq!(count(&srv, "org_members", "user_id", pupil.user_id).await, 0);
    srv.stop().await;
}
