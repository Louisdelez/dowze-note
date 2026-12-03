//! Banc de bout en bout : lance le binaire `dowze-note-server` sur une base PostgreSQL jetable et
//! fournit des comptes et des connexions brutes pour les injections.
//!
//! Binaire : `DOWZE_NOTE_SERVER_BIN` (défaut `../target/debug/dowze-note-server`, à construire avant).
//! Base : `DOWZE_NOTE_TEST_DATABASE_URL` (défaut `postgres://dowze_note@127.0.0.1:55432/postgres`).

use std::net::SocketAddr;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use nb_proto::{Envelope, Message};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::Message as Ws;
use uuid::Uuid;

/// URL d'administration PostgreSQL.
pub fn admin_url() -> String {
    std::env::var("DOWZE_NOTE_TEST_DATABASE_URL").unwrap_or_else(|_| "postgres://dowze_note@127.0.0.1:55432/postgres".into())
}

async fn pg(url: &str) -> tokio_postgres::Client {
    let (c, conn) = tokio_postgres::connect(url, tokio_postgres::NoTls).await.expect("PostgreSQL de test");
    tokio::spawn(async move {
        let _ = conn.await;
    });
    c
}

/// Serveur lancé dans un processus.
pub struct Server {
    child: Child,
    /// Adresse.
    pub addr: SocketAddr,
    /// URL de base.
    pub base: String,
    /// Client HTTP.
    pub http: reqwest::Client,
    /// Base de la note.
    pub db: tokio_postgres::Client,
    db_name: String,
    dir: std::path::PathBuf,
}

impl Server {
    /// Lance un serveur ; `env` complète la configuration.
    pub async fn start(env: &[(&str, &str)]) -> Server {
        let db_name = format!("dowze_note_it_{}", Uuid::new_v4().simple());
        pg(&admin_url()).await.batch_execute(&format!("create database {db_name}")).await.unwrap();
        let db_url = format!("{}/{db_name}", admin_url().rsplit_once('/').unwrap().0);
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
        let dir = std::env::temp_dir().join(format!("dowze-note-it-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = std::env::var("DOWZE_NOTE_SERVER_BIN").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../target/debug/dowze-note-server").into());
        let log = std::fs::File::create(dir.join("server.log")).unwrap();
        let mut cmd = Command::new(&bin);
        cmd.env("DATABASE_URL", &db_url)
            .env("DOWZE_NOTE_BIND", addr.to_string())
            .env("DOWZE_NOTE_PUBLIC_URL", format!("http://{addr}"))
            .env("DOWZE_NOTE_STORAGE_DIR", dir.join("blobs"))
            .env("DOWZE_NOTE_FAKE_BILLING", "1")
            .env("DOWZE_NOTE_RATE_LIMIT_PER_MINUTE", "1000000")
            .env("DOWZE_NOTE_SIGNING_SECRET", "it-secret")
            .env("RUST_LOG", "info,sqlx=warn")
            .stdout(Stdio::from(log.try_clone().unwrap()))
            .stderr(Stdio::from(log));
        for (k, v) in env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().unwrap_or_else(|e| panic!("lancement de {bin} impossible ({e}) : construire d'abord `cargo build` dans server/"));
        let http = reqwest::Client::builder()
            .default_headers({
                let mut h = reqwest::header::HeaderMap::new();
                h.insert("dowze-note-client", "it/1.0.0 (1)".parse().unwrap());
                h
            })
            .build()
            .unwrap();
        let base = format!("http://{addr}");
        for _ in 0..300 {
            if http.get(format!("{base}/healthz")).send().await.is_ok_and(|r| r.status().is_success()) {
                return Server { child, addr, base, http, db: pg(&db_url).await, db_name, dir };
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let _ = child.kill();
        let _ = child.wait();
        panic!("le serveur ne répond pas ; journal : {}", std::fs::read_to_string(dir.join("server.log")).unwrap_or_default());
    }

    /// Crée un compte (mot de passe) et un appareil.
    pub async fn user(&self, email: &str) -> User {
        let r: Value = self
            .http
            .post(format!("{}/v1/auth/register", self.base))
            .json(&json!({ "email": email, "password": "mot-de-passe-de-test", "display_name": email }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        let mut u = User {
            user_id: r["user"]["user_id"].as_str().unwrap().parse().unwrap(),
            access: r["tokens"]["access_token"].as_str().unwrap().into(),
            device_id: Uuid::nil(),
            http: self.http.clone(),
            base: self.base.clone(),
            addr: self.addr,
        };
        let d = u.post("/v1/devices", json!({ "name": "it", "platform": "it", "app_version": "1.0.0" })).await;
        u.device_id = d["device_id"].as_str().unwrap().parse().unwrap();
        u
    }

    /// Change le plan d'un compte.
    pub async fn set_plan(&self, user: Uuid, plan: &str) {
        self.db
            .execute(
                "insert into subscriptions (user_id, plan, source, state, updated_at_ms) values ($1::text::uuid, $2, 'test', 'active', 0)
                 on conflict (user_id) do update set plan = $2, state = 'active'",
                &[&user.to_string(), &plan],
            )
            .await
            .unwrap();
    }

    /// Requête scalaire entière.
    pub async fn count(&self, sql: &str, note: Uuid) -> i64 {
        self.db.query_one(sql, &[&note.to_string()]).await.unwrap().get(0)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let name = self.db_name.clone();
        let _ = std::process::Command::new("psql")
            .arg(admin_url())
            .arg("-qc")
            .arg(format!("drop database if exists {name} with (force)"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Compte de test.
#[derive(Clone)]
pub struct User {
    /// Identifiant.
    pub user_id: Uuid,
    /// Jeton d'accès.
    pub access: String,
    /// Appareil.
    pub device_id: Uuid,
    http: reqwest::Client,
    base: String,
    /// Adresse du serveur.
    pub addr: SocketAddr,
}

impl User {
    /// Requête authentifiée.
    pub fn req(&self, m: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let mut r = self.http.request(m, format!("{}{path}", self.base)).bearer_auth(&self.access);
        if !self.device_id.is_nil() {
            r = r.header("dowze-note-device", self.device_id.to_string());
        }
        r
    }
    /// GET JSON.
    pub async fn get(&self, path: &str) -> Value {
        let r = self.req(reqwest::Method::GET, path).send().await.unwrap();
        assert!(r.status().is_success(), "GET {path} → {}", r.status());
        r.json().await.unwrap()
    }
    /// POST JSON.
    pub async fn post(&self, path: &str, body: Value) -> Value {
        let r = self.req(reqwest::Method::POST, path).json(&body).send().await.unwrap();
        let s = r.status();
        let v: Value = r.json().await.unwrap_or(Value::Null);
        assert!(s.is_success(), "POST {path} → {s} {v}");
        v
    }
    /// Note créée dans l'espace privé.
    pub async fn create_note(&self, title: &str) -> Uuid {
        let lib = self.get("/v1/library").await;
        let ws = lib["workspaces"].as_array().unwrap().iter().find(|w| w["kind"] == "private").unwrap()["workspace_id"].clone();
        let id = Uuid::now_v7();
        let r = self
            .post("/v1/library/mutations", json!({ "mutations": [{ "mutation_id": Uuid::now_v7(), "issued_at_ms": 0, "type": "note.create", "args": { "note_id": id, "workspace_id": ws, "title": title } }] }))
            .await;
        assert_eq!(r["results"][0]["status"], "applied");
        id
    }
    /// Partage.
    pub async fn share(&self, note: Uuid, email: &str, role: &str) {
        let r = self.post(&format!("/v1/notes/{note}/members"), json!({ "invites": [{ "email": email, "role": role }] })).await;
        assert_eq!(r["added"].as_array().unwrap().len(), 1, "{r}");
    }
    /// Connexion WebSocket brute (injections).
    pub async fn raw(&self) -> RawWs {
        let (ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/v1/sync", self.addr)).await.unwrap();
        let mut c = RawWs { ws, next: 0, backlog: Vec::new() };
        c.send(Message::Hello {
            protocol: nb_proto::PROTOCOL_VERSION,
            access_token: self.access.clone(),
            device_id: nb(self.device_id),
            client: "it/1.0.0 (1)".into(),
            resume_token: None,
        })
        .await;
        c.wait_for(|m| matches!(m, Message::Welcome { .. })).await;
        c
    }
}

/// UUID du modèle.
pub fn nb(u: Uuid) -> nb_model::ids::Uuid {
    nb_model::ids::Uuid(u.as_u128())
}

/// Connexion brute.
pub struct RawWs {
    ws: tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    next: u64,
    backlog: Vec<Envelope>,
}

impl RawWs {
    /// Envoie un message.
    pub async fn send(&mut self, m: Message) {
        self.next += 1;
        let e = Envelope { msg_id: self.next, reply_to: None, body: m };
        self.ws.send(Ws::Binary(nb_proto::encode(&e).into())).await.unwrap();
    }
    /// Attend un message (les autres sont écartés : les livraisons ne sont jamais accusées).
    pub async fn wait_for(&mut self, f: impl Fn(&Message) -> bool) -> Envelope {
        if let Some(i) = self.backlog.iter().position(|e| f(&e.body)) {
            return self.backlog.remove(i);
        }
        loop {
            let m = tokio::time::timeout(Duration::from_secs(20), self.ws.next()).await.expect("délai").expect("fin").expect("ws");
            if let Ws::Binary(b) = m {
                let e = nb_proto::decode(&b).unwrap();
                if f(&e.body) {
                    return e;
                }
            }
        }
    }
    /// Ferme.
    pub async fn close(mut self) {
        let _ = self.ws.close(None).await;
    }
}
