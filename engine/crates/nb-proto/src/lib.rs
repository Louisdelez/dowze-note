//! # nb-proto — protocole de synchronisation Dowze Note (client ↔ serveur)
//!
//! Types de fil partagés par le client (`nb-sync`) et le serveur, d'après
//! `docs/specs/api-serveur.md` §4.3, §5 et §11. Tout passe dans des trames WebSocket
//! **binaires** : un octet de version de protocole suivi d'une [`Envelope`] encodée en postcard
//! (voir [`encode`] / [`decode`]). Les mêmes types servent aux corps binaires REST
//! (`application/vnd.dowze-note.ops`) : [`OpBatch`], [`OpResults`], [`LogChunk`].
//!
//! Les ops voyagent **déjà encodées** ([`WireOp::bytes`], format `nb_model::codec::encode_op`)
//! avec leur identifiant et leur rang en clair : le serveur valide l'ordre et les tailles et
//! stocke les octets sans les réencoder ; il transmet `server_seq` / `server_time_ms` à côté
//! ([`DeliveredOp`]).
//!
//! Compatibilité : postcard n'est pas auto-descriptif. Toute variante s'ajoute **en fin**
//! d'enum, et toute modification incompatible incrémente [`PROTOCOL_VERSION`].

#![warn(missing_docs)]

use nb_model::ids::{EntityId, ItemId, OpId, Uuid};
use nb_model::op::Op;
use serde::{Deserialize, Serialize};

/// Version du protocole (premier octet de chaque trame, champ `hello.protocol`).
///
/// * 1 : version initiale ;
/// * 2 : `LogChunk::snapshot` (instantané quand le début du journal a été supprimé).
pub const PROTOCOL_VERSION: u8 = 2;
/// Intervalle de battement (ms).
pub const HEARTBEAT_MS: u64 = 25_000;
/// Battements manqués avant fermeture.
pub const MISSED_HEARTBEATS: u32 = 3;
/// Taille maximale d'une op encodée.
pub const MAX_OP_BYTES: usize = 1 << 20;
/// Taille maximale d'un lot d'ops.
pub const MAX_BATCH_BYTES: usize = 4 << 20;
/// Livraisons non accusées au plus par note (fenêtre de flux).
pub const DELIVERY_WINDOW: usize = 8;
/// Délai de renvoi d'une livraison non accusée (ms).
pub const REDELIVERY_MS: u64 = 10_000;
/// Écart au-delà duquel le serveur renvoie au rattrapage REST.
pub const CATCH_UP_VIA_REST_OPS: u64 = 5_000;
/// Mutations de bibliothèque au plus par lot.
pub const MAX_MUTATIONS_PER_BATCH: usize = 500;

/// Identifiant de note (UUID v7).
pub type NoteId = Uuid;
/// Réplica (`site` de `.ntb`) ; 0 et 65535 réservés au serveur.
pub type ReplicaId = u16;

/// Op en transit : identifiant et rang en clair, op encodée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireOp {
    /// `(replica_id, counter)`.
    pub id: OpId,
    /// Rang dense par réplica (0 pour une op transitoire).
    pub seq: u32,
    /// Op encodée (`nb_model::codec::encode_op`).
    pub bytes: Vec<u8>,
}

impl WireOp {
    /// Encode une op.
    pub fn from_op(op: &Op) -> Self {
        WireOp { id: op.id, seq: op.seq, bytes: nb_model::codec::encode_op(op) }
    }

    /// Décode l'op et vérifie la cohérence avec l'en-tête.
    pub fn to_op(&self) -> Result<Op, ProtoError> {
        let op = nb_model::codec::decode_op(&self.bytes).map_err(|e| ProtoError::Decode(e.to_string()))?;
        if op.id != self.id || op.seq != self.seq {
            return Err(ProtoError::Decode("en-tête d'op incohérent".into()));
        }
        Ok(op)
    }
}

/// Op livrée par le serveur, avec ses valeurs serveur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveredOp {
    /// Rang serveur (dense par note).
    pub server_seq: u64,
    /// Horodatage serveur (ms).
    pub server_time_ms: i64,
    /// Op.
    pub op: WireOp,
}

impl DeliveredOp {
    /// Op décodée, `server_time` renseigné.
    pub fn to_op(&self) -> Result<Op, ProtoError> {
        let mut op = self.op.to_op()?;
        op.server_time = Some(self.server_time_ms);
        Ok(op)
    }
}

/// Codes d'erreur (`api-serveur.md` §21 et §5.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCode {
    /// Requête invalide.
    InvalidRequest,
    /// Jeton absent ou expiré.
    Unauthenticated,
    /// Identifiants invalides.
    InvalidCredentials,
    /// Rôle insuffisant.
    Forbidden,
    /// Capacité absente du plan.
    CapabilityRequired,
    /// Quota épuisé.
    QuotaExceeded,
    /// Limite de notes.
    NoteLimitReached,
    /// Introuvable.
    NotFound,
    /// Note déjà créée par un autre compte.
    NoteExists,
    /// Donnée périmée.
    Stale,
    /// Relire l'état complet.
    ResyncRequired,
    /// Op trop grosse.
    OpTooLarge,
    /// Op invalide.
    InvalidOp,
    /// Schéma non pris en charge.
    SchemaUnsupported,
    /// Client trop ancien.
    ClientOutdated,
    /// Débit limité.
    RateLimited,
    /// Serveur occupé.
    ServerBusy,
    /// Service indisponible.
    Unavailable,
    /// Trou dans les rangs d'un réplica (`expected_seq`).
    OutOfOrder,
    /// Asset référencé pas encore téléversé.
    AssetPending,
    /// Note en lecture seule.
    NoteReadonly,
    /// Note purgée.
    NotePurged,
    /// Session pleine.
    SessionFull,
    /// Rattrapage trop long : utiliser `GET /log`.
    CatchUpViaRest,
    /// Conflit, réessayer.
    ConflictRetry,
}

impl ErrorCode {
    /// Réessayable par défaut (§5.5 règles 3 et 4).
    pub fn default_retryable(self) -> bool {
        matches!(
            self,
            ErrorCode::OutOfOrder
                | ErrorCode::AssetPending
                | ErrorCode::QuotaExceeded
                | ErrorCode::ServerBusy
                | ErrorCode::Unavailable
                | ErrorCode::RateLimited
                | ErrorCode::ConflictRetry
                | ErrorCode::ResyncRequired
        )
    }
}

/// Erreur réseau ou de rejet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireError {
    /// Code.
    pub code: ErrorCode,
    /// Réessayable.
    pub retryable: bool,
    /// Délai conseillé.
    pub retry_after_ms: Option<u64>,
}

/// Résultat d'une op poussée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpStatus {
    /// Acceptée.
    Accepted {
        /// Rang serveur.
        server_seq: u64,
        /// Horodatage serveur.
        server_time_ms: i64,
    },
    /// Déjà connue : succès, valeurs d'origine.
    Duplicate {
        /// Rang serveur d'origine.
        server_seq: u64,
        /// Horodatage serveur d'origine.
        server_time_ms: i64,
    },
    /// Refusée.
    Rejected {
        /// Erreur.
        error: WireError,
        /// Pour `out_of_order` : rang attendu pour ce réplica.
        expected_seq: Option<u32>,
    },
}

/// Résultat par op (`OpResult`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpResult {
    /// Op.
    pub op_id: OpId,
    /// Statut.
    pub status: OpStatus,
}

/// Rôle sur une note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    /// Lecture.
    Viewer,
    /// Édition.
    Editor,
    /// Propriétaire.
    Owner,
}

/// Limites de session collaborative.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionLimits {
    /// Éditeurs en direct au plus.
    pub max_live_editors: u32,
    /// Lecteurs en direct au plus.
    pub max_live_viewers: u32,
}

/// Motif de `goodbye`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoodbyeReason {
    /// Jeton expiré.
    AuthExpired,
    /// Client trop ancien.
    ClientOutdated,
    /// Arrêt progressif : se reconnecter avec `resume_token`.
    Draining,
    /// Remplacé par une autre connexion de l'appareil.
    Replaced,
    /// Erreur de protocole.
    ProtocolError,
}

/// Motif de `note.revoked`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevokeReason {
    /// Accès retiré.
    AccessRemoved,
    /// Note purgée.
    NotePurged,
    /// Session pleine.
    SessionFull,
}

/// Type de dossier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FolderKind {
    /// Dossier.
    Folder,
    /// Séparateur de groupe.
    Section,
}

/// Mutation de bibliothèque (§4.3), avec ses arguments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MutationKind {
    /// `folder.create`.
    FolderCreate {
        /// Dossier.
        folder_id: Uuid,
        /// Espace.
        workspace_id: Uuid,
        /// Parent.
        parent_id: Option<Uuid>,
        /// Titre.
        title: String,
        /// Couleur `#rrggbb`.
        color: Option<String>,
        /// Émoji.
        emoji: Option<String>,
        /// Verrouillé.
        locked: bool,
        /// Clé d'ordre fractionnaire.
        sort_key: String,
        /// Type.
        kind: FolderKind,
    },
    /// `folder.update`.
    FolderUpdate {
        /// Dossier.
        folder_id: Uuid,
        /// Titre.
        title: Option<String>,
        /// Couleur.
        color: Option<Option<String>>,
        /// Émoji.
        emoji: Option<Option<String>>,
        /// Verrou.
        locked: Option<bool>,
    },
    /// `folder.move`.
    FolderMove {
        /// Dossier.
        folder_id: Uuid,
        /// Nouveau parent.
        parent_id: Option<Uuid>,
        /// Clé d'ordre.
        sort_key: String,
    },
    /// `folder.delete` (contenu à la corbeille).
    FolderDelete {
        /// Dossier.
        folder_id: Uuid,
    },
    /// `note.create` (métadonnées ; le contenu passe par les ops).
    NoteCreate {
        /// Note.
        note_id: Uuid,
        /// Espace.
        workspace_id: Uuid,
        /// Dossier.
        folder_id: Option<Uuid>,
        /// Titre.
        title: String,
        /// Création.
        created_at_ms: i64,
    },
    /// `note.rename`.
    NoteRename {
        /// Note.
        note_id: Uuid,
        /// Titre.
        title: String,
    },
    /// `note.move`.
    NoteMove {
        /// Note.
        note_id: Uuid,
        /// Espace.
        workspace_id: Uuid,
        /// Dossier.
        folder_id: Option<Uuid>,
    },
    /// `note.favorite`.
    NoteFavorite {
        /// Note.
        note_id: Uuid,
        /// Favori.
        favorite: bool,
    },
    /// `note.opened`.
    NoteOpened {
        /// Note.
        note_id: Uuid,
        /// Instant.
        at_ms: i64,
    },
    /// `note.trash`.
    NoteTrash {
        /// Note.
        note_id: Uuid,
    },
    /// `note.restore`.
    NoteRestore {
        /// Note.
        note_id: Uuid,
    },
    /// `note.purge`.
    NotePurge {
        /// Note.
        note_id: Uuid,
    },
    /// `trash.empty`.
    TrashEmpty,
    /// `folder.restore` (extension Dowze Note, ajoutée en fin d'enum) : le dossier mis à la corbeille
    /// par `folder.delete` revient, avec ses sous-dossiers et les notes qui y ont été envoyées en
    /// même temps ; il retourne à la racine si son parent n'existe plus.
    FolderRestore {
        /// Dossier.
        folder_id: Uuid,
    },
}

impl MutationKind {
    /// Nom stable (`note.move`…), utilisé comme type dans la file locale.
    pub fn name(&self) -> &'static str {
        match self {
            MutationKind::FolderCreate { .. } => "folder.create",
            MutationKind::FolderUpdate { .. } => "folder.update",
            MutationKind::FolderMove { .. } => "folder.move",
            MutationKind::FolderDelete { .. } => "folder.delete",
            MutationKind::NoteCreate { .. } => "note.create",
            MutationKind::NoteRename { .. } => "note.rename",
            MutationKind::NoteMove { .. } => "note.move",
            MutationKind::NoteFavorite { .. } => "note.favorite",
            MutationKind::NoteOpened { .. } => "note.opened",
            MutationKind::NoteTrash { .. } => "note.trash",
            MutationKind::NoteRestore { .. } => "note.restore",
            MutationKind::NotePurge { .. } => "note.purge",
            MutationKind::TrashEmpty => "trash.empty",
            MutationKind::FolderRestore { .. } => "folder.restore",
        }
    }
}

/// Mutation identifiée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LibraryMutation {
    /// Clé d'idempotence.
    pub mutation_id: Uuid,
    /// Émission (ms) : arbitre LWW avec l'utilisateur.
    pub issued_at_ms: i64,
    /// Mutation.
    pub kind: MutationKind,
}

/// Statut d'une mutation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MutationStatus {
    /// Appliquée.
    Applied,
    /// Déjà appliquée (rejeu idempotent) : succès.
    AlreadyApplied,
    /// Refusée.
    Rejected(WireError),
}

/// Résultat d'une mutation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutationResult {
    /// Clé d'idempotence.
    pub mutation_id: Uuid,
    /// Statut.
    pub status: MutationStatus,
}

/// Lien de partage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkShare {
    /// Portée publique (`true`) ou restreinte.
    pub public: bool,
    /// Rôle accordé.
    pub role: Role,
}

/// Élément de bibliothèque (§4.1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LibraryItem {
    /// Espace.
    Workspace {
        /// Espace.
        workspace_id: Uuid,
        /// Privé (sinon partagé).
        private: bool,
        /// Nom.
        name: String,
    },
    /// Dossier.
    Folder {
        /// Dossier.
        folder_id: Uuid,
        /// Espace.
        workspace_id: Uuid,
        /// Parent.
        parent_id: Option<Uuid>,
        /// Titre.
        title: String,
        /// Couleur.
        color: Option<String>,
        /// Émoji.
        emoji: Option<String>,
        /// Verrouillé.
        locked: bool,
        /// Clé d'ordre.
        sort_key: String,
        /// Type.
        kind: FolderKind,
    },
    /// Note.
    Note {
        /// Note.
        note_id: Uuid,
        /// Espace.
        workspace_id: Uuid,
        /// Dossier.
        folder_id: Option<Uuid>,
        /// Titre.
        title: String,
        /// Création.
        created_at_ms: i64,
        /// Modification.
        updated_at_ms: i64,
        /// Corbeille.
        trashed_at_ms: Option<i64>,
        /// Favori (propre à l'utilisateur).
        favorite: bool,
        /// Dernière ouverture (propre à l'utilisateur).
        last_opened_at_ms: Option<i64>,
        /// Enregistrements.
        has_audio: bool,
        /// Propriétaire.
        owner_id: Uuid,
        /// Rôle de l'utilisateur.
        my_role: Role,
        /// Lien de partage.
        link: Option<LinkShare>,
        /// Révision de la miniature.
        thumbnail_rev: u64,
    },
}

/// Élément retiré de la bibliothèque.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryRemoval {
    /// Espace.
    Workspace(Uuid),
    /// Dossier.
    Folder(Uuid),
    /// Note.
    Note(Uuid),
}

/// Outil affiché d'un pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresenceTool {
    /// Pointeur.
    Pointer,
    /// Stylo.
    Pen,
    /// Surligneur.
    Highlighter,
    /// Gomme.
    Eraser,
}

/// État de présence (§11).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PresenceState {
    /// Page.
    pub page: Option<ItemId>,
    /// Zone visible `(x, y, largeur, hauteur)`.
    pub viewport: Option<[f32; 4]>,
    /// Curseur.
    pub cursor: Option<(f32, f32)>,
    /// Outil.
    pub tool: Option<PresenceTool>,
    /// Entités sélectionnées.
    pub selection: Vec<EntityId>,
    /// Couleur (RGBA).
    pub color: Option<u32>,
    /// Utilisateur suivi.
    pub following: Option<Uuid>,
}

/// Pair présent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Peer {
    /// Réplica.
    pub replica_id: ReplicaId,
    /// Utilisateur.
    pub user_id: Uuid,
    /// Nom affiché.
    pub display_name: String,
    /// Avatar.
    pub avatar_url: Option<String>,
    /// Couleur (RGBA).
    pub color: u32,
    /// Rôle.
    pub role: Role,
    /// État.
    pub state: PresenceState,
    /// Inactif depuis 60 s.
    pub idle: bool,
}

/// Message du protocole. Le type d'un message est sa variante.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Message {
    // ---------------------------------------------------------------- connexion (§5.3)
    /// C → S : ouverture de session.
    Hello {
        /// Version de protocole.
        protocol: u8,
        /// Jeton d'accès.
        access_token: String,
        /// Appareil.
        device_id: Uuid,
        /// `<plateforme>/<version> (<build>)`.
        client: String,
        /// Reprise après `draining`.
        resume_token: Option<String>,
    },
    /// S → C : session ouverte.
    Welcome {
        /// Session.
        session_id: Uuid,
        /// Battement.
        heartbeat_ms: u64,
        /// Taille maximale d'une trame.
        max_frame_bytes: u64,
        /// Horloge de référence.
        server_time_ms: i64,
    },
    /// S → C : fin de session.
    Goodbye {
        /// Motif.
        reason: GoodbyeReason,
        /// Jeton de reprise.
        resume_token: Option<String>,
        /// Délai avant reconnexion.
        reconnect_after_ms: Option<u64>,
    },
    /// S → C : erreur.
    Error {
        /// Erreur.
        error: WireError,
        /// Note concernée.
        note_id: Option<NoteId>,
    },
    /// Battement.
    Ping,
    /// Réponse au battement.
    Pong,

    // ---------------------------------------------------------------- bibliothèque (§5.4)
    /// C → S : abonnement aux changements de bibliothèque.
    LibraryWatch {
        /// Dernière séquence connue.
        after_seq: u64,
    },
    /// S → C : delta.
    LibraryDelta {
        /// Première séquence.
        from_seq: u64,
        /// Dernière séquence.
        to_seq: u64,
        /// Ajouts et modifications.
        upserts: Vec<LibraryItem>,
        /// Suppressions.
        removals: Vec<LibraryRemoval>,
    },
    /// S → C : recharger la bibliothèque complète.
    LibraryResync,
    /// C → S : lot de mutations (≤ 500).
    LibraryMutate {
        /// Mutations.
        mutations: Vec<LibraryMutation>,
    },
    /// S → C : résultats.
    LibraryMutateResult {
        /// Résultats, dans l'ordre.
        results: Vec<MutationResult>,
        /// Séquence après application.
        seq: u64,
    },
    /// S → C : droits changés (contenu JSON de §3).
    EntitlementsChanged {
        /// JSON.
        json: String,
    },
    /// S → C : notification (JSON).
    Notify {
        /// JSON.
        json: String,
    },

    // ---------------------------------------------------------------- notes (§5.5)
    /// C → S : ouvre l'abonnement à une note.
    NoteOpen {
        /// Note.
        note_id: NoteId,
        /// Réplica déjà attribué.
        replica_id: Option<ReplicaId>,
        /// Dernier `server_seq` écrit durablement.
        known_seq: u64,
        /// Ops connues.
        known_op_count: u64,
    },
    /// S → C : abonnement ouvert.
    NoteOpened {
        /// Note.
        note_id: NoteId,
        /// Réplica de l'appareil.
        replica_id: ReplicaId,
        /// Rôle.
        role: Role,
        /// Dernier `server_seq`.
        head_seq: u64,
        /// Limites.
        session_limits: SessionLimits,
    },
    /// C → S : ferme l'abonnement.
    NoteClose {
        /// Note.
        note_id: NoteId,
    },
    /// S → C : accès retiré.
    NoteRevoked {
        /// Note.
        note_id: NoteId,
        /// Motif.
        reason: RevokeReason,
    },
    /// C → S : ops locales, dans l'ordre des rangs du réplica.
    OpsPush {
        /// Note.
        note_id: NoteId,
        /// Lot (croissant par note et par connexion).
        batch_id: u64,
        /// Ops.
        ops: Vec<WireOp>,
    },
    /// S → C : réponse à chaque `ops.push`.
    OpsResult {
        /// Note.
        note_id: NoteId,
        /// Lot.
        batch_id: u64,
        /// Résultats, dans l'ordre du lot.
        results: Vec<OpResult>,
        /// Dernier `server_seq`.
        head_seq: u64,
    },
    /// S → C : ops des autres réplicas.
    OpsDeliver {
        /// Note.
        note_id: NoteId,
        /// Livraison (même identifiant en cas de renvoi).
        delivery_id: u64,
        /// Premier `server_seq`.
        from_seq: u64,
        /// Dernier `server_seq`.
        to_seq: u64,
        /// Ops.
        ops: Vec<DeliveredOp>,
    },
    /// C → S : livraison écrite durablement.
    OpsReceived {
        /// Note.
        note_id: NoteId,
        /// Livraison.
        delivery_id: u64,
        /// `server_seq` écrit.
        up_to_seq: u64,
    },
    /// C ↔ S : ops transitoires (non accusées, non stockées).
    OpsTransient {
        /// Note.
        note_id: NoteId,
        /// Ops (rang 0).
        ops: Vec<WireOp>,
    },

    // ---------------------------------------------------------------- présence (§11)
    /// C → S : état de présence (≤ 10 / s).
    PresenceSet {
        /// Note.
        note_id: NoteId,
        /// État.
        state: PresenceState,
    },
    /// S → C : pairs.
    PresencePeers {
        /// Note.
        note_id: NoteId,
        /// Pairs.
        peers: Vec<Peer>,
    },
    /// S → C : un pair est parti.
    PresenceLeft {
        /// Note.
        note_id: NoteId,
        /// Réplica.
        replica_id: ReplicaId,
    },
}

/// Trame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    /// Identifiant (croissant par émetteur et par connexion).
    pub msg_id: u64,
    /// Message auquel celui-ci répond.
    pub reply_to: Option<u64>,
    /// Contenu.
    pub body: Message,
}

/// Corps REST `POST /v1/notes/{id}/ops`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpBatch {
    /// Lot.
    pub batch_id: u64,
    /// Réplica.
    pub replica_id: ReplicaId,
    /// Ops.
    pub ops: Vec<WireOp>,
}

/// Réponse REST à un `OpBatch`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpResults {
    /// Résultats.
    pub results: Vec<OpResult>,
    /// Dernier `server_seq`.
    pub head_seq: u64,
}

/// Réponse REST `GET /v1/notes/{id}/log`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogChunk {
    /// Note.
    pub note_id: NoteId,
    /// Premier `server_seq`.
    pub from_seq: u64,
    /// Dernier `server_seq` du morceau.
    pub to_seq: u64,
    /// Dernier `server_seq` de la note.
    pub head_seq: u64,
    /// Ops.
    pub ops: Vec<DeliveredOp>,
    /// Instantané, présent quand les ops demandées commencent avant le journal conservé (ops
    /// supprimées après la rétention) : le client part de cet état, puis applique `ops`
    /// (`from_seq == snapshot.up_to_seq + 1`). Ajouté en version 2 du protocole.
    pub snapshot: Option<LogSnapshot>,
}

/// Instantané d'une note à un rang serveur (`nb_model::note::Note::snapshot_bytes`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogSnapshot {
    /// Dernier `server_seq` couvert.
    pub up_to_seq: u64,
    /// Instantané encodé.
    pub bytes: Vec<u8>,
}

/// Erreur de codage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtoError {
    /// Trame vide.
    Empty,
    /// Version de protocole différente.
    Version(u8),
    /// Contenu illisible.
    Decode(String),
    /// Trame trop grosse.
    TooLarge(usize),
}

impl core::fmt::Display for ProtoError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ProtoError::Empty => f.write_str("trame vide"),
            ProtoError::Version(v) => write!(f, "protocole {v} (attendu {PROTOCOL_VERSION})"),
            ProtoError::Decode(e) => write!(f, "trame illisible : {e}"),
            ProtoError::TooLarge(n) => write!(f, "trame de {n} octets trop grosse"),
        }
    }
}

impl std::error::Error for ProtoError {}

/// Encode une valeur avec l'octet de version en tête.
pub fn encode_value<T: Serialize>(v: &T) -> Vec<u8> {
    postcard::to_extend(v, vec![PROTOCOL_VERSION]).expect("sérialisation vers un Vec")
}

/// Décode une valeur précédée de l'octet de version.
pub fn decode_value<T: serde::de::DeserializeOwned>(b: &[u8]) -> Result<T, ProtoError> {
    let (&v, rest) = b.split_first().ok_or(ProtoError::Empty)?;
    if v != PROTOCOL_VERSION {
        return Err(ProtoError::Version(v));
    }
    postcard::from_bytes(rest).map_err(|e| ProtoError::Decode(e.to_string()))
}

/// Encode une trame WebSocket.
pub fn encode(e: &Envelope) -> Vec<u8> {
    encode_value(e)
}

/// Décode une trame WebSocket.
pub fn decode(b: &[u8]) -> Result<Envelope, ProtoError> {
    decode_value(b)
}

/// Découpe des ops en lots dont l'encodage reste sous `max_bytes` (une op seule trop grosse
/// part quand même dans son propre lot ; le serveur la refusera avec `op_too_large`).
pub fn split_batches(ops: Vec<WireOp>, max_bytes: usize) -> Vec<Vec<WireOp>> {
    let mut out: Vec<Vec<WireOp>> = Vec::new();
    let mut cur = Vec::new();
    let mut size = 0usize;
    for op in ops {
        let s = op.bytes.len() + 24;
        if !cur.is_empty() && size + s > max_bytes {
            out.push(core::mem::take(&mut cur));
            size = 0;
        }
        size += s;
        cur.push(op);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_model::ids::SiteId;
    use nb_model::prelude::*;

    #[test]
    fn envelope_roundtrip_all_messages() {
        let mut note = Note::new(NoteHeader::default(), SiteId(3));
        note.append_page();
        let op = note.take_outgoing(1).remove(0);
        let w = WireOp::from_op(&op);
        assert_eq!(w.to_op().unwrap(), op);
        let msgs = vec![
            Message::Hello { protocol: 1, access_token: "t".into(), device_id: Uuid(1), client: "mac/0.1 (1)".into(), resume_token: None },
            Message::Welcome { session_id: Uuid(2), heartbeat_ms: HEARTBEAT_MS, max_frame_bytes: 8 << 20, server_time_ms: 5 },
            Message::OpsPush { note_id: Uuid(9), batch_id: 1, ops: vec![w.clone()] },
            Message::OpsResult {
                note_id: Uuid(9),
                batch_id: 1,
                results: vec![
                    OpResult { op_id: op.id, status: OpStatus::Accepted { server_seq: 1, server_time_ms: 7 } },
                    OpResult {
                        op_id: op.id,
                        status: OpStatus::Rejected { error: WireError { code: ErrorCode::OutOfOrder, retryable: true, retry_after_ms: None }, expected_seq: Some(2) },
                    },
                ],
                head_seq: 1,
            },
            Message::OpsDeliver { note_id: Uuid(9), delivery_id: 4, from_seq: 1, to_seq: 1, ops: vec![DeliveredOp { server_seq: 1, server_time_ms: 8, op: w }] },
            Message::LibraryMutate { mutations: vec![LibraryMutation { mutation_id: Uuid(5), issued_at_ms: 1, kind: MutationKind::NoteFavorite { note_id: Uuid(9), favorite: true } }] },
            Message::PresenceSet { note_id: Uuid(9), state: PresenceState { cursor: Some((1.0, 2.0)), tool: Some(PresenceTool::Pen), ..Default::default() } },
            Message::Goodbye { reason: GoodbyeReason::Draining, resume_token: Some("r".into()), reconnect_after_ms: Some(100) },
        ];
        for (i, m) in msgs.into_iter().enumerate() {
            let e = Envelope { msg_id: i as u64, reply_to: i.checked_sub(1).map(|j| j as u64), body: m };
            assert_eq!(decode(&encode(&e)).unwrap(), e);
        }
        assert_eq!(decode(&[]), Err(ProtoError::Empty));
        assert_eq!(decode(&[9, 0]), Err(ProtoError::Version(9)));
        assert!(matches!(decode(&[PROTOCOL_VERSION, 200]), Err(ProtoError::Decode(_))));
    }

    #[test]
    fn delivered_op_carries_server_time_and_batches_split() {
        let mut note = Note::new(NoteHeader::default(), SiteId(3));
        note.append_page();
        let op = note.take_outgoing(1).remove(0);
        let d = DeliveredOp { server_seq: 3, server_time_ms: 99, op: WireOp::from_op(&op) };
        assert_eq!(d.to_op().unwrap().server_time, Some(99));
        let mut bad = WireOp::from_op(&op);
        bad.seq = 7;
        assert!(bad.to_op().is_err());
        let ops: Vec<WireOp> = (0..10).map(|i| WireOp { id: OpId::new(SiteId(1), i), seq: i, bytes: vec![0; 100] }).collect();
        let b = split_batches(ops, 300);
        assert_eq!(b.iter().map(Vec::len).collect::<Vec<_>>(), vec![2, 2, 2, 2, 2]);
        assert!(ErrorCode::OutOfOrder.default_retryable() && !ErrorCode::InvalidOp.default_retryable());
    }

    #[test]
    fn log_chunk_with_snapshot_roundtrip_and_v1_refused() {
        let mut note = Note::new(NoteHeader::default(), SiteId(3));
        note.append_page();
        let snap = note.snapshot_bytes();
        let c = LogChunk {
            note_id: Uuid(1),
            from_seq: 6,
            to_seq: 5,
            head_seq: 5,
            ops: Vec::new(),
            snapshot: Some(LogSnapshot { up_to_seq: 5, bytes: snap }),
        };
        let b = encode_value(&c);
        assert_eq!(b[0], 2);
        assert_eq!(decode_value::<LogChunk>(&b).unwrap(), c);
        // Un corps de version 1 (sans champ d'instantané) est refusé par l'octet de version.
        let mut v1 = b.clone();
        v1[0] = 1;
        assert_eq!(decode_value::<LogChunk>(&v1), Err(ProtoError::Version(1)));
    }

    #[test]
    fn folder_restore_is_appended_without_breaking_older_variants() {
        // Les variantes existantes gardent leur discriminant postcard (compatibilité sans
        // changement de version) ; la nouvelle vient après.
        assert_eq!(postcard::to_allocvec(&MutationKind::TrashEmpty).unwrap(), vec![12]);
        let m = MutationKind::FolderRestore { folder_id: Uuid(7) };
        let b = postcard::to_allocvec(&m).unwrap();
        assert_eq!(b[0], 13);
        assert_eq!(postcard::from_bytes::<MutationKind>(&b).unwrap(), m);
        assert_eq!(m.name(), "folder.restore");
        assert_eq!(PROTOCOL_VERSION, 2);
    }
}
