//! Synchronisation (`nb-sync`, protocole `nb-proto`) : statut, ops en attente, pairs, lecture
//! seule, commandes `Flush` / `OpenNote` / `CloseNote` / `Presence` / `Mutation`, et
//! correspondance `SyncEvent` → note.
//!
//! **Désactivée par défaut** : tant que le réglage `dowzeNote.sync.url` est vide (le serveur
//! n'existe pas encore), rien ne se connecte et le statut est « Désactivée ».
//!
//! Le client `nb_sync::SyncClient` est sans E/S ; le transport est fourni par la coquille
//! ([`SyncTransport`]) : WebSocket natif ([`ws::WsTransport`], fonction `sync-ws`),
//! `nb_sync::web::WebSocketTransport` dans le navigateur, faux transport dans les tests. Le
//! client s'exécute sur le magasin par `StoreAccess::call_store` (fil écrivain en natif).

use std::collections::{BTreeMap, BTreeSet};

use nb_model::ids::Uuid;
use nb_model::op::Op;
use nb_model::sync::OpAck;
use nb_proto::{LibraryMutation, Peer, PresenceState, Role};
use nb_store::store::Store;
use nb_sync::{Output, SyncClient, SyncConfig, SyncEvent};

use crate::store::{LibraryStore, NoteStore, StoreAccess};

/// Réglage : URL du serveur (`wss://…/v1/sync`), vide = désactivée.
pub const URL_KEY: &str = "dowzeNote.sync.url";
/// Réglage : jeton d'accès.
pub const TOKEN_KEY: &str = "dowzeNote.sync.token";
/// Identification du client.
pub const CLIENT_NAME: &str = "dowze-note/0.1";

/// Événement d'un transport.
#[derive(Clone, Debug, PartialEq)]
pub enum TransportEvent {
    Opened,
    Frame(Vec<u8>),
    Closed(Option<String>),
}

/// Transport fourni par la coquille (non bloquant).
pub trait SyncTransport {
    fn connect(&mut self, url: &str);
    fn send(&mut self, frame: Vec<u8>);
    fn close(&mut self);
    /// Événements arrivés depuis le dernier appel.
    fn poll(&mut self) -> Vec<TransportEvent>;
}

/// Commande de l'application (les mêmes que `nb_sync::native::Command`).
#[derive(Clone, Debug)]
pub enum SyncCommand {
    /// Des ops locales ont été écrites : les pousser.
    Flush,
    OpenNote(Uuid),
    CloseNote(Uuid),
    Presence(Uuid, PresenceState),
    Mutation(LibraryMutation),
    /// Corps JSON de `GET /v1/library`, lu par la coquille quand
    /// [`SyncService::library_resync_needed`] est vrai.
    LibrarySnapshot(Vec<u8>),
}

/// Requête HTTP de la synchronisation, exécutée par la coquille avec le jeton de la
/// synchronisation (même file que le calendrier et l'abonnement : `AppCore::take_net_requests`,
/// réponse par `Command::NetResponse`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncHttpRequest {
    pub id: u64,
    pub method: String,
    /// Chemin relatif au serveur (`/v1/…`).
    pub path: String,
    pub body: Option<Vec<u8>>,
    pub content_type: Option<String>,
    /// En-têtes supplémentaires (`Range` des téléchargements par morceaux).
    pub headers: Vec<(String, String)>,
}

/// Objet d'une requête HTTP en vol.
#[derive(Clone, Debug, PartialEq, Eq)]
enum HttpPurpose {
    /// `GET /v1/library` après `library.resync`.
    Library,
    /// `GET /v1/notes/{id}/log?after_seq=` (rattrapage d'un grand écart).
    Log(Uuid),
    /// `POST /v1/assets/prepare`.
    AssetPrepare(AssetHash),
    /// `PUT /v1/assets/{sha}` (envoi direct).
    AssetPut(AssetHash),
    /// `PUT /v1/assets/{sha}/parts/{n}`.
    AssetPart(AssetHash, u32),
    /// `POST /v1/assets/{sha}/complete`.
    AssetComplete(AssetHash),
    /// `GET /v1/assets/{sha}?note_id=&direct=true` (avec `Range` à partir de l'octet donné).
    AssetGet(AssetHash, u64),
    /// `POST /v1/notes/{id}/duplicate` (copie serveur du journal et de l'instantané).
    Duplicate(Uuid),
}

/// Téléversement en cours.
#[derive(Clone, Debug)]
struct Upload {
    note: Uuid,
    size: u64,
    mime: String,
    /// Envoi par parties : taille d'une partie (sinon envoi direct).
    part_size: Option<u64>,
    /// Parties reçues par le serveur (persistées : reprise après coupure ou redémarrage).
    parts_done: BTreeSet<u32>,
    retry_at: i64,
    attempts: u32,
}

/// Téléchargement en cours (morceaux successifs, empreinte vérifiée à la fin).
#[derive(Clone, Debug)]
struct Download {
    note: Uuid,
    size: u64,
    mime: String,
    got: Vec<u8>,
    retry_at: i64,
    attempts: u32,
}

/// Morceau par défaut des transferts d'assets (téléversement par parties, `Range`).
pub const ASSET_CHUNK_BYTES: u64 = 8 << 20;
/// Transferts d'assets simultanés au plus (chacun une requête à la fois).
const ASSET_PARALLEL: usize = 2;
/// Période de recherche des assets à transférer.
const ASSET_SCAN_MS: i64 = 1_000;

use nb_model::ids::AssetHash;

fn upload_key(h: &AssetHash) -> String {
    format!("asset/upload/{h}")
}

/// Type MIME d'un asset sans métadonnées (d'après son en-tête).
fn guess_mime(bytes: &[u8]) -> String {
    if let Some(m) = crate::images::sniff_mime(bytes) {
        return m.into();
    }
    if bytes.starts_with(b"%PDF") {
        return "application/pdf".into();
    }
    if bytes.get(4..8) == Some(b"ftyp") {
        return "audio/mp4".into();
    }
    "application/octet-stream".into()
}

/// Portée d'une erreur de synchronisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ErrScope {
    /// Connexion, protocole.
    Global,
    /// Une note (ouverture, journal, copie).
    Note(Uuid),
    /// Un asset (envoi, téléchargement).
    Asset(nb_model::ids::AssetHash),
    /// Relecture de la bibliothèque.
    Library,
    /// Mutation de bibliothèque refusée.
    Mutation,
}

/// Délai avant de retenter une requête HTTP échouée.
const HTTP_RETRY_MS: i64 = 5_000;

/// Statut affiché.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncStatus {
    /// Aucun serveur configuré.
    Off,
    Connecting,
    Online,
    /// Hors ligne, nouvelle tentative prévue.
    Offline,
    /// Jeton expiré : reconnexion à la mise à jour du jeton.
    AuthExpired,
    /// Client trop ancien : plus de reconnexion.
    Outdated,
}

impl SyncStatus {
    pub fn label(self) -> &'static str {
        match self {
            SyncStatus::Off => "Synchronisation désactivée",
            SyncStatus::Connecting => "Connexion…",
            SyncStatus::Online => "Synchronisé",
            SyncStatus::Offline => "Hors ligne",
            SyncStatus::AuthExpired => "Session expirée",
            SyncStatus::Outdated => "Mise à jour requise",
        }
    }

    /// Clé du catalogue (`nb-i18n`) du libellé.
    pub fn label_key(self) -> &'static str {
        match self {
            SyncStatus::Off => "sync-disabled",
            SyncStatus::Connecting => "sync-connecting",
            SyncStatus::Online => "sync-synced",
            SyncStatus::Offline => "sync-offline",
            SyncStatus::AuthExpired => "sync-session-expired",
            SyncStatus::Outdated => "sync-update-required",
        }
    }

    /// Libellé dans la langue courante (`label` reste l'identifiant stable des coquilles,
    /// utilisé comme attribut de style).
    pub fn label_text(self) -> String {
        crate::i18n::t(self.label_key())
    }
}

/// Pair présent sur une note.
#[derive(Clone, Debug, PartialEq)]
pub struct PeerRecord {
    pub note: String,
    pub replica: u16,
    pub name: String,
    pub color: u32,
    pub can_edit: bool,
}

/// Vue de la synchronisation.
#[derive(Clone, Debug, PartialEq)]
pub struct SyncRecord {
    pub enabled: bool,
    pub status: SyncStatus,
    pub label: String,
    pub url: String,
    /// Ops locales en attente d'envoi (notes ouvertes).
    pub pending_ops: u32,
    pub peers: Vec<PeerRecord>,
    /// Notes passées en lecture seule (identifiants hexadécimaux).
    pub read_only: Vec<String>,
    pub last_error: Option<String>,
}

/// Événement pour une note ouverte (à appliquer par [`apply_event`]).
#[derive(Clone, Debug, PartialEq)]
pub enum NoteEvent {
    RemoteOps { note: Uuid, ops: Vec<Op> },
    Acks { note: Uuid, acks: Vec<OpAck> },
    Transient { note: Uuid, ops: Vec<Op> },
    Revoked { note: Uuid },
    /// Réplica attribué par le serveur (site des ops locales) : une note ouverte sous un autre
    /// site (provisoire) est rouverte depuis le stockage sous ce site, ses ops non envoyées
    /// ayant été réécrites par `nb-sync`.
    Replica { note: Uuid, replica: u16 },
    /// La bibliothèque a changé côté serveur (delta ou relecture).
    LibraryChanged,
    /// Un asset de la note (image, PDF, enregistrement) vient d'arriver : redessiner.
    AssetArrived { note: Uuid, hash: nb_model::ids::AssetHash },
}

/// Message du serveur pour un autre contrôleur que les notes (aiguillé par `AppCore`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerNotice {
    /// `entitlements.changed` → abonnement (`BillingCommand::EntitlementsPushed`).
    Entitlements(String),
    /// `notify` (`calendar_changed` → calendrier ; autres types → coquille, par
    /// `AppCore::take_server_notifications`).
    Notify(String),
}

/// Service de synchronisation (un par profil).
pub struct SyncService {
    url: String,
    token: String,
    client: Option<SyncClient>,
    transport: Option<Box<dyn SyncTransport>>,
    status: SyncStatus,
    open_notes: BTreeSet<Uuid>,
    peers: BTreeMap<Uuid, Vec<Peer>>,
    read_only: BTreeSet<Uuid>,
    /// Erreurs en cours, par portée (la plus récente est affichée) : une réussite de la même
    /// portée (note ouverte, ops reçues, asset transféré…) efface la sienne.
    errors: Vec<(ErrScope, String)>,
    events: Vec<NoteEvent>,
    /// Messages du serveur pour les autres contrôleurs (`take_notices`).
    notices: Vec<ServerNotice>,
    /// Dernier `issued_at_ms` de mutation émis (ordre strict de la file).
    last_issued: i64,
    /// Requêtes HTTP à remettre à la coquille, et requêtes en vol.
    http_out: Vec<SyncHttpRequest>,
    http_inflight: BTreeMap<u64, HttpPurpose>,
    http_next: u64,
    /// Rattrapages REST demandés (note → `after_seq`), envoyés à leur tour.
    log_wanted: BTreeMap<Uuid, u64>,
    http_retry_at: i64,
    uploads: BTreeMap<AssetHash, Upload>,
    downloads: BTreeMap<AssetHash, Download>,
    asset_scan_at: i64,
    /// Taille des morceaux de transfert d'assets.
    chunk: u64,
    /// Notes dont un asset vient d'arriver (vue à redessiner).
    assets_arrived: BTreeSet<Uuid>,
    /// Copies serveur demandées (envoyées quand la source n'a plus d'ops en attente).
    duplicates_wanted: Vec<Uuid>,
}

impl Default for SyncService {
    fn default() -> Self {
        SyncService {
            url: String::new(),
            token: String::new(),
            client: None,
            transport: None,
            status: SyncStatus::Off,
            open_notes: BTreeSet::new(),
            peers: BTreeMap::new(),
            read_only: BTreeSet::new(),
            errors: Vec::new(),
            events: Vec::new(),
            notices: Vec::new(),
            last_issued: 0,
            http_out: Vec::new(),
            http_inflight: BTreeMap::new(),
            http_next: 0,
            log_wanted: BTreeMap::new(),
            http_retry_at: 0,
            uploads: BTreeMap::new(),
            downloads: BTreeMap::new(),
            asset_scan_at: i64::MIN,
            chunk: ASSET_CHUNK_BYTES,
            assets_arrived: BTreeSet::new(),
            duplicates_wanted: Vec::new(),
        }
    }
}

fn text_setting(store: &dyn LibraryStore, key: &str) -> String {
    store.setting(key).ok().flatten().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default()
}

impl SyncService {
    /// Lit les réglages (URL vide = désactivée).
    pub fn load(store: &dyn LibraryStore) -> Self {
        SyncService { url: text_setting(store, URL_KEY).trim().to_owned(), token: text_setting(store, TOKEN_KEY), ..Default::default() }
    }

    pub fn enabled(&self) -> bool {
        !self.url.is_empty()
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn status(&self) -> SyncStatus {
        self.status
    }

    /// Transport de la coquille.
    pub fn set_transport(&mut self, t: Box<dyn SyncTransport>) {
        self.transport = Some(t);
    }

    /// Note passée en lecture seule.
    pub fn is_read_only(&self, note: Uuid) -> bool {
        self.read_only.contains(&note)
    }

    /// Réplica déjà attribué par le serveur à cet appareil pour `note` (site à utiliser pour
    /// éditer), si la synchronisation est active.
    pub fn known_replica(&self, store: &dyn LibraryStore, note: Uuid) -> Option<nb_model::ids::SiteId> {
        if !self.enabled() {
            return None;
        }
        let b = store.setting(&format!("sync/{note}/replica")).ok().flatten()?;
        let r = u16::from_le_bytes(b.as_slice().try_into().ok()?);
        Some(nb_model::ids::SiteId(r))
    }

    /// Change le serveur et le jeton (persistés) ; une URL vide arrête la synchronisation.
    pub fn configure<S: StoreAccess>(&mut self, store: &S, url: &str, token: &str) {
        let url = url.trim().to_owned();
        let _ = store.set_setting(URL_KEY, url.as_bytes());
        let _ = store.set_setting(TOKEN_KEY, token.as_bytes());
        if let Some(t) = self.transport.as_mut() {
            t.close();
        }
        self.client = None;
        self.url = url;
        self.token = token.to_owned();
        self.status = if self.enabled() { SyncStatus::Offline } else { SyncStatus::Off };
        self.errors.clear();
    }

    fn set_error(&mut self, scope: ErrScope, msg: String) {
        self.errors.retain(|(s, _)| *s != scope);
        self.errors.push((scope, msg));
    }

    fn clear_error(&mut self, scope: ErrScope) {
        self.errors.retain(|(s, _)| *s != scope);
    }

    /// Messages du serveur destinés à d'autres contrôleurs (vidés).
    pub fn take_notices(&mut self) -> Vec<ServerNotice> {
        std::mem::take(&mut self.notices)
    }

    /// Erreur affichée : la plus récente encore en cours.
    pub fn last_error(&self) -> Option<String> {
        self.errors.last().map(|(_, m)| m.clone())
    }

    fn ensure_client<S: StoreAccess>(&mut self, store: &S) {
        if self.client.is_some() || !self.enabled() {
            return;
        }
        let device = store.call_store(|s: &mut dyn Store| s.library_state().ok().and_then(|st| st.device_id)).unwrap_or_else(crate::types::new_uuid);
        let mut c = SyncClient::new(SyncConfig::new(device, CLIENT_NAME, self.token.clone()));
        // Première tentative tout de suite.
        c.on_disconnected(0);
        self.client = Some(c);
        let notes: Vec<Uuid> = self.open_notes.iter().copied().collect();
        for n in notes {
            self.run(store, move |c, s| c.open_note(n, s).unwrap_or_default());
        }
    }

    /// Exécute `f` sur le client, sur le magasin, puis traite les sorties.
    fn run<S: StoreAccess>(&mut self, store: &S, f: impl FnOnce(&mut SyncClient, &mut dyn Store) -> Vec<Output> + Send + 'static) {
        let Some(c) = self.client.take() else { return };
        let (c, out) = store.call_store(move |s: &mut dyn Store| {
            let mut c = c;
            let out = f(&mut c, s);
            (c, out)
        });
        self.client = Some(c);
        self.outputs(out);
    }

    fn outputs(&mut self, out: Vec<Output>) {
        for o in out {
            match o {
                Output::Send(b) => {
                    if let Some(t) = self.transport.as_mut() {
                        t.send(b);
                    }
                }
                Output::Close => {
                    if let Some(t) = self.transport.as_mut() {
                        t.close();
                    }
                }
                Output::Event(e) => self.event(e),
            }
        }
    }

    fn event(&mut self, e: SyncEvent) {
        match e {
            SyncEvent::Connected => {
                self.status = SyncStatus::Online;
                self.errors.clear();
            }
            SyncEvent::NoteOpened { note, role, replica } => {
                self.clear_error(ErrScope::Note(note));
                self.events.push(NoteEvent::Replica { note, replica });
                if role == Role::Viewer {
                    self.read_only.insert(note);
                    self.events.push(NoteEvent::Revoked { note });
                }
            }
            SyncEvent::RemoteOps { note, ops } => {
                self.clear_error(ErrScope::Note(note));
                self.events.push(NoteEvent::RemoteOps { note, ops });
            }
            SyncEvent::Acks { note, acks } => {
                if acks.iter().any(|a| matches!(a.status, nb_model::sync::AckStatus::Accepted | nb_model::sync::AckStatus::Duplicate { .. })) {
                    self.clear_error(ErrScope::Note(note));
                }
                self.events.push(NoteEvent::Acks { note, acks });
            }
            SyncEvent::Transient { note, ops } => self.events.push(NoteEvent::Transient { note, ops }),
            SyncEvent::Peers { note, peers } => {
                self.peers.insert(note, peers);
            }
            SyncEvent::PeerLeft { note, replica } => {
                if let Some(v) = self.peers.get_mut(&note) {
                    v.retain(|p| p.replica_id != replica);
                }
            }
            SyncEvent::NoteRevoked { note, .. } => {
                self.read_only.insert(note);
                self.events.push(NoteEvent::Revoked { note });
            }
            SyncEvent::LibraryDelta { .. } => {
                self.clear_error(ErrScope::Library);
                self.clear_error(ErrScope::Mutation);
                self.events.push(NoteEvent::LibraryChanged);
            }
            SyncEvent::LibraryResync => self.events.push(NoteEvent::LibraryChanged),
            SyncEvent::CatchUpViaRest { note, known_seq } => {
                // Rattrapage par `GET /log`, exécuté par la coquille (`take_requests`).
                self.log_wanted.insert(note, known_seq);
            }
            SyncEvent::Resited { note, replica, .. } => self.events.push(NoteEvent::Replica { note, replica }),
            SyncEvent::SnapshotLoaded { note, up_to_seq } => {
                // Ne survient qu'après un rattrapage REST (`apply_log_chunk`), pas encore branché.
                self.set_error(ErrScope::Note(note), format!("{} ({note}, {up_to_seq})", crate::i18n::t("sync-note-reloaded")));
            }
            SyncEvent::MutationRejected { error, .. } => self.set_error(ErrScope::Mutation, format!("{} ({error:?})", crate::i18n::t("sync-change-rejected"))),
            SyncEvent::AuthExpired => self.status = SyncStatus::AuthExpired,
            SyncEvent::ClientOutdated => self.status = SyncStatus::Outdated,
            SyncEvent::Error(m) => self.set_error(ErrScope::Global, m),
            SyncEvent::EntitlementsChanged { json } => self.notices.push(ServerNotice::Entitlements(json)),
            SyncEvent::Notify { json } => self.notices.push(ServerNotice::Notify(json)),
            SyncEvent::NoteError { note, code } => self.set_error(ErrScope::Note(note), format!("{code:?}")),
        }
    }

    /// Commande de l'application.
    pub fn command<S: StoreAccess>(&mut self, store: &S, cmd: SyncCommand, now: i64) {
        match &cmd {
            SyncCommand::OpenNote(n) => {
                self.open_notes.insert(*n);
            }
            SyncCommand::CloseNote(n) => {
                self.open_notes.remove(n);
                self.peers.remove(n);
            }
            _ => {}
        }
        if !self.enabled() {
            return;
        }
        self.ensure_client(store);
        match cmd {
            SyncCommand::Flush => self.run(store, move |c, s| c.flush(now, s).unwrap_or_default()),
            SyncCommand::OpenNote(n) => self.run(store, move |c, s| c.open_note(n, s).unwrap_or_default()),
            SyncCommand::CloseNote(n) => self.run(store, move |c, _| c.close_note(n)),
            SyncCommand::Presence(n, p) => self.run(store, move |c, _| c.set_presence(n, p, now)),
            SyncCommand::Mutation(m) => self.run(store, move |c, s| c.enqueue_mutation(m, now, s).unwrap_or_default()),
            SyncCommand::LibrarySnapshot(json) => self.run(store, move |c, s| c.apply_library_snapshot(&json, now, s).unwrap_or_default()),
        }
    }

    /// Avance : transport (connexion, trames, fermeture), battements, renvois. Renvoie les
    /// événements à appliquer aux notes ouvertes.
    pub fn tick<S: StoreAccess>(&mut self, store: &S, now: i64) -> Vec<NoteEvent> {
        if !self.enabled() {
            self.status = SyncStatus::Off;
            return std::mem::take(&mut self.events);
        }
        self.ensure_client(store);
        let evs = self.transport.as_mut().map(|t| t.poll()).unwrap_or_default();
        for e in evs {
            match e {
                TransportEvent::Opened => self.run(store, move |c, _| c.on_connected(now)),
                TransportEvent::Frame(b) => self.run(store, move |c, s| c.on_frame(&b, now, s).unwrap_or_default()),
                TransportEvent::Closed(why) => {
                    let never_ready = self.status == SyncStatus::Connecting;
                    if let Some(c) = self.client.as_mut() {
                        if never_ready {
                            // Tentative échouée : la prochaine suit le délai croissant.
                            let _ = c.on_connected(now);
                        }
                        c.on_disconnected(now);
                    }
                    if let Some(w) = why {
                        self.set_error(ErrScope::Global, w);
                    }
                    if matches!(self.status, SyncStatus::Online | SyncStatus::Connecting) {
                        self.status = SyncStatus::Offline;
                    }
                }
            }
        }
        // Reconnexion à l'échéance.
        let due = self.client.as_ref().and_then(|c| c.reconnect_at()).is_some_and(|t| t <= now);
        if due && self.transport.is_some() && self.status != SyncStatus::Connecting {
            self.status = SyncStatus::Connecting;
            let url = self.url.clone();
            if let Some(t) = self.transport.as_mut() {
                t.connect(&url);
            }
        }
        self.run(store, move |c, s| c.tick(now, s).unwrap_or_default());
        self.plan_http(now);
        if self.status == SyncStatus::Online {
            self.plan_duplicates(store);
            self.plan_assets(store, now);
        }
        std::mem::take(&mut self.events)
    }

    /// Vue (ops en attente des notes ouvertes).
    pub fn record(&self, store: &dyn LibraryStore) -> SyncRecord {
        let pending: usize = self.open_notes.iter().map(|n| store.pending_ops_count(*n).unwrap_or(0)).sum();
        SyncRecord {
            enabled: self.enabled(),
            status: self.status,
            label: self.status.label_text(),
            url: self.url.clone(),
            pending_ops: pending as u32,
            peers: self
                .peers
                .iter()
                .flat_map(|(n, v)| v.iter().map(move |p| PeerRecord { note: crate::types::id_of(*n), replica: p.replica_id, name: p.display_name.clone(), color: p.color, can_edit: p.role != Role::Viewer }))
                .collect(),
            read_only: self.read_only.iter().map(|n| crate::types::id_of(*n)).collect(),
            last_error: self.last_error(),
        }
    }

    // ------------------------------------------------------------------ HTTP

    fn http(&mut self, purpose: HttpPurpose, method: &str, path: String) {
        self.http_with(purpose, method, path, None, None, Vec::new());
    }

    fn http_with(&mut self, purpose: HttpPurpose, method: &str, path: String, body: Option<Vec<u8>>, content_type: Option<String>, headers: Vec<(String, String)>) {
        self.http_next += 1;
        self.http_inflight.insert(self.http_next, purpose);
        self.http_out.push(SyncHttpRequest { id: self.http_next, method: method.into(), path, body, content_type, headers });
    }

    fn busy(&self, h: &AssetHash) -> bool {
        self.http_inflight.values().any(|p| match p {
            HttpPurpose::AssetPrepare(x) | HttpPurpose::AssetPut(x) | HttpPurpose::AssetPart(x, _) | HttpPurpose::AssetComplete(x) | HttpPurpose::AssetGet(x, _) => x == h,
            _ => false,
        })
    }

    /// Taille des morceaux des transferts d'assets (tests, réseaux lents).
    pub fn set_transfer_chunk(&mut self, bytes: u64) {
        self.chunk = bytes.max(64 << 10);
    }

    /// Assets référencés par la note mais absents du stockage local : à afficher comme espaces
    /// réservés (« chargement… ») jusqu'à leur arrivée.
    pub fn missing_assets<S: StoreAccess>(&self, store: &S, note: Uuid) -> Vec<nb_model::values::AssetMeta> {
        store.call_store(move |s: &mut dyn Store| {
            s.asset_refs(note).unwrap_or_default().into_iter().filter(|m| s.asset_info(&m.hash).ok().flatten().is_none()).collect()
        })
    }

    /// Transferts d'assets : téléversements (assets locaux non envoyés, référencés par une note
    /// déjà connue du serveur) et téléchargements paresseux (assets des notes ouvertes absents du
    /// stockage).
    fn plan_assets<S: StoreAccess>(&mut self, store: &S, now: i64) {
        if now.saturating_sub(self.asset_scan_at) >= ASSET_SCAN_MS {
            self.asset_scan_at = now;
            let open: Vec<Uuid> = self.open_notes.iter().copied().collect();
            let known_up: BTreeSet<AssetHash> = self.uploads.keys().copied().collect();
            let known_down: BTreeSet<AssetHash> = self.downloads.keys().copied().collect();
            let (ups, downs) = store.call_store(move |s: &mut dyn Store| {
                let mut ups = Vec::new();
                for a in s.pending_assets().unwrap_or_default() {
                    if known_up.contains(&a.hash) {
                        continue;
                    }
                    // Une note référente déjà connue du serveur (réplica attribué).
                    let note = s.notes_for_asset(&a.hash).unwrap_or_default().into_iter().find(|n| s.setting(&format!("sync/{n}/replica")).ok().flatten().is_some());
                    if let Some(note) = note {
                        let done: BTreeSet<u32> = s.setting(&upload_key(&a.hash)).ok().flatten().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
                        let mime = if a.mime.is_empty() { s.asset_range(&a.hash, 0, 16).ok().flatten().map(|b| guess_mime(&b)).unwrap_or_default() } else { a.mime.clone() };
                        ups.push((a.hash, Upload { note, size: a.size, mime, part_size: None, parts_done: done, retry_at: 0, attempts: 0 }));
                    }
                }
                let mut downs = Vec::new();
                for n in open {
                    for m in s.asset_refs(n).unwrap_or_default() {
                        if known_down.contains(&m.hash) || s.asset_info(&m.hash).ok().flatten().is_some() {
                            continue;
                        }
                        downs.push((m.hash, Download { note: n, size: m.file_size, mime: m.mime_type.clone(), got: Vec::new(), retry_at: 0, attempts: 0 }));
                    }
                }
                (ups, downs)
            });
            for (h, u) in ups {
                self.uploads.entry(h).or_insert(u);
            }
            for (h, d) in downs {
                self.downloads.entry(h).or_insert(d);
            }
        }
        let mut active = self.http_inflight.values().filter(|p| !matches!(p, HttpPurpose::Library | HttpPurpose::Log(_))).count();
        let ups: Vec<AssetHash> = self.uploads.keys().copied().collect();
        for h in ups {
            if active >= ASSET_PARALLEL {
                return;
            }
            let u = self.uploads[&h].clone();
            if self.busy(&h) || now < u.retry_at {
                continue;
            }
            active += 1;
            match u.part_size {
                None => {
                    let body = serde_json::json!({ "sha512": h.to_string(), "size_bytes": u.size, "mime": u.mime, "note_id": u.note.to_string() });
                    self.http_with(HttpPurpose::AssetPrepare(h), "POST", "/v1/assets/prepare".into(), Some(body.to_string().into_bytes()), Some("application/json".into()), Vec::new());
                }
                Some(ps) => {
                    let total = u.size.div_ceil(ps).max(1) as u32;
                    match (1..=total).find(|n| !u.parts_done.contains(n)) {
                        Some(n) => {
                            let off = (n as u64 - 1) * ps;
                            let len = ps.min(u.size - off);
                            let Some(bytes) = store.call_store(move |s: &mut dyn Store| s.asset_range(&h, off, len).ok().flatten()) else {
                                self.uploads.remove(&h);
                                continue;
                            };
                            self.http_with(HttpPurpose::AssetPart(h, n), "PUT", format!("/v1/assets/{h}/parts/{n}"), Some(bytes), Some("application/octet-stream".into()), Vec::new());
                        }
                        None => {
                            let body = serde_json::json!({ "parts": (1..=total).collect::<Vec<u32>>() });
                            self.http_with(HttpPurpose::AssetComplete(h), "POST", format!("/v1/assets/{h}/complete"), Some(body.to_string().into_bytes()), Some("application/json".into()), Vec::new());
                        }
                    }
                }
            }
        }
        let downs: Vec<AssetHash> = self.downloads.keys().copied().collect();
        for h in downs {
            if active >= ASSET_PARALLEL {
                return;
            }
            let d = self.downloads[&h].clone();
            if self.busy(&h) || now < d.retry_at {
                continue;
            }
            active += 1;
            let off = d.got.len() as u64;
            let headers = if d.size > self.chunk {
                let end = (off + self.chunk).min(d.size) - 1;
                vec![("Range".to_string(), format!("bytes={off}-{end}"))]
            } else {
                Vec::new()
            };
            self.http_with(HttpPurpose::AssetGet(h, off), "GET", format!("/v1/assets/{h}?note_id={}&direct=true", d.note), None, None, headers);
        }
    }

    fn asset_failed(&mut self, h: AssetHash, now: i64, status: u16) {
        let backoff = |a: u32| (1_000i64 << a.min(6)).min(60_000);
        if let Some(u) = self.uploads.get_mut(&h) {
            u.attempts += 1;
            u.retry_at = now + backoff(u.attempts);
        }
        if let Some(d) = self.downloads.get_mut(&h) {
            d.attempts += 1;
            d.retry_at = now + backoff(d.attempts);
        }
        if status != 0 && status != 409 {
            self.set_error(ErrScope::Asset(h), crate::i18n::t_args("sync-request-failed", &[("status", i64::from(status).into())]));
        }
    }

    /// Asset envoyé : état local, nettoyage, renvoi immédiat des ops qui l'attendaient.
    fn upload_done<S: StoreAccess>(&mut self, store: &S, h: AssetHash, now: i64) {
        let Some(u) = self.uploads.remove(&h) else { return };
        self.clear_error(ErrScope::Asset(h));
        store.call_store(move |s: &mut dyn Store| {
            let _ = s.set_asset_upload(&h, nb_store::UploadState::Uploaded);
            let _ = s.delete_setting(&upload_key(&h));
        });
        let note = u.note;
        self.run(store, move |c, s| c.retry_now(note, now, s).unwrap_or_default());
    }

    fn asset_response<S: StoreAccess>(&mut self, store: &S, purpose: HttpPurpose, status: u16, body: Vec<u8>, now: i64) {
        let ok = (200..300).contains(&status);
        match purpose {
            HttpPurpose::AssetPrepare(h) => {
                if !ok {
                    return self.asset_failed(h, now, status);
                }
                let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
                if v["state"] == "present" {
                    return self.upload_done(store, h, now);
                }
                let chunk = self.chunk;
                let Some(u) = self.uploads.get_mut(&h) else { return };
                let server_part = v["upload"]["part_size"].as_u64().unwrap_or(chunk);
                let multipart = v["upload"]["multipart"].as_bool().unwrap_or(false) || u.size > chunk;
                if multipart {
                    u.part_size = Some(server_part.min(chunk).max(1));
                } else {
                    let Some(bytes) = store.call_store(move |s: &mut dyn Store| s.asset(&h).ok().flatten()) else {
                        self.uploads.remove(&h);
                        return;
                    };
                    let mime = u.mime.clone();
                    self.http_with(HttpPurpose::AssetPut(h), "PUT", format!("/v1/assets/{h}"), Some(bytes), Some(mime), Vec::new());
                }
            }
            HttpPurpose::AssetPut(h) | HttpPurpose::AssetComplete(h) => {
                if ok {
                    self.upload_done(store, h, now);
                } else if status == 422 {
                    // Contenu local altéré : abandon (le serveur a recalculé l'empreinte).
                    self.uploads.remove(&h);
                    self.set_error(ErrScope::Asset(h), format!("{} ({h})", crate::i18n::t("sync-asset-rejected")));
                } else {
                    // Parties perdues (expiration) : on repart de zéro.
                    if let Some(u) = self.uploads.get_mut(&h) {
                        if status == 400 {
                            u.parts_done.clear();
                        }
                    }
                    self.asset_failed(h, now, status);
                }
            }
            HttpPurpose::AssetPart(h, n) => {
                if !ok {
                    return self.asset_failed(h, now, status);
                }
                let Some(u) = self.uploads.get_mut(&h) else { return };
                u.parts_done.insert(n);
                u.attempts = 0;
                let done = serde_json::to_vec(&u.parts_done).unwrap_or_default();
                store.call_store(move |s: &mut dyn Store| {
                    let _ = s.set_setting(&upload_key(&h), &done);
                });
            }
            HttpPurpose::Duplicate(note) => {
                if !ok {
                    self.set_error(ErrScope::Note(note), format!("{} ({note})", crate::i18n::t_args("sync-request-failed", &[("status", i64::from(status).into())])));
                    if status == 0 || status >= 500 || status == 409 {
                        self.duplicates_wanted.push(note);
                    }
                } else {
                    self.clear_error(ErrScope::Note(note));
                }
            }
            HttpPurpose::AssetGet(h, off) => {
                if !ok {
                    return self.asset_failed(h, now, status);
                }
                let chunk = self.chunk;
                let Some(d) = self.downloads.get_mut(&h) else { return };
                if d.got.len() as u64 != off {
                    return;
                }
                if status == 200 {
                    // Corps complet (sans `Range`, ou serveur qui l'ignore).
                    d.got = body;
                } else {
                    d.got.extend_from_slice(&body);
                }
                d.attempts = 0;
                let complete = status == 200 || d.size == 0 || d.got.len() as u64 >= d.size;
                let _ = chunk;
                if !complete {
                    return;
                }
                let d = self.downloads.remove(&h).expect("téléchargement");
                if nb_store::sha512(&d.got) != h {
                    // Empreinte fausse : on recommence plus tard.
                    self.set_error(ErrScope::Asset(h), format!("{} ({h})", crate::i18n::t("sync-asset-retry")));
                    self.downloads.insert(h, Download { got: Vec::new(), attempts: d.attempts + 1, retry_at: now + 5_000, ..d });
                    return;
                }
                let mime = if d.mime.is_empty() { guess_mime(&d.got) } else { d.mime.clone() };
                let bytes = d.got;
                store.call_store(move |s: &mut dyn Store| {
                    if let Ok(got) = s.put_asset(&bytes, &mime) {
                        let _ = s.set_asset_upload(&got, nb_store::UploadState::Uploaded);
                    }
                });
                self.clear_error(ErrScope::Asset(h));
                self.assets_arrived.insert(d.note);
                self.events.push(NoteEvent::AssetArrived { note: d.note, hash: h });
            }
            _ => {}
        }
    }

    /// Prépare les requêtes HTTP dues : relecture de la bibliothèque, rattrapages de journal.
    fn plan_http(&mut self, now: i64) {
        if !self.enabled() || now < self.http_retry_at || self.status != SyncStatus::Online {
            return;
        }
        let busy_lib = self.http_inflight.values().any(|p| *p == HttpPurpose::Library);
        if self.library_resync_needed() && !busy_lib {
            self.http(HttpPurpose::Library, "GET", "/v1/library".into());
        }
        let wanted: Vec<(Uuid, u64)> = self.log_wanted.iter().map(|(n, s)| (*n, *s)).collect();
        for (note, after) in wanted {
            if self.http_inflight.values().any(|p| *p == HttpPurpose::Log(note)) {
                continue;
            }
            self.log_wanted.remove(&note);
            self.http(HttpPurpose::Log(note), "GET", format!("/v1/notes/{note}/log?after_seq={after}"));
        }
    }

    /// Requêtes HTTP à exécuter (vidées) : chemin relatif au serveur, jeton de la synchronisation.
    pub fn take_requests(&mut self) -> Vec<SyncHttpRequest> {
        std::mem::take(&mut self.http_out)
    }

    /// Réponse d'une requête de [`SyncService::take_requests`] (`status = 0` : échec réseau).
    /// Les événements qui en découlent (ops reçues…) sortent au `tick` suivant.
    pub fn http_response<S: StoreAccess>(&mut self, store: &S, id: u64, status: u16, body: Vec<u8>, now: i64) {
        let Some(purpose) = self.http_inflight.remove(&id) else { return };
        if !matches!(purpose, HttpPurpose::Library | HttpPurpose::Log(_)) {
            return self.asset_response(store, purpose, status, body, now);
        }
        if !(200..300).contains(&status) {
            self.http_retry_at = now + HTTP_RETRY_MS;
            if let HttpPurpose::Log(note) = purpose {
                let after = self.client.as_ref().map_or(0, |c| c.known_seq(note));
                self.log_wanted.entry(note).or_insert(after);
            }
            let scope = match purpose {
                HttpPurpose::Log(note) => ErrScope::Note(note),
                _ => ErrScope::Library,
            };
            self.set_error(scope, crate::i18n::t_args("sync-request-failed", &[("status", i64::from(status).into())]));
            return;
        }
        match purpose {
            HttpPurpose::Library => {
                self.clear_error(ErrScope::Library);
                self.command(store, SyncCommand::LibrarySnapshot(body), now)
            }
            HttpPurpose::Log(note) => match nb_proto::decode_value::<nb_proto::LogChunk>(&body) {
                Ok(chunk) => {
                    let more = !chunk.ops.is_empty() && chunk.to_seq < chunk.head_seq;
                    let next = chunk.to_seq;
                    self.run(store, move |c, s| c.apply_log_chunk(&chunk, s).unwrap_or_default());
                    if more {
                        self.log_wanted.insert(note, next);
                    }
                }
                Err(e) => self.set_error(ErrScope::Note(note), format!("{} ({e})", crate::i18n::t("sync-log-unreadable"))),
            },
            other => self.asset_response(store, other, status, body, now),
        }
    }

    /// Vrai si la note est connue du serveur (réplica attribué) : elle se copie côté serveur,
    /// avec tout son historique (journal et instantanés, même compactés localement).
    pub fn can_duplicate_on_server(&self, store: &dyn LibraryStore, note: Uuid) -> bool {
        self.known_replica(store, note).is_some()
    }

    /// Copie serveur d'une note (`POST /v1/notes/{id}/duplicate`) : envoyée dès que la source n'a
    /// plus d'ops locales en attente ; la copie arrive par la bibliothèque.
    pub fn duplicate_on_server(&mut self, note: Uuid) {
        if !self.duplicates_wanted.contains(&note) {
            self.duplicates_wanted.push(note);
        }
    }

    fn plan_duplicates<S: StoreAccess>(&mut self, store: &S) {
        let wanted = std::mem::take(&mut self.duplicates_wanted);
        for note in wanted {
            if self.http_inflight.values().any(|p| *p == HttpPurpose::Duplicate(note)) {
                continue;
            }
            let pending = store.call_store(move |s: &mut dyn Store| s.pending_ops(note).map(|v| v.len()).unwrap_or(0));
            if pending > 0 {
                self.duplicates_wanted.push(note);
                continue;
            }
            self.http_with(HttpPurpose::Duplicate(note), "POST", format!("/v1/notes/{note}/duplicate"), Some(b"{}".to_vec()), Some("application/json".into()), Vec::new());
        }
    }

    /// Restaure un dossier mis à la corbeille (`folder.restore`) ; il réapparaît dans la
    /// bibliothèque quand le serveur l'a appliqué (delta).
    pub fn restore_folder<S: StoreAccess>(&mut self, store: &S, folder: Uuid, now: i64) {
        self.last_issued = (self.last_issued + 1).max(now);
        let m = LibraryMutation { mutation_id: crate::types::new_uuid(), issued_at_ms: self.last_issued, kind: nb_proto::MutationKind::FolderRestore { folder_id: folder } };
        self.command(store, SyncCommand::Mutation(m), now);
    }

    /// La bibliothèque doit être relue entièrement : la coquille lit `GET /v1/library` (avec le
    /// jeton) et renvoie le corps par `Command::SyncLibrarySnapshot` (ou
    /// `SyncCommand::LibrarySnapshot`).
    pub fn library_resync_needed(&self) -> bool {
        self.client.as_ref().is_some_and(|c| c.library_resync_needed())
    }

    /// Site **provisoire** d'une session d'édition tant que le serveur n'a pas attribué de
    /// réplica pour la note : pris dans la plage réservée (`SiteId::PROVISIONAL_START…`), jamais
    /// envoyé (réécrit sur le réplica par `nb-sync`), avec un point de départ aléatoire par
    /// appareil et un compteur par session.
    pub fn provisional_site(store: &dyn LibraryStore) -> nb_model::ids::SiteId {
        const KEY: &str = "sync.provisional_next";
        let next = store
            .setting(KEY)
            .ok()
            .flatten()
            .and_then(|b| b.as_slice().try_into().ok().map(u32::from_le_bytes))
            .unwrap_or_else(|| (crate::types::new_uuid().0 as u32) & 0x0fff);
        let _ = store.set_setting(KEY, &next.wrapping_add(1).to_le_bytes());
        nb_model::ids::SiteId::provisional(next)
    }

    /// Mutations de bibliothèque pour une commande locale : différence entre la bibliothèque
    /// avant et après, mise en file (horodatages strictement croissants : ordre conservé).
    pub fn library_changed_locally<S: StoreAccess>(&mut self, store: &S, before: &nb_sync::library::LibrarySnapshot, now: i64) {
        if !self.enabled() {
            return;
        }
        let Ok(after) = store.call_store(|s: &mut dyn Store| nb_sync::library::LibrarySnapshot::read(s)) else { return };
        for kind in nb_sync::library::diff_mutations(before, &after) {
            self.last_issued = (self.last_issued + 1).max(now);
            let m = LibraryMutation { mutation_id: crate::types::new_uuid(), issued_at_ms: self.last_issued, kind };
            self.command(store, SyncCommand::Mutation(m), now);
        }
    }

    /// Bibliothèque locale avant une commande (seulement si la synchronisation est active).
    pub fn library_before<S: StoreAccess>(&self, store: &S) -> Option<nb_sync::library::LibrarySnapshot> {
        if !self.enabled() {
            return None;
        }
        store.call_store(|s: &mut dyn Store| nb_sync::library::LibrarySnapshot::read(s)).ok()
    }
}

/// Applique un événement de synchronisation à une note ouverte (`RemoteOps` → `receive_all`,
/// `Acks` → `on_ack`, `Transient` → `receive`, `Revoked` → lecture seule). Renvoie vrai si la
/// vue doit être redessinée.
pub fn apply_event(ed: &mut crate::EditorController, store: &dyn NoteStore, ev: &NoteEvent) -> bool {
    match ev {
        NoteEvent::RemoteOps { note, ops } if *note == ed.note_id => {
            // Les ops sont déjà écrites par le client : `receive_remote` ne les réécrit pas.
            ed.receive_remote(store, ops.clone());
            true
        }
        NoteEvent::Acks { note, acks } if *note == ed.note_id => {
            for a in acks {
                ed.note.on_ack(a);
            }
            ed.refresh_pages();
            true
        }
        NoteEvent::Transient { note, ops } if *note == ed.note_id => {
            for o in ops {
                ed.note.receive(o.clone());
            }
            true
        }
        NoteEvent::Replica { note, replica } if *note == ed.note_id && ed.note.site().0 != *replica => {
            ed.reopen(store, nb_model::ids::SiteId(*replica));
            true
        }
        NoteEvent::AssetArrived { note, .. } if *note == ed.note_id => {
            ed.touch();
            ed.refresh_pages();
            true
        }
        NoteEvent::Revoked { note } if *note == ed.note_id => {
            ed.read_only = true;
            true
        }
        _ => false,
    }
}

/// Transport WebSocket natif (fil dédié, tokio-tungstenite) : `ws://` (le TLS viendra avec le
/// serveur).
#[cfg(all(feature = "sync-ws", not(target_arch = "wasm32")))]
pub mod ws {
    use super::{SyncTransport, TransportEvent};
    use std::sync::mpsc;

    /// Transport natif.
    #[derive(Default)]
    pub struct WsTransport {
        out: Option<tokio::sync::mpsc::UnboundedSender<Option<Vec<u8>>>>,
        rx: Option<mpsc::Receiver<TransportEvent>>,
    }

    impl SyncTransport for WsTransport {
        fn connect(&mut self, url: &str) {
            self.close();
            let (tx_in, rx_in) = mpsc::channel();
            let (tx_out, mut rx_out) = tokio::sync::mpsc::unbounded_channel::<Option<Vec<u8>>>();
            let url = url.to_owned();
            let spawned = std::thread::Builder::new().name("dowze-note-sync-ws".into()).spawn(move || {
                use futures_util::{SinkExt, StreamExt};
                use tokio_tungstenite::tungstenite::Message;
                let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else {
                    let _ = tx_in.send(TransportEvent::Closed(Some(crate::i18n::t("sync-offline"))));
                    return;
                };
                rt.block_on(async move {
                    let ws = match tokio_tungstenite::connect_async(url.as_str()).await {
                        Ok((ws, _)) => ws,
                        Err(e) => {
                            let _ = tx_in.send(TransportEvent::Closed(Some(format!("connexion : {e}"))));
                            return;
                        }
                    };
                    let _ = tx_in.send(TransportEvent::Opened);
                    let (mut w, mut r) = ws.split();
                    loop {
                        tokio::select! {
                            m = r.next() => match m {
                                Some(Ok(Message::Binary(b))) => { let _ = tx_in.send(TransportEvent::Frame(b.to_vec())); }
                                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                                _ => {}
                            },
                            o = rx_out.recv() => match o {
                                Some(Some(b)) => { if w.send(Message::Binary(b.into())).await.is_err() { break; } }
                                _ => { let _ = w.close().await; break; }
                            },
                        }
                    }
                    let _ = tx_in.send(TransportEvent::Closed(None));
                });
            });
            if spawned.is_ok() {
                self.out = Some(tx_out);
                self.rx = Some(rx_in);
            }
        }

        fn send(&mut self, frame: Vec<u8>) {
            if let Some(o) = &self.out {
                let _ = o.send(Some(frame));
            }
        }

        fn close(&mut self) {
            if let Some(o) = self.out.take() {
                let _ = o.send(None);
            }
        }

        fn poll(&mut self) -> Vec<TransportEvent> {
            self.rx.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Faux transport : enregistre les trames envoyées, rejoue les événements préparés.
    #[derive(Default, Clone)]
    struct Fake(Rc<RefCell<FakeState>>);
    #[derive(Default)]
    struct FakeState {
        connects: Vec<String>,
        sent: Vec<Vec<u8>>,
        incoming: Vec<TransportEvent>,
    }
    impl SyncTransport for Fake {
        fn connect(&mut self, url: &str) {
            self.0.borrow_mut().connects.push(url.into());
        }
        fn send(&mut self, frame: Vec<u8>) {
            self.0.borrow_mut().sent.push(frame);
        }
        fn close(&mut self) {}
        fn poll(&mut self) -> Vec<TransportEvent> {
            std::mem::take(&mut self.0.borrow_mut().incoming)
        }
    }

    fn frame(body: nb_proto::Message) -> Vec<u8> {
        nb_proto::encode(&nb_proto::Envelope { msg_id: 1, reply_to: None, body })
    }

    #[test]
    fn off_by_default_then_status_machine() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let mut s = SyncService::load(&c);
        let fake = Fake::default();
        s.set_transport(Box::new(fake.clone()));
        assert_eq!(s.status(), SyncStatus::Off);
        assert!(s.tick(&c, 0).is_empty());
        assert!(fake.0.borrow().connects.is_empty(), "aucune connexion sans serveur");
        assert!(!s.record(&c).enabled);

        // Serveur configuré : connexion, `hello`, `welcome` → en ligne.
        s.configure(&c, "ws://127.0.0.1:9/v1/sync", "jeton");
        assert_eq!(SyncService::load(&c).url(), "ws://127.0.0.1:9/v1/sync", "réglage persisté");
        let note = crate::types::new_uuid();
        s.command(&c, SyncCommand::OpenNote(note), 0);
        s.tick(&c, 10);
        assert_eq!(fake.0.borrow().connects.len(), 1);
        assert_eq!(s.status(), SyncStatus::Connecting);
        fake.0.borrow_mut().incoming.push(TransportEvent::Opened);
        s.tick(&c, 20);
        let hello = nb_proto::decode(&fake.0.borrow().sent[0]).unwrap();
        assert!(matches!(hello.body, nb_proto::Message::Hello { .. }));
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(nb_proto::Message::Welcome { session_id: Uuid(7), heartbeat_ms: 25_000, max_frame_bytes: 8 << 20, server_time_ms: 20 })));
        s.tick(&c, 30);
        assert_eq!(s.status(), SyncStatus::Online);
        // La note ouverte est rouverte sur le serveur.
        let sent: Vec<_> = fake.0.borrow().sent.iter().map(|b| nb_proto::decode(b).unwrap().body).collect();
        assert!(sent.iter().any(|m| matches!(m, nb_proto::Message::NoteOpen { note_id, .. } if *note_id == note)), "{sent:?}");
        // Accès retiré → lecture seule, appliqué à l'éditeur.
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(nb_proto::Message::NoteRevoked { note_id: note, reason: nb_proto::RevokeReason::AccessRemoved })));
        let evs = s.tick(&c, 40);
        assert_eq!(evs, vec![NoteEvent::Revoked { note }]);
        let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(3));
        ed.note_id = note;
        assert!(apply_event(&mut ed, &c, &evs[0]));
        assert!(ed.read_only);
        assert_eq!(s.record(&c).read_only, vec![crate::types::id_of(note)]);
        // Coupure → hors ligne avec nouvelle tentative.
        fake.0.borrow_mut().incoming.push(TransportEvent::Closed(Some("coupé".into())));
        s.tick(&c, 50);
        assert_eq!(s.status(), SyncStatus::Offline);
        assert_eq!(s.record(&c).last_error.as_deref(), Some("coupé"));
        // Désactivation.
        s.configure(&c, "", "");
        assert_eq!(s.status(), SyncStatus::Off);
    }

    #[test]
    fn rest_catch_up_and_library_resync_go_through_http_requests() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let mut s = SyncService::load(&c);
        let fake = Fake::default();
        s.set_transport(Box::new(fake.clone()));
        s.configure(&c, "ws://127.0.0.1:9/v1/sync", "jeton");
        let note = crate::types::new_uuid();
        s.command(&c, SyncCommand::OpenNote(note), 0);
        s.tick(&c, 10);
        fake.0.borrow_mut().incoming.push(TransportEvent::Opened);
        s.tick(&c, 20);
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(nb_proto::Message::Welcome { session_id: Uuid(7), heartbeat_ms: 25_000, max_frame_bytes: 8 << 20, server_time_ms: 20 })));
        s.tick(&c, 30);
        // Grand écart : le serveur renvoie au rattrapage REST ; la bibliothèque est trop ancienne.
        let err = nb_proto::WireError { code: nb_proto::ErrorCode::CatchUpViaRest, retryable: false, retry_after_ms: None };
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(nb_proto::Message::Error { error: err, note_id: Some(note) })));
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(nb_proto::Message::LibraryResync)));
        s.tick(&c, 40);
        let reqs = s.take_requests();
        let paths: Vec<&str> = reqs.iter().map(|r| r.path.as_str()).collect();
        assert!(paths.contains(&"/v1/library"), "{paths:?}");
        let log = reqs.iter().find(|r| r.path.starts_with(&format!("/v1/notes/{note}/log?after_seq=0"))).expect("rattrapage");
        assert!(s.take_requests().is_empty(), "pas de doublon en vol");
        // Réponses : journal (une page créée par un autre appareil), puis bibliothèque.
        let mut other = nb_model::note::Note::new(Default::default(), nb_model::ids::SiteId(4));
        other.append_page();
        let ops = other.take_outgoing(usize::MAX);
        let chunk = nb_proto::LogChunk {
            note_id: note,
            from_seq: 1,
            to_seq: 1,
            head_seq: 1,
            ops: ops.iter().map(|o| nb_proto::DeliveredOp { server_seq: 1, server_time_ms: 5, op: nb_proto::WireOp::from_op(o) }).collect(),
            snapshot: None,
        };
        s.http_response(&c, log.id, 200, nb_proto::encode_value(&chunk), 50);
        let evs = s.tick(&c, 60);
        assert!(evs.iter().any(|e| matches!(e, NoteEvent::RemoteOps { note: n, .. } if *n == note)), "{evs:?}");
        let lib = reqs.iter().find(|r| r.path == "/v1/library").unwrap();
        // Échec réseau : nouvelle tentative après le délai.
        s.http_response(&c, lib.id, 0, Vec::new(), 70);
        s.tick(&c, 80);
        assert!(s.take_requests().is_empty());
        s.tick(&c, 70 + HTTP_RETRY_MS);
        let again = s.take_requests();
        assert_eq!(again.len(), 1);
        let json = serde_json::json!({ "seq": 9, "workspaces": [], "folders": [], "notes": [] });
        s.http_response(&c, again[0].id, 200, json.to_string().into_bytes(), 90);
        assert!(!s.library_resync_needed());
        assert_eq!(c.call_store(|st: &mut dyn Store| st.library_state().unwrap().sequence_id), 9);
    }

    #[test]
    fn note_errors_clear_when_the_note_recovers() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let mut s = SyncService::load(&c);
        let fake = Fake::default();
        s.set_transport(Box::new(fake.clone()));
        s.configure(&c, "ws://127.0.0.1:9/v1/sync", "jeton");
        let note = crate::types::new_uuid();
        let other = crate::types::new_uuid();
        s.command(&c, SyncCommand::OpenNote(note), 0);
        s.tick(&c, 10);
        fake.0.borrow_mut().incoming.push(TransportEvent::Opened);
        s.tick(&c, 20);
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(nb_proto::Message::Welcome { session_id: Uuid(7), heartbeat_ms: 25_000, max_frame_bytes: 8 << 20, server_time_ms: 20 })));
        s.tick(&c, 30);
        let not_found = |n| nb_proto::Message::Error { error: nb_proto::WireError { code: nb_proto::ErrorCode::NotFound, retryable: false, retry_after_ms: None }, note_id: Some(n) };
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(not_found(other))));
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(not_found(note))));
        s.tick(&c, 40);
        assert_eq!(s.record(&c).last_error.as_deref(), Some("NotFound"));
        // La note se rétablit (création appliquée, ouverture réussie) : son erreur disparaît ; celle
        // d'une autre note reste affichée.
        let opened = nb_proto::Message::NoteOpened { note_id: note, replica_id: 3, role: Role::Owner, head_seq: 0, session_limits: nb_proto::SessionLimits { max_live_editors: 50, max_live_viewers: 200 } };
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(opened)));
        s.tick(&c, 50);
        assert_eq!(s.errors.len(), 1);
        assert!(matches!(s.errors[0].0, ErrScope::Note(n) if n == other));
        let opened = nb_proto::Message::NoteOpened { note_id: other, replica_id: 3, role: Role::Owner, head_seq: 0, session_limits: nb_proto::SessionLimits { max_live_editors: 50, max_live_viewers: 200 } };
        fake.0.borrow_mut().incoming.push(TransportEvent::Frame(frame(opened)));
        s.tick(&c, 60);
        assert_eq!(s.record(&c).last_error, None);
    }

    #[test]
    fn provisional_sites_are_reserved_and_distinct() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let a = SyncService::provisional_site(&c);
        let b = SyncService::provisional_site(&c);
        assert!(a.is_provisional() && b.is_provisional());
        assert_ne!(a, b, "une session par site");
        // Un autre appareil part d'un point aléatoire de la plage.
        let srv2 = crate::store::memory_server();
        let others: std::collections::BTreeSet<u16> = (0..8).map(|_| SyncService::provisional_site(&srv2.client()).0).collect();
        assert!(others.iter().all(|s| nb_model::ids::SiteId(*s).is_provisional()));
    }

    #[test]
    fn pending_ops_counted_from_store() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(3));
        ed.set_title("Synchro");
        ed.flush(&c);
        let mut s = SyncService::load(&c);
        s.command(&c, SyncCommand::OpenNote(ed.note_id), 0);
        assert!(s.record(&c).pending_ops > 0);
    }
}
