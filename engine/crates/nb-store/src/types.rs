//! Types du stockage local (`docs/specs/persistance.md` §2, §5–§8).

use nb_model::ids::{AssetHash, OpId, SiteId, Uuid};
use serde::{Deserialize, Serialize};

/// Identifiant de note.
pub type NoteId = Uuid;

/// Erreur de stockage.
#[derive(Debug)]
pub enum StoreError {
    /// Erreur SQLite (natif).
    Sqlite(String),
    /// Base créée par une version plus récente de Dowze Note : jamais rétrogradée silencieusement.
    TooNew {
        /// Version trouvée.
        found: u32,
        /// Version connue.
        supported: u32,
    },
    /// Données illisibles (sérialisation).
    Corrupt(String),
    /// Objet inexistant.
    NotFound(&'static str),
    /// Backend indisponible (navigateur sans IndexedDB…).
    Backend(String),
}

impl core::fmt::Display for StoreError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            StoreError::Sqlite(e) => write!(f, "SQLite : {e}"),
            StoreError::TooNew { found, supported } => {
                write!(f, "base en version {found}, plus récente que {supported} : mise à jour de Dowze Note requise")
            }
            StoreError::Corrupt(e) => write!(f, "données illisibles : {e}"),
            StoreError::NotFound(what) => write!(f, "{what} introuvable"),
            StoreError::Backend(e) => write!(f, "stockage indisponible : {e}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// Résultat.
pub type Result<T> = core::result::Result<T, StoreError>;

/// État d'envoi d'un objet local (`offline` / `online` dans la spécification).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum UploadState {
    /// Écrit localement, pas encore confirmé par le serveur.
    Pending,
    /// Confirmé par le serveur (ou téléchargé depuis lui).
    Uploaded,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl UploadState {
    pub(crate) fn code(self) -> i64 {
        match self {
            UploadState::Pending => 0,
            UploadState::Uploaded => 1,
        }
    }
    pub(crate) fn from_code(c: i64) -> Self {
        if c == 1 {
            UploadState::Uploaded
        } else {
            UploadState::Pending
        }
    }
}

/// Type d'espace de travail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceKind {
    /// Espace privé de l'utilisateur.
    Private,
    /// Notes partagées avec l'utilisateur.
    SharedWithMe,
    /// Espace d'équipe.
    Team,
}

/// Espace de travail.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    /// Identifiant.
    pub id: Uuid,
    /// Type.
    pub kind: WorkspaceKind,
    /// Nom affiché.
    pub name: String,
    /// Dernière modification (ms).
    pub updated_at: i64,
}

/// Type d'organiseur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrganizerKind {
    /// Dossier.
    Folder,
    /// Sujet (couleur, émoji, verrou).
    Subject,
    /// Séparateur de la barre latérale.
    Divider,
}

/// Dossier, sujet ou séparateur.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Organizer {
    /// Identifiant.
    pub id: Uuid,
    /// Type.
    pub kind: OrganizerKind,
    /// Titre.
    pub title: String,
    /// Parent (`None` = racine de l'espace).
    pub parent: Option<Uuid>,
    /// Espace de travail.
    pub workspace: Uuid,
    /// Couleur de sujet (`#rrggbb`).
    pub color: Option<String>,
    /// Émoji de sujet.
    pub emoji: Option<String>,
    /// Sujet verrouillé (contenu masqué).
    pub locked: bool,
    /// Ordre parmi les frères (pas de 500 ou 1000 dans l'original).
    pub sibling_order: f64,
    /// Dernière modification (ms).
    pub updated_at: i64,
}

/// Résumé de note (bibliothèque).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoteSummary {
    /// Identifiant.
    pub id: NoteId,
    /// Titre.
    pub title: String,
    /// Organiseur (dossier ou sujet) ; `None` = non classée.
    pub organizer: Option<Uuid>,
    /// Espace de travail.
    pub workspace: Uuid,
    /// Création (ms).
    pub created_at: i64,
    /// Dernière modification (ms).
    pub updated_at: i64,
    /// Dernière ouverture (ms).
    pub last_opened: Option<i64>,
    /// Mise à la corbeille (ms).
    pub deleted_at: Option<i64>,
    /// Favori.
    pub favorite: bool,
    /// Contient des enregistrements.
    pub has_recordings: bool,
    /// Nombre de pages.
    pub page_count: u32,
    /// Extrait de texte (recherche, aperçu).
    pub preview: String,
    /// Identifiant de la note iOS d'origine.
    pub legacy_note_id: Option<Uuid>,
}

impl NoteSummary {
    /// Résumé minimal d'une note neuve.
    pub fn new(id: NoteId, workspace: Uuid, title: impl Into<String>, now: i64) -> Self {
        NoteSummary {
            id,
            title: title.into(),
            organizer: None,
            workspace,
            created_at: now,
            updated_at: now,
            last_opened: None,
            deleted_at: None,
            favorite: false,
            has_recordings: false,
            page_count: 0,
            preview: String::new(),
            legacy_note_id: None,
        }
    }
}

/// Critère de tri de la bibliothèque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortKey {
    /// Titre (insensible à la casse).
    Title,
    /// Date de création.
    Created,
    /// Date de modification.
    Updated,
    /// Dernière ouverture.
    LastOpened,
}

/// Tri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteSort {
    /// Critère.
    pub key: SortKey,
    /// Croissant.
    pub ascending: bool,
}

impl Default for NoteSort {
    /// Modification décroissante (les plus récentes d'abord).
    fn default() -> Self {
        NoteSort { key: SortKey::Updated, ascending: false }
    }
}

/// Corbeille.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TrashFilter {
    /// Notes hors corbeille.
    #[default]
    Live,
    /// Notes à la corbeille.
    Trashed,
    /// Toutes.
    All,
}

/// Filtre de la bibliothèque.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct NoteFilter {
    /// Espace de travail.
    pub workspace: Option<Uuid>,
    /// Organiseur : `Some(None)` = notes non classées.
    pub organizer: Option<Option<Uuid>>,
    /// Favoris seulement.
    pub favorites_only: bool,
    /// Avec enregistrements seulement.
    pub with_recordings: bool,
    /// Corbeille.
    pub trash: TrashFilter,
    /// Titre ou extrait contenant ce texte (insensible à la casse).
    pub text: Option<String>,
    /// Nombre maximal de résultats.
    pub limit: Option<usize>,
}

/// Op stockée.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredOp {
    /// Op.
    pub op: nb_model::op::Op,
    /// Rang serveur (`server_seq`), une fois acceptée.
    pub server_seq: Option<u64>,
    /// État d'envoi.
    pub upload: UploadState,
    /// Rang local d'insertion (ordre causal d'écriture).
    pub local_seq: u64,
}

/// Acquittement à reporter sur une op stockée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpReceipt {
    /// Op.
    pub id: OpId,
    /// Rang serveur.
    pub server_seq: Option<u64>,
    /// Horodatage serveur.
    pub server_time: Option<i64>,
}

/// Instantané stocké.
#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotRecord {
    /// Rang local de la dernière op couverte.
    pub covered: u64,
    /// Date d'écriture (ms).
    pub created_at: i64,
    /// Octets (`Note::snapshot_bytes`).
    pub bytes: Vec<u8>,
}

/// Métadonnées d'un asset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetInfo {
    /// Empreinte SHA-512.
    pub hash: AssetHash,
    /// Type MIME.
    pub mime: String,
    /// Taille.
    pub size: u64,
    /// État d'envoi.
    pub upload: UploadState,
}

/// Vignette d'une note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thumbnail {
    /// Note.
    pub note: NoteId,
    /// Site qui l'a rendue.
    pub site: SiteId,
    /// Horodatage logique (Lamport) de la note au rendu.
    pub timestamp: u32,
    /// PNG.
    pub png: Vec<u8>,
    /// État d'envoi.
    pub upload: UploadState,
}

/// Flux audio en cours d'enregistrement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioStream {
    /// Identifiant.
    pub id: Uuid,
    /// Note.
    pub note: NoteId,
    /// Début (ms Unix).
    pub start_time: i64,
    /// Dernière écriture (ms).
    pub last_update: i64,
    /// Type MIME.
    pub mime: String,
    /// Durée enregistrée (ms).
    pub total_ms: u64,
}

/// Mutation de bibliothèque en attente d'envoi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mutation {
    /// Clé d'idempotence.
    pub key: Uuid,
    /// Date (ms).
    pub timestamp: i64,
    /// Type (`createNote`, `modifyOrganizer`…).
    pub kind: String,
    /// Charge (format choisi par `nb-sync`).
    pub payload: Vec<u8>,
}

/// État global de la bibliothèque.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LibraryState {
    /// Espace privé.
    pub private_workspace: Option<Uuid>,
    /// Espace « partagées avec moi ».
    pub shared_workspace: Option<Uuid>,
    /// Curseur de séquence du serveur de bibliothèque.
    pub sequence_id: u64,
    /// Identifiant de l'appareil.
    pub device_id: Option<Uuid>,
}

/// Politique de compaction locale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactionPolicy {
    /// Nouvel instantané dès que la queue dépasse ce nombre d'ops…
    pub max_tail_ops: u64,
    /// … ou ce nombre d'octets.
    pub max_tail_bytes: u64,
    /// Instantanés conservés par note.
    pub keep_snapshots: usize,
}

impl Default for CompactionPolicy {
    /// 10 000 ops ou 16 Mio, deux instantanés (`api-serveur.md` §5.6).
    fn default() -> Self {
        CompactionPolicy { max_tail_ops: 10_000, max_tail_bytes: 16 << 20, keep_snapshots: 2 }
    }
}
