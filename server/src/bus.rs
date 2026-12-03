//! Bus d'événements entre composants et entre instances.
//!
//! * [`Dispatcher`] : distribution locale (connexions WebSocket d'un utilisateur, acteurs de
//!   note, flux SSE de tâches).
//! * [`Bus`] : transport. [`InProcessBus`] (un seul nœud, défaut) appelle directement le
//!   distributeur ; [`RedisBus`] (fonction `redis-bus`) publie sur un canal Redis que chaque
//!   instance écoute, puis distribue localement (ADR-010).

use std::sync::Arc;

use async_trait::async_trait;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, mpsc};
use uuid::Uuid;

/// Événement destiné à un utilisateur (toutes ses connexions).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum UserEvent {
    /// La bibliothèque a avancé jusqu'à `seq`.
    Library {
        /// Séquence.
        seq: u64,
    },
    /// Rechargement complet nécessaire.
    LibraryResync,
    /// Droits changés (JSON de §3).
    Entitlements {
        /// JSON.
        json: String,
    },
    /// Notification.
    Notify {
        /// JSON.
        json: String,
    },
    /// Session révoquée (déconnexion à distance).
    SessionRevoked {
        /// Session.
        session_id: Uuid,
    },
}

/// Événement destiné à l'acteur d'une note.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum NoteEvent {
    /// Les droits d'un utilisateur ont changé (ou de tous si `None`).
    AccessChanged {
        /// Utilisateur.
        user_id: Option<Uuid>,
    },
    /// Note purgée.
    Purged,
    /// Un asset référencé est disponible.
    AssetAvailable {
        /// SHA-512.
        sha512: String,
    },
    /// Le titre a changé par mutation de bibliothèque (op de titre à émettre).
    TitleChanged {
        /// Titre.
        title: String,
    },
}

/// Événement transporté.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum BusEvent {
    /// Pour un utilisateur.
    User {
        /// Utilisateur.
        user_id: Uuid,
        /// Événement.
        event: UserEvent,
    },
    /// Pour une note.
    Note {
        /// Note.
        note_id: Uuid,
        /// Événement.
        event: NoteEvent,
    },
    /// Nouvel événement d'une tâche (relire `job_events`).
    Job {
        /// Tâche.
        job_id: Uuid,
    },
}

type NoteSink = Arc<dyn Fn(Uuid, NoteEvent) + Send + Sync>;

/// Distribution locale.
pub struct Dispatcher {
    users: DashMap<Uuid, Vec<(u64, mpsc::Sender<UserEvent>)>>,
    jobs: broadcast::Sender<Uuid>,
    note_sink: parking_lot::RwLock<Option<NoteSink>>,
}

impl Default for Dispatcher {
    fn default() -> Self {
        Dispatcher { users: DashMap::new(), jobs: broadcast::channel(1024).0, note_sink: parking_lot::RwLock::new(None) }
    }
}

impl Dispatcher {
    /// Abonne une connexion aux événements d'un utilisateur.
    pub fn subscribe_user(&self, user: Uuid, conn: u64, tx: mpsc::Sender<UserEvent>) {
        self.users.entry(user).or_default().push((conn, tx));
    }
    /// Désabonne une connexion.
    pub fn unsubscribe_user(&self, user: Uuid, conn: u64) {
        if let Some(mut v) = self.users.get_mut(&user) {
            v.retain(|(c, _)| *c != conn);
        }
        self.users.remove_if(&user, |_, v| v.is_empty());
    }
    /// Abonnement aux événements de tâches.
    pub fn subscribe_jobs(&self) -> broadcast::Receiver<Uuid> {
        self.jobs.subscribe()
    }
    /// Branche le distributeur des événements de notes (le hub de synchronisation).
    pub fn set_note_sink(&self, f: NoteSink) {
        *self.note_sink.write() = Some(f);
    }
    /// Distribue un événement localement.
    pub fn dispatch(&self, ev: BusEvent) {
        match ev {
            BusEvent::User { user_id, event } => {
                if let Some(v) = self.users.get(&user_id) {
                    for (_, tx) in v.iter() {
                        let _ = tx.try_send(event.clone());
                    }
                }
            }
            BusEvent::Note { note_id, event } => {
                let sink = self.note_sink.read().clone();
                if let Some(f) = sink {
                    f(note_id, event);
                }
            }
            BusEvent::Job { job_id } => {
                let _ = self.jobs.send(job_id);
            }
        }
    }
}

/// Transport du bus.
#[async_trait]
pub trait Bus: Send + Sync + 'static {
    /// Publie un événement (livré à toutes les instances, y compris celle-ci).
    async fn publish(&self, ev: BusEvent);
    /// Distributeur local.
    fn dispatcher(&self) -> &Arc<Dispatcher>;
}

/// Bus d'un seul nœud.
pub struct InProcessBus {
    d: Arc<Dispatcher>,
}

impl InProcessBus {
    /// Nouveau bus.
    pub fn new(d: Arc<Dispatcher>) -> Self {
        InProcessBus { d }
    }
}

#[async_trait]
impl Bus for InProcessBus {
    async fn publish(&self, ev: BusEvent) {
        self.d.dispatch(ev);
    }
    fn dispatcher(&self) -> &Arc<Dispatcher> {
        &self.d
    }
}

/// Bus Redis (pub/sub) pour plusieurs instances.
#[cfg(feature = "redis-bus")]
pub struct RedisBus {
    d: Arc<Dispatcher>,
    conn: tokio::sync::Mutex<redis::aio::MultiplexedConnection>,
}

#[cfg(feature = "redis-bus")]
const REDIS_CHANNEL: &str = "dowze-note:events";

#[cfg(feature = "redis-bus")]
impl RedisBus {
    /// Se connecte et lance l'écoute du canal.
    pub async fn connect(url: &str, d: Arc<Dispatcher>) -> anyhow::Result<Self> {
        let client = redis::Client::open(url)?;
        let conn = client.get_multiplexed_tokio_connection().await?;
        let mut pubsub = client.get_async_pubsub().await?;
        pubsub.subscribe(REDIS_CHANNEL).await?;
        let d2 = d.clone();
        tokio::spawn(async move {
            use futures::StreamExt;
            let mut s = pubsub.on_message();
            while let Some(msg) = s.next().await {
                let Ok(payload) = msg.get_payload::<Vec<u8>>() else { continue };
                match serde_json::from_slice::<BusEvent>(&payload) {
                    Ok(ev) => d2.dispatch(ev),
                    Err(e) => tracing::warn!(error = %e, "événement Redis illisible"),
                }
            }
            tracing::error!("abonnement Redis terminé");
        });
        Ok(RedisBus { d, conn: tokio::sync::Mutex::new(conn) })
    }
}

#[cfg(feature = "redis-bus")]
#[async_trait]
impl Bus for RedisBus {
    async fn publish(&self, ev: BusEvent) {
        let payload = match serde_json::to_vec(&ev) {
            Ok(p) => p,
            Err(_) => return,
        };
        let mut c = self.conn.lock().await;
        let r: redis::RedisResult<i64> = redis::cmd("PUBLISH").arg(REDIS_CHANNEL).arg(payload).query_async(&mut *c).await;
        if let Err(e) = r {
            tracing::warn!(error = %e, "publication Redis impossible : distribution locale seulement");
            self.d.dispatch(ev);
        }
    }
    fn dispatcher(&self) -> &Arc<Dispatcher> {
        &self.d
    }
}
