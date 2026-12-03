//! Test de charge : N connexions WebSocket qui poussent chacune R ops/s pendant D secondes
//! contre un serveur lancé dans un processus séparé (mesure CPU du seul serveur).
//!
//! ```text
//! cargo build --release --bins
//! target/release/loadtest --sockets 200 --rate 50 --duration 60 --notes 40
//! ```
//!
//! Options : `--url ws://hôte:port` pour viser un serveur déjà lancé (pas de mesure CPU),
//! `--batch N` (ops par `ops.push`, défaut 1), `--server-bin chemin`.
//! Base : `DOWZE_NOTE_TEST_DATABASE_URL` (défaut `postgres://dowze_note@127.0.0.1:55432/postgres`).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::{SinkExt, StreamExt};
use nb_model::prelude::*;
use nb_proto::{Envelope, Message, OpStatus, WireOp};
use serde_json::{json, Value};
use sqlx::Connection;
use tokio_tungstenite::tungstenite::Message as Ws;

struct Args {
    sockets: usize,
    rate: u64,
    duration: u64,
    notes: usize,
    batch: usize,
    url: Option<String>,
    server_bin: String,
}

fn args() -> Args {
    let mut a = Args { sockets: 200, rate: 50, duration: 60, notes: 40, batch: 1, url: None, server_bin: "target/release/dowze-note-server".into() };
    let v: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i + 1 < v.len() {
        let x = &v[i + 1];
        match v[i].as_str() {
            "--sockets" => a.sockets = x.parse().unwrap(),
            "--rate" => a.rate = x.parse().unwrap(),
            "--duration" => a.duration = x.parse().unwrap(),
            "--notes" => a.notes = x.parse().unwrap(),
            "--batch" => a.batch = x.parse().unwrap(),
            "--url" => a.url = Some(x.clone()),
            "--server-bin" => a.server_bin = x.clone(),
            o => panic!("option inconnue {o}"),
        }
        i += 2;
    }
    a
}

fn ps(pid: u32, field: &str) -> String {
    std::process::Command::new("ps").args(["-o", &format!("{field}="), "-p", &pid.to_string()]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

/// Temps CPU cumulé (s) d'un processus d'après `ps -o time` (`[[jj-]hh:]mm:ss[.cc]`).
fn cpu_seconds(pid: u32) -> f64 {
    let t = ps(pid, "time");
    let (days, rest) = t.split_once('-').map(|(d, r)| (d.parse::<f64>().unwrap_or(0.0), r.to_string())).unwrap_or((0.0, t.clone()));
    let parts: Vec<f64> = rest.split(':').map(|p| p.parse().unwrap_or(0.0)).collect();
    let s = parts.iter().fold(0.0, |acc, p| acc * 60.0 + p);
    days * 86_400.0 + s
}

fn self_cpu() -> f64 {
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
    ru.ru_utime.tv_sec as f64 + ru.ru_utime.tv_usec as f64 / 1e6 + ru.ru_stime.tv_sec as f64 + ru.ru_stime.tv_usec as f64 / 1e6
}

struct Stats {
    latencies_us: Vec<u32>,
    accepted: u64,
    rejected: u64,
    delivered: u64,
}

#[allow(clippy::too_many_arguments)]
async fn device_loop(
    url: String,
    token: String,
    device: uuid::Uuid,
    note: uuid::Uuid,
    rate: u64,
    batch: usize,
    stop: Arc<AtomicBool>,
    started: Arc<AtomicU64>,
) -> Stats {
    let (ws, _) = tokio_tungstenite::connect_async(format!("{url}/v1/sync")).await.expect("connexion");
    let (mut tx, mut rx) = ws.split();
    let mut next_id = 0u64;
    let mut send = |m: Message| {
        next_id += 1;
        Ws::Binary(nb_proto::encode(&Envelope { msg_id: next_id, reply_to: None, body: m }).into())
    };
    tx.send(send(Message::Hello { protocol: nb_proto::PROTOCOL_VERSION, access_token: token, device_id: nb_model::ids::Uuid(device.as_u128()), client: "loadtest/1.0.0 (1)".into(), resume_token: None })).await.unwrap();
    let nid = nb_model::ids::Uuid(note.as_u128());
    tx.send(send(Message::NoteOpen { note_id: nid, replica_id: None, known_seq: 0, known_op_count: 0 })).await.unwrap();
    let mut model: Option<Note> = None;
    let mut block = None;
    let mut stats = Stats { latencies_us: Vec::with_capacity(4096), accepted: 0, rejected: 0, delivered: 0 };
    let mut inflight: std::collections::HashMap<u64, Instant> = Default::default();
    let mut batch_id = 0u64;
    let period = Duration::from_micros(1_000_000 * batch as u64 / rate.max(1));
    let mut ticker = tokio::time::interval(period);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut counted = false;
    loop {
        tokio::select! {
            m = rx.next() => {
                let Some(Ok(Ws::Binary(b))) = m else { if m.is_none() { break } else { continue } };
                let e = nb_proto::decode(&b).expect("trame");
                match e.body {
                    Message::NoteOpened { replica_id, .. } => {
                        let mut n = Note::new(NoteHeader::default(), SiteId(replica_id));
                        n.set_time(1);
                        let p = n.append_page();
                        block = Some(n.create_text_block(p, Point::new(0.0, 0.0)));
                        model = Some(n);
                        if !counted {
                            started.fetch_add(1, Ordering::SeqCst);
                            counted = true;
                        }
                    }
                    Message::OpsResult { batch_id, results, .. } => {
                        if let Some(t0) = inflight.remove(&batch_id) {
                            stats.latencies_us.push(t0.elapsed().as_micros() as u32);
                        }
                        for r in results {
                            match r.status {
                                OpStatus::Accepted { .. } | OpStatus::Duplicate { .. } => stats.accepted += 1,
                                OpStatus::Rejected { .. } => stats.rejected += 1,
                            }
                        }
                    }
                    Message::OpsDeliver { delivery_id, to_seq, ops, .. } => {
                        stats.delivered += ops.len() as u64;
                        let _ = tx.send(send(Message::OpsReceived { note_id: nid, delivery_id, up_to_seq: to_seq })).await;
                    }
                    _ => {}
                }
            }
            _ = ticker.tick() => {
                if stop.load(Ordering::Relaxed) {
                    if inflight.is_empty() { break }
                    continue;
                }
                let (Some(n), Some(b)) = (&mut model, block) else { continue };
                for _ in 0..batch {
                    let len = n.state().text(b).map_or(0, |t| t.len());
                    n.insert_text(b, len, "x");
                }
                let ops: Vec<WireOp> = n.take_outgoing(usize::MAX).iter().map(WireOp::from_op).collect();
                batch_id += 1;
                inflight.insert(batch_id, Instant::now());
                if tx.send(send(Message::OpsPush { note_id: nid, batch_id, ops })).await.is_err() { break }
            }
        }
    }
    stats
}

async fn post(http: &reqwest::Client, base: &str, path: &str, token: Option<&str>, body: Value) -> Value {
    let mut r = http.post(format!("{base}{path}")).header("dowze-note-client", "loadtest/1.0.0 (1)").json(&body);
    if let Some(t) = token {
        r = r.bearer_auth(t);
    }
    let r = r.send().await.unwrap();
    let s = r.status();
    let v: Value = r.json().await.unwrap_or(Value::Null);
    assert!(s.is_success(), "{path} → {s} {v}");
    v
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let a = args();
    // Serveur : lancé ici sauf si --url.
    let mut child = None;
    let (base, db_name) = match &a.url {
        Some(u) => (u.replace("ws://", "http://"), None),
        None => {
            let admin = std::env::var("DOWZE_NOTE_TEST_DATABASE_URL").unwrap_or_else(|_| "postgres://dowze_note@127.0.0.1:55432/postgres".into());
            let name = format!("dowze_note_load_{}", uuid::Uuid::new_v4().simple());
            let mut c = sqlx::PgConnection::connect(&admin).await?;
            sqlx::query(&format!("create database {name}")).execute(&mut c).await?;
            let db = format!("{}/{name}", admin.rsplit_once('/').unwrap().0);
            let port = std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
            let dir = std::env::temp_dir().join(&name);
            let ch = std::process::Command::new(&a.server_bin)
                .env("DATABASE_URL", &db)
                .env("DOWZE_NOTE_BIND", format!("127.0.0.1:{port}"))
                .env("DOWZE_NOTE_STORAGE_DIR", dir.join("blobs"))
                .env("DOWZE_NOTE_RATE_LIMIT_PER_MINUTE", "100000000")
                .env("DOWZE_NOTE_DB_MAX_CONNECTIONS", "64")
                .env("RUST_LOG", "warn")
                .stdout(std::process::Stdio::null())
                .spawn()?;
            child = Some(ch);
            (format!("http://127.0.0.1:{port}"), Some((admin, name)))
        }
    };
    let http = reqwest::Client::new();
    for _ in 0..300 {
        if http.get(format!("{base}/healthz")).send().await.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // Comptes : un propriétaire par note, des appareils répartis sur les notes.
    let per_note = a.sockets.div_ceil(a.notes);
    let mut devices = Vec::new();
    for n in 0..a.notes {
        let email = format!("load{n}-{}@example.com", uuid::Uuid::new_v4().simple());
        let r = post(&http, &base, "/v1/auth/register", None, json!({ "email": email, "password": "mot de passe de charge" })).await;
        let token = r["tokens"]["access_token"].as_str().unwrap().to_string();
        let lib: Value = http.get(format!("{base}/v1/library")).header("dowze-note-client", "loadtest/1.0.0 (1)").bearer_auth(&token).send().await?.json().await?;
        let ws = lib["workspaces"][0]["workspace_id"].clone();
        let note = uuid::Uuid::now_v7();
        post(&http, &base, "/v1/library/mutations", Some(&token), json!({ "mutations": [{ "mutation_id": uuid::Uuid::now_v7(), "issued_at_ms": 0, "type": "note.create", "args": { "note_id": note, "workspace_id": ws, "title": "charge" } }] })).await;
        for _ in 0..per_note {
            if devices.len() == a.sockets {
                break;
            }
            let d = post(&http, &base, "/v1/devices", Some(&token), json!({ "name": "charge", "platform": "load", "app_version": "1" })).await;
            devices.push((token.clone(), d["device_id"].as_str().unwrap().parse::<uuid::Uuid>()?, note));
        }
    }
    let ws_url = base.replace("http://", "ws://");
    let stop = Arc::new(AtomicBool::new(false));
    let started = Arc::new(AtomicU64::new(0));
    let mut tasks = Vec::new();
    for (token, device, note) in devices {
        tasks.push(tokio::spawn(device_loop(ws_url.clone(), token, device, note, a.rate, a.batch, stop.clone(), started.clone())));
    }
    while started.load(Ordering::SeqCst) < a.sockets as u64 {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let pid = child.as_ref().map(|c| c.id());
    let cpu0 = pid.map(cpu_seconds).unwrap_or(0.0);
    let self0 = self_cpu();
    let t0 = Instant::now();
    let mut peak_cpu: f64 = 0.0;
    let mut last = (t0, cpu0);
    while t0.elapsed() < Duration::from_secs(a.duration) {
        tokio::time::sleep(Duration::from_secs(5)).await;
        if let Some(p) = pid {
            let c = cpu_seconds(p);
            let pct = (c - last.1) / last.0.elapsed().as_secs_f64() * 100.0;
            peak_cpu = peak_cpu.max(pct);
            last = (Instant::now(), c);
        }
    }
    let wall = t0.elapsed().as_secs_f64();
    let cpu1 = pid.map(cpu_seconds).unwrap_or(0.0);
    let rss_kb: u64 = pid.map(|p| ps(p, "rss").parse().unwrap_or(0)).unwrap_or(0);
    stop.store(true, Ordering::Relaxed);
    let mut lat = Vec::new();
    let (mut acc, mut rej, mut del) = (0, 0, 0);
    for t in tasks {
        let s = t.await?;
        lat.extend(s.latencies_us);
        acc += s.accepted;
        rej += s.rejected;
        del += s.delivered;
    }
    let self_cpu_s = self_cpu() - self0;
    lat.sort_unstable();
    let q = |p: f64| lat.get(((lat.len() as f64 * p) as usize).min(lat.len().saturating_sub(1))).copied().unwrap_or(0) as f64 / 1000.0;
    let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("=== test de charge Dowze Note ===");
    println!("connexions : {}  notes : {}  débit visé : {} ops/s/connexion (lots de {})  durée : {:.1} s", a.sockets, a.notes, a.rate, a.batch, wall);
    println!("ops acceptées : {acc}  ({:.0} ops/s)  refusées : {rej}  ops livrées aux pairs : {del} ({:.0}/s)", acc as f64 / wall, del as f64 / wall);
    println!("latence d'acquittement (ops.push → ops.result) : p50 {:.2} ms  p90 {:.2} ms  p99 {:.2} ms  max {:.2} ms  (n = {})", q(0.5), q(0.9), q(0.99), q(1.0), lat.len());
    if pid.is_some() {
        println!(
            "CPU serveur : {:.0} % d'un cœur en moyenne (pic sur 5 s : {:.0} %), soit {:.1} % de la machine ({} cœurs logiques) ; RSS fin : {} Mio",
            (cpu1 - cpu0) / wall * 100.0,
            peak_cpu,
            (cpu1 - cpu0) / wall * 100.0 / ncpu as f64,
            ncpu,
            rss_kb / 1024
        );
    }
    println!("CPU du générateur de charge : {:.0} % d'un cœur", self_cpu_s / wall * 100.0);
    if let Some(mut c) = child {
        let _ = c.kill();
        let _ = c.wait();
    }
    if let Some((admin, name)) = db_name {
        if let Ok(mut c) = sqlx::PgConnection::connect(&admin).await {
            let _ = sqlx::query(&format!("drop database if exists {name} with (force)")).execute(&mut c).await;
        }
    }
    Ok(())
}
