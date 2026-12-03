//! Banc d'essai commun : serveur réel sur une base PostgreSQL jetable, clients HTTP et
//! WebSocket.
//!
//! Base : `DOWZE_NOTE_TEST_DATABASE_URL` (défaut `postgres://dowze_note@127.0.0.1:55432/postgres`) ; chaque
//! serveur crée sa propre base `dowze_note_t_<aléa>` et la supprime à l'arrêt.

#![allow(dead_code)]

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use dowze_note_server::config::Config;
use dowze_note_server::mailer::CaptureMailer;
use dowze_note_server::util::ManualClock;
use dowze_note_server::{AppState, Providers};
use futures::{SinkExt, StreamExt};
use nb_proto::{Envelope, Message};
use serde_json::{json, Value};
use sqlx::Connection;
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};
use uuid::Uuid;

pub fn admin_url() -> String {
    std::env::var("DOWZE_NOTE_TEST_DATABASE_URL").unwrap_or_else(|_| "postgres://dowze_note@127.0.0.1:55432/postgres".into())
}

pub struct TestServer {
    pub st: AppState,
    pub addr: SocketAddr,
    pub base: String,
    pub mailer: Arc<CaptureMailer>,
    pub clock: Arc<ManualClock>,
    pub http: reqwest::Client,
    db_name: String,
    shutdown: Option<oneshot::Sender<()>>,
    task: Option<tokio::task::JoinHandle<()>>,
    _dir: TempDir,
}

pub struct TempDir(pub std::path::PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub type Configure = Box<dyn FnOnce(&mut Config, &mut Providers) + Send>;

pub struct Options {
    pub snapshot_every_ops: u64,
    pub configure: Option<Configure>,
}

impl Default for Options {
    fn default() -> Self {
        Options { snapshot_every_ops: 10_000, configure: None }
    }
}

pub async fn start() -> TestServer {
    start_with(Options::default()).await
}

pub async fn start_with(opts: Options) -> TestServer {
    let _ = tracing_subscriber_init();
    let db_name = format!("dowze_note_t_{}", Uuid::new_v4().simple());
    let mut admin = sqlx::PgConnection::connect(&admin_url()).await.expect("PostgreSQL de test (voir README)");
    sqlx::query(&format!("create database {db_name}")).execute(&mut admin).await.unwrap();
    admin.close().await.ok();
    let base_url = admin_url();
    let db_url = format!("{}/{db_name}", base_url.rsplit_once('/').unwrap().0);
    let dir = std::env::temp_dir().join(format!("dowze-note-test-{}", Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let mut cfg = Config::for_tests(&db_url, dir.to_str().unwrap());
    cfg.public_url = format!("http://{addr}");
    cfg.snapshot_every_ops = opts.snapshot_every_ops;
    let http = dowze_note_server::http_client();
    let mut providers = Providers::from_config(&cfg, &http);
    let mailer = Arc::new(CaptureMailer::default());
    let clock = ManualClock::new();
    providers.mailer = mailer.clone();
    providers.clock = clock.clone();
    providers.dns = Arc::new(dowze_note_server::orgs::AcceptAllDns);
    if let Some(f) = opts.configure {
        f(&mut cfg, &mut providers);
    }
    let st = dowze_note_server::build(cfg, providers).await.expect("démarrage du serveur");
    let (tx, rx) = oneshot::channel::<()>();
    let st2 = st.clone();
    let task = tokio::spawn(async move {
        dowze_note_server::serve(st2, listener, async {
            let _ = rx.await;
        })
        .await
        .unwrap();
    });
    let client = reqwest::Client::builder()
        .default_headers({
            let mut h = reqwest::header::HeaderMap::new();
            h.insert("dowze-note-client", "test/1.0.0 (1)".parse().unwrap());
            h
        })
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    TestServer { st, addr, base: format!("http://{addr}"), mailer, clock, http: client, db_name, shutdown: Some(tx), task: Some(task), _dir: TempDir(dir) }
}

fn tracing_subscriber_init() -> Option<()> {
    if std::env::var("DOWZE_NOTE_TEST_LOG").is_ok() {
        dowze_note_server::telemetry::init(None);
    }
    Some(())
}

impl TestServer {
    pub async fn stop(mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        if let Some(t) = self.task.take() {
            let _ = tokio::time::timeout(Duration::from_secs(5), t).await;
        }
        self.st.db.close().await;
        if let Ok(mut admin) = sqlx::PgConnection::connect(&admin_url()).await {
            let _ = sqlx::query(&format!("drop database if exists {} with (force)", self.db_name)).execute(&mut admin).await;
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    /// Crée un compte par lien magique et enregistre un appareil.
    pub async fn user(&self, email: &str) -> TestUser {
        let r = self.http.post(self.url("/v1/auth/magic-link")).json(&json!({ "email": email })).send().await.unwrap();
        assert_eq!(r.status(), 204, "{}", r.text().await.unwrap());
        let mail = self.mailer.last_for(email).expect("e-mail envoyé");
        let link = mail.link.unwrap();
        let token = link.split("token=").nth(1).unwrap().to_string();
        let r: Value = self.http.post(self.url("/v1/auth/magic-link/verify")).json(&json!({ "token": token })).send().await.unwrap().json().await.unwrap();
        let access = r["tokens"]["access_token"].as_str().unwrap().to_string();
        let user_id: Uuid = r["user"]["user_id"].as_str().unwrap().parse().unwrap();
        let mut u = TestUser { user_id, email: email.into(), access, device_id: Uuid::nil(), http: self.http.clone(), base: self.base.clone(), addr: self.addr };
        let d = u.post("/v1/devices", json!({ "name": "test", "platform": "test", "app_version": "1.0.0" })).await;
        u.device_id = d["device_id"].as_str().unwrap().parse().unwrap();
        u
    }

    /// Change le plan d'un utilisateur.
    pub async fn set_plan(&self, user: Uuid, plan: &str) {
        sqlx::query("insert into subscriptions (user_id, plan, source, state, updated_at_ms) values ($1,$2,'test','active',0) on conflict (user_id) do update set plan = $2, state = 'active'")
            .bind(user)
            .bind(plan)
            .execute(&self.st.db)
            .await
            .unwrap();
    }
}

#[derive(Clone)]
pub struct TestUser {
    pub user_id: Uuid,
    pub email: String,
    pub access: String,
    pub device_id: Uuid,
    pub http: reqwest::Client,
    pub base: String,
    pub addr: SocketAddr,
}

impl TestUser {
    pub fn req(&self, m: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let mut r = self.http.request(m, format!("{}{path}", self.base)).bearer_auth(&self.access);
        if !self.device_id.is_nil() {
            r = r.header("dowze-note-device", self.device_id.to_string());
        }
        r
    }

    pub async fn get(&self, path: &str) -> Value {
        let r = self.req(reqwest::Method::GET, path).send().await.unwrap();
        let s = r.status();
        let v = r.json().await.unwrap_or(Value::Null);
        assert!(s.is_success(), "GET {path} → {s} {v}");
        v
    }

    pub async fn status(&self, m: reqwest::Method, path: &str, body: Option<Value>) -> (u16, Value) {
        let mut r = self.req(m, path);
        if let Some(b) = body {
            r = r.json(&b);
        }
        let r = r.send().await.unwrap();
        let s = r.status().as_u16();
        (s, r.json().await.unwrap_or(Value::Null))
    }

    pub async fn post(&self, path: &str, body: Value) -> Value {
        let (s, v) = self.status(reqwest::Method::POST, path, Some(body)).await;
        assert!((200..300).contains(&s), "POST {path} → {s} {v}");
        v
    }

    pub async fn private_workspace(&self) -> Uuid {
        let lib = self.get("/v1/library").await;
        lib["workspaces"].as_array().unwrap().iter().find(|w| w["kind"] == "private").unwrap()["workspace_id"].as_str().unwrap().parse().unwrap()
    }

    /// Crée une note (métadonnées) dans l'espace privé.
    pub async fn create_note(&self, title: &str) -> Uuid {
        let ws = self.private_workspace().await;
        let id = Uuid::now_v7();
        let r = self
            .post(
                "/v1/library/mutations",
                json!({ "mutations": [{ "mutation_id": Uuid::now_v7(), "issued_at_ms": 0, "type": "note.create",
                    "args": { "note_id": id, "workspace_id": ws, "title": title } }] }),
            )
            .await;
        assert_eq!(r["results"][0]["status"], "applied", "{r}");
        id
    }

    pub async fn share(&self, note: Uuid, email: &str, role: &str) {
        let r = self.post(&format!("/v1/notes/{note}/members"), json!({ "invites": [{ "email": email, "role": role }] })).await;
        assert_eq!(r["added"].as_array().unwrap().len(), 1, "{r}");
    }

    pub async fn ws(&self) -> WsClient {
        WsClient::connect(self).await
    }
}

pub struct WsClient {
    pub ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    pub backlog: std::collections::VecDeque<Envelope>,
}

impl WsClient {
    pub async fn connect(u: &TestUser) -> WsClient {
        let (ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/v1/sync", u.addr)).await.unwrap();
        let mut c = WsClient { ws, next_id: 0, backlog: Default::default() };
        c.send(Message::Hello {
            protocol: nb_proto::PROTOCOL_VERSION,
            access_token: u.access.clone(),
            device_id: nb_model::ids::Uuid(u.device_id.as_u128()),
            client: "test/1.0.0 (1)".into(),
            resume_token: None,
        })
        .await;
        match c.recv().await.body {
            Message::Welcome { .. } => c,
            other => panic!("welcome attendu : {other:?}"),
        }
    }

    pub async fn send(&mut self, m: Message) -> u64 {
        self.next_id += 1;
        let e = Envelope { msg_id: self.next_id, reply_to: None, body: m };
        self.ws.send(WsMessage::Binary(nb_proto::encode(&e).into())).await.unwrap();
        self.next_id
    }

    pub async fn recv(&mut self) -> Envelope {
        self.recv_timeout(Duration::from_secs(20)).await.expect("message attendu")
    }

    pub async fn recv_timeout(&mut self, d: Duration) -> Option<Envelope> {
        if let Some(e) = self.backlog.pop_front() {
            return Some(e);
        }
        loop {
            let m = tokio::time::timeout(d, self.ws.next()).await.ok()??.ok()?;
            match m {
                WsMessage::Binary(b) => return Some(nb_proto::decode(&b).expect("trame")),
                WsMessage::Close(_) => return None,
                _ => continue,
            }
        }
    }

    /// Attend un message qui vérifie `f`, en gardant les autres dans le carnet.
    pub async fn wait_for(&mut self, f: impl Fn(&Message) -> bool) -> Envelope {
        let mut skipped = Vec::new();
        let found = loop {
            let e = self.recv().await;
            if f(&e.body) {
                break e;
            }
            skipped.push(e);
        };
        for e in skipped.into_iter().rev() {
            self.backlog.push_front(e);
        }
        found
    }

    pub async fn open(&mut self, note: Uuid, known_seq: u64) -> (u16, nb_proto::Role, u64) {
        self.send(Message::NoteOpen { note_id: nb_model::ids::Uuid(note.as_u128()), replica_id: None, known_seq, known_op_count: 0 }).await;
        let e = self.wait_for(|m| matches!(m, Message::NoteOpened { .. } | Message::Error { .. } | Message::NoteRevoked { .. })).await;
        match e.body {
            Message::NoteOpened { replica_id, role, head_seq, .. } => (replica_id, role, head_seq),
            other => panic!("note.opened attendu : {other:?}"),
        }
    }

    pub async fn close(mut self) {
        let _ = self.ws.close(None).await;
    }
}

pub fn nb(u: Uuid) -> nb_model::ids::Uuid {
    nb_model::ids::Uuid(u.as_u128())
}
