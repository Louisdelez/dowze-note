//! Configuration par variables d'environnement (préfixe `DOWZE_NOTE_`).
//!
//! Aucune clé n'est codée en dur : les secrets (signature des jetons, clé de chiffrement des
//! jetons tiers, clés des prestataires) viennent de l'environnement. En développement, des
//! valeurs dérivées d'une graine locale sont utilisées et un avertissement est journalisé.

use std::collections::BTreeMap;
use std::env;
use std::net::SocketAddr;

/// Fournisseur OpenID Connect configuré (Apple, Google, Microsoft ou autre).
#[derive(Clone, Debug)]
pub struct OidcProviderConfig {
    /// Nom court (`apple`, `google`, `microsoft`…).
    pub name: String,
    /// Émetteur (`iss`) ; la découverte lit `<issuer>/.well-known/openid-configuration`.
    pub issuer: String,
    /// Identifiant client.
    pub client_id: String,
    /// Secret client (absent pour Apple : JWT signé avec `apple_private_key`).
    pub client_secret: Option<String>,
    /// Portées demandées.
    pub scopes: String,
    /// Apple : identifiant d'équipe.
    pub apple_team_id: Option<String>,
    /// Apple : identifiant de clé.
    pub apple_key_id: Option<String>,
    /// Apple : clé privée ES256 (PEM).
    pub apple_private_key: Option<String>,
    /// Ignorer la vérification de `iss` quand l'émetteur varie par locataire (Microsoft `common`).
    pub multi_tenant: bool,
    /// Apple : identifiants d'app acceptés comme audience des jetons natifs
    /// (`DOWZE_NOTE_OIDC_APPLE_BUNDLE_IDS`, ex. `ch.dowzenote.DowzeNote`).
    pub native_client_ids: Vec<String>,
}

/// Stockage objet.
#[derive(Clone, Debug)]
pub enum StorageConfig {
    /// Disque local.
    Local {
        /// Répertoire racine.
        root: String,
    },
    /// Compatible S3 (AWS, MinIO…).
    S3 {
        /// Seau.
        bucket: String,
        /// Région.
        region: String,
        /// Point d'accès (MinIO).
        endpoint: Option<String>,
        /// Clé d'accès.
        access_key: Option<String>,
        /// Secret.
        secret_key: Option<String>,
        /// Autoriser HTTP (MinIO local).
        allow_http: bool,
    },
}

/// Configuration complète.
#[derive(Clone, Debug)]
pub struct Config {
    /// Adresse d'écoute de l'API.
    pub bind: SocketAddr,
    /// Adresse d'écoute interne (santé, métriques) ; `None` = servi sur `bind`.
    pub admin_bind: Option<SocketAddr>,
    /// URL publique (liens présignés, redirections).
    pub public_url: String,
    /// URL PostgreSQL.
    pub database_url: String,
    /// Connexions au plus.
    pub db_max_connections: u32,
    /// URL Redis (bus multi-instances) ; absent = bus en mémoire.
    pub redis_url: Option<String>,
    /// Stockage objet.
    pub storage: StorageConfig,
    /// Secret de signature (jetons d'accès, URL présignées).
    pub signing_secret: Vec<u8>,
    /// Clé AES-256-GCM des jetons tiers (32 octets).
    pub data_key: [u8; 32],
    /// Durée d'un jeton d'accès (ms).
    pub access_ttl_ms: i64,
    /// Durée d'un jeton de rafraîchissement (ms).
    pub refresh_ttl_ms: i64,
    /// Version minimale du client par plateforme (`mac=0.1.0,ios=0.1.0`).
    pub min_client_versions: BTreeMap<String, String>,
    /// Exiger l'en-tête `Dowze-Note-Client`.
    pub require_client_header: bool,
    /// Plan par défaut d'un nouveau compte.
    pub default_plan: String,
    /// Fournisseurs fédérés.
    pub oidc: Vec<OidcProviderConfig>,
    /// Schémas de redirection acceptés pour OAuth natif.
    pub oauth_redirect_prefixes: Vec<String>,
    /// Plafonds de session collaborative.
    pub max_live_editors: u32,
    /// Plafond de lecteurs en direct.
    pub max_live_viewers: u32,
    /// Seuil de compaction (ops depuis le dernier instantané).
    pub snapshot_every_ops: u64,
    /// Seuil de compaction (octets depuis le dernier instantané).
    pub snapshot_every_bytes: u64,
    /// Rétention du journal complet (jours).
    pub history_retention_days: i64,
    /// Rétention de la corbeille (jours).
    pub trash_retention_days: i64,
    /// Conservation des données et seuils d'âge (phase 7, `DOWZE_NOTE_RETENTION_*`).
    pub retention: crate::compliance::Retention,
    /// Taille maximale d'un asset (octets).
    pub max_asset_bytes: u64,
    /// Taille d'une partie de téléversement.
    pub upload_part_bytes: u64,
    /// Clé Anthropic (IA) ; absente = fournisseur de démonstration.
    pub anthropic_api_key: Option<String>,
    /// Modèle principal.
    pub ai_model: String,
    /// Modèle des tâches légères.
    pub ai_model_cheap: String,
    /// URL de l'API Anthropic.
    pub anthropic_base_url: String,
    /// Stripe : clé secrète.
    pub stripe_secret_key: Option<String>,
    /// Stripe : secret de signature des webhooks.
    pub stripe_webhook_secret: Option<String>,
    /// Stripe : identifiants de prix `plan:period=price_id`.
    pub stripe_prices: BTreeMap<String, String>,
    /// Activer le prestataire de paiement factice (tests, démonstrations).
    pub fake_billing: bool,
    /// Requêtes par minute et par utilisateur et groupe de routes.
    pub rate_limit_per_minute: u32,
    /// Nombre de travailleurs de tâches.
    pub job_workers: usize,
    /// Activer l'export OTLP (fonction `otel`).
    pub otlp_endpoint: Option<String>,
    /// Clé de l'API YouTube Data v3.
    pub youtube_api_key: Option<String>,
    /// Jeton OAuth YouTube (téléchargement de sous-titres autorisés).
    pub youtube_oauth_token: Option<String>,
    /// Téléchargement de l'audio YouTube (désactivé par défaut : conditions de YouTube).
    pub youtube_allow_audio_download: bool,
    /// Chemin de `yt-dlp`.
    pub ytdlp_path: String,
    /// Binaire LibreOffice.
    pub soffice_path: String,
    /// Délai maximal d'une conversion (s).
    pub convert_timeout_secs: u64,
    /// Taille maximale d'un document à convertir.
    pub convert_max_input_bytes: u64,
    /// Taille maximale du PDF produit.
    pub convert_max_output_bytes: u64,
    /// Préfixe d'isolation des conversions (`bwrap …`, `firejail …`).
    pub convert_sandbox: Vec<String>,
    /// Supabase Auth (GoTrue) : URL interne (ex. `http://auth:9999`). Présente = les comptes
    /// (inscription, mot de passe) sont ceux de Supabase.
    pub supabase_auth_url: Option<String>,
    /// Clé `service_role` de Supabase (API d'administration de GoTrue).
    pub supabase_service_key: Option<String>,
}

fn var(k: &str) -> Option<String> {
    env::var(k).ok().filter(|v| !v.is_empty()).or_else(|| {
        // `<VAR>_FILE` : valeur lue dans un fichier (secrets Docker), espaces de fin retirés.
        let path = env::var(format!("{k}_FILE")).ok().filter(|v| !v.is_empty())?;
        std::fs::read_to_string(path).ok().map(|v| v.trim_end().to_string()).filter(|v| !v.is_empty())
    })
}

fn parse<T: std::str::FromStr>(k: &str, default: T) -> T {
    var(k).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn bool_var(k: &str, default: bool) -> bool {
    var(k).map(|v| matches!(v.as_str(), "1" | "true" | "yes" | "on")).unwrap_or(default)
}

fn map_var(k: &str) -> BTreeMap<String, String> {
    var(k)
        .map(|v| {
            v.split(',')
                .filter_map(|kv| kv.split_once('='))
                .map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))
                .collect()
        })
        .unwrap_or_default()
}

fn derive_key(label: &str, seed: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(label.as_bytes());
    h.update(seed);
    h.finalize().into()
}

impl Config {
    /// Valeurs par défaut sûres pour les tests (base fournie par l'appelant).
    pub fn for_tests(database_url: &str, storage_root: &str) -> Self {
        Config {
            bind: "127.0.0.1:0".parse().unwrap(),
            admin_bind: None,
            public_url: "http://127.0.0.1:0".into(),
            database_url: database_url.into(),
            db_max_connections: 20,
            redis_url: None,
            storage: StorageConfig::Local { root: storage_root.into() },
            signing_secret: b"tests-only-signing-secret".to_vec(),
            data_key: derive_key("data", b"tests"),
            access_ttl_ms: 30 * 60_000,
            refresh_ttl_ms: 60 * 86_400_000,
            min_client_versions: BTreeMap::new(),
            require_client_header: true,
            default_plan: "free".into(),
            oidc: Vec::new(),
            oauth_redirect_prefixes: vec!["http://127.0.0.1".into(), "dowze-note://".into()],
            max_live_editors: 50,
            max_live_viewers: 200,
            snapshot_every_ops: 10_000,
            snapshot_every_bytes: 16 << 20,
            history_retention_days: 90,
            trash_retention_days: 30,
            retention: crate::compliance::Retention::default(),
            max_asset_bytes: 4 << 30,
            upload_part_bytes: 8 << 20,
            anthropic_api_key: None,
            ai_model: "claude-sonnet-5-5".into(),
            ai_model_cheap: "claude-haiku-5-5".into(),
            anthropic_base_url: "https://api.anthropic.com".into(),
            stripe_secret_key: None,
            stripe_webhook_secret: Some("whsec_test".into()),
            stripe_prices: BTreeMap::new(),
            fake_billing: true,
            rate_limit_per_minute: 100_000,
            job_workers: 2,
            otlp_endpoint: None,
            youtube_api_key: None,
            youtube_oauth_token: None,
            youtube_allow_audio_download: false,
            ytdlp_path: "yt-dlp".into(),
            soffice_path: "soffice".into(),
            convert_timeout_secs: 120,
            convert_max_input_bytes: 100 << 20,
            convert_max_output_bytes: 200 << 20,
            convert_sandbox: Vec::new(),
            supabase_auth_url: None,
            supabase_service_key: None,
        }
    }

    /// Lit la configuration depuis l'environnement.
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = var("DATABASE_URL")
            .or_else(|| var("DOWZE_NOTE_DATABASE_URL"))
            .unwrap_or_else(|| "postgres://dowze_note@127.0.0.1:55432/dowze_note".into());
        let bind: SocketAddr = parse("DOWZE_NOTE_BIND", "0.0.0.0:8080".parse()?);
        let admin_bind = var("DOWZE_NOTE_ADMIN_BIND").map(|v| v.parse()).transpose()?;
        let public_url = var("DOWZE_NOTE_PUBLIC_URL").unwrap_or_else(|| format!("http://{bind}"));
        let dev_seed = var("DOWZE_NOTE_DEV_SEED").unwrap_or_else(|| "dowze-note-dev".into());
        let signing_secret = match var("DOWZE_NOTE_SIGNING_SECRET") {
            Some(s) => s.into_bytes(),
            None => {
                tracing::warn!("DOWZE_NOTE_SIGNING_SECRET absent : secret de développement dérivé (ne pas utiliser en production)");
                derive_key("signing", dev_seed.as_bytes()).to_vec()
            }
        };
        let data_key = match var("DOWZE_NOTE_DATA_KEY") {
            Some(hexkey) => {
                let v = hex::decode(hexkey.trim())?;
                anyhow::ensure!(v.len() == 32, "DOWZE_NOTE_DATA_KEY doit faire 32 octets en hexadécimal");
                let mut k = [0u8; 32];
                k.copy_from_slice(&v);
                k
            }
            None => {
                tracing::warn!("DOWZE_NOTE_DATA_KEY absent : clé de développement dérivée");
                derive_key("data", dev_seed.as_bytes())
            }
        };
        let storage = match var("DOWZE_NOTE_STORAGE").as_deref() {
            Some("s3") => StorageConfig::S3 {
                bucket: var("DOWZE_NOTE_S3_BUCKET").unwrap_or_else(|| "dowze-note".into()),
                region: var("DOWZE_NOTE_S3_REGION").unwrap_or_else(|| "us-east-1".into()),
                endpoint: var("DOWZE_NOTE_S3_ENDPOINT"),
                access_key: var("DOWZE_NOTE_S3_ACCESS_KEY").or_else(|| var("AWS_ACCESS_KEY_ID")),
                secret_key: var("DOWZE_NOTE_S3_SECRET_KEY").or_else(|| var("AWS_SECRET_ACCESS_KEY")),
                allow_http: bool_var("DOWZE_NOTE_S3_ALLOW_HTTP", false),
            },
            _ => StorageConfig::Local { root: var("DOWZE_NOTE_STORAGE_DIR").unwrap_or_else(|| "./.data/blobs".into()) },
        };
        let mut oidc = Vec::new();
        for name in ["apple", "google", "microsoft"] {
            let up = name.to_uppercase();
            let Some(client_id) = var(&format!("DOWZE_NOTE_OIDC_{up}_CLIENT_ID")) else { continue };
            let default_issuer = match name {
                "apple" => "https://appleid.apple.com",
                "google" => "https://accounts.google.com",
                _ => "https://login.microsoftonline.com/common/v2.0",
            };
            oidc.push(OidcProviderConfig {
                name: name.into(),
                issuer: var(&format!("DOWZE_NOTE_OIDC_{up}_ISSUER")).unwrap_or_else(|| default_issuer.into()),
                client_id,
                client_secret: var(&format!("DOWZE_NOTE_OIDC_{up}_CLIENT_SECRET")),
                scopes: var(&format!("DOWZE_NOTE_OIDC_{up}_SCOPES")).unwrap_or_else(|| "openid email profile".into()),
                apple_team_id: var("DOWZE_NOTE_OIDC_APPLE_TEAM_ID").filter(|_| name == "apple"),
                apple_key_id: var("DOWZE_NOTE_OIDC_APPLE_KEY_ID").filter(|_| name == "apple"),
                apple_private_key: var("DOWZE_NOTE_OIDC_APPLE_PRIVATE_KEY").filter(|_| name == "apple"),
                native_client_ids: var("DOWZE_NOTE_OIDC_APPLE_BUNDLE_IDS")
                    .filter(|_| name == "apple")
                    .map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
                    .unwrap_or_default(),
                multi_tenant: name == "microsoft",
            });
        }
        Ok(Config {
            bind,
            admin_bind,
            public_url,
            database_url,
            db_max_connections: parse("DOWZE_NOTE_DB_MAX_CONNECTIONS", 40),
            redis_url: var("DOWZE_NOTE_REDIS_URL").or_else(|| var("REDIS_URL")),
            storage,
            signing_secret,
            data_key,
            access_ttl_ms: parse("DOWZE_NOTE_ACCESS_TTL_MS", 30 * 60_000),
            refresh_ttl_ms: parse("DOWZE_NOTE_REFRESH_TTL_MS", 60 * 86_400_000),
            min_client_versions: map_var("DOWZE_NOTE_MIN_CLIENT_VERSIONS"),
            require_client_header: bool_var("DOWZE_NOTE_REQUIRE_CLIENT_HEADER", true),
            default_plan: var("DOWZE_NOTE_DEFAULT_PLAN").unwrap_or_else(|| "free".into()),
            oidc,
            oauth_redirect_prefixes: var("DOWZE_NOTE_OAUTH_REDIRECT_PREFIXES")
                .map(|v| v.split(',').map(|s| s.trim().to_string()).collect())
                .unwrap_or_else(|| vec!["http://127.0.0.1".into(), "http://localhost".into(), "dowze-note://".into()]),
            max_live_editors: parse("DOWZE_NOTE_MAX_LIVE_EDITORS", 50),
            max_live_viewers: parse("DOWZE_NOTE_MAX_LIVE_VIEWERS", 200),
            snapshot_every_ops: parse("DOWZE_NOTE_SNAPSHOT_EVERY_OPS", 10_000),
            snapshot_every_bytes: parse("DOWZE_NOTE_SNAPSHOT_EVERY_BYTES", 16 << 20),
            history_retention_days: parse("DOWZE_NOTE_HISTORY_RETENTION_DAYS", 90),
            trash_retention_days: parse("DOWZE_NOTE_TRASH_RETENTION_DAYS", 30),
            retention: crate::compliance::Retention::from_env(),
            max_asset_bytes: parse("DOWZE_NOTE_MAX_ASSET_BYTES", 4 << 30),
            upload_part_bytes: parse("DOWZE_NOTE_UPLOAD_PART_BYTES", 16 << 20),
            anthropic_api_key: var("ANTHROPIC_API_KEY"),
            ai_model: var("DOWZE_NOTE_AI_MODEL").unwrap_or_else(|| "claude-sonnet-5-5".into()),
            ai_model_cheap: var("DOWZE_NOTE_AI_MODEL_CHEAP").unwrap_or_else(|| "claude-haiku-5-5".into()),
            anthropic_base_url: var("ANTHROPIC_BASE_URL").unwrap_or_else(|| "https://api.anthropic.com".into()),
            stripe_secret_key: var("DOWZE_NOTE_STRIPE_SECRET_KEY"),
            stripe_webhook_secret: var("DOWZE_NOTE_STRIPE_WEBHOOK_SECRET"),
            stripe_prices: map_var("DOWZE_NOTE_STRIPE_PRICES"),
            fake_billing: bool_var("DOWZE_NOTE_FAKE_BILLING", false),
            rate_limit_per_minute: parse("DOWZE_NOTE_RATE_LIMIT_PER_MINUTE", 600),
            job_workers: parse("DOWZE_NOTE_JOB_WORKERS", 4),
            otlp_endpoint: var("OTEL_EXPORTER_OTLP_ENDPOINT"),
            youtube_api_key: var("DOWZE_NOTE_YOUTUBE_API_KEY"),
            youtube_oauth_token: var("DOWZE_NOTE_YOUTUBE_OAUTH_TOKEN"),
            youtube_allow_audio_download: bool_var("DOWZE_NOTE_YOUTUBE_ALLOW_AUDIO_DOWNLOAD", false),
            ytdlp_path: var("DOWZE_NOTE_YTDLP_PATH").unwrap_or_else(|| "yt-dlp".into()),
            soffice_path: var("DOWZE_NOTE_SOFFICE_PATH").unwrap_or_else(|| "soffice".into()),
            convert_timeout_secs: parse("DOWZE_NOTE_CONVERT_TIMEOUT_SECS", 120),
            convert_max_input_bytes: parse("DOWZE_NOTE_CONVERT_MAX_INPUT_BYTES", 100 << 20),
            convert_max_output_bytes: parse("DOWZE_NOTE_CONVERT_MAX_OUTPUT_BYTES", 200 << 20),
            supabase_auth_url: var("DOWZE_NOTE_SUPABASE_AUTH_URL").map(|u| u.trim_end_matches('/').to_string()),
            supabase_service_key: var("DOWZE_NOTE_SUPABASE_SERVICE_KEY"),
            convert_sandbox: var("DOWZE_NOTE_CONVERT_SANDBOX").map(|v| v.split_whitespace().map(String::from).collect()).unwrap_or_default(),
        })
    }
}
