//! # Serveur Dowze Note (phase 3)
//!
//! Implémentation de `docs/specs/api-serveur.md` : axum + tokio, PostgreSQL (sqlx), stockage
//! objet (disque ou S3), bus en mémoire ou Redis. Architecture : `docs/adr/ADR-010-serveur.md`.

#![warn(missing_docs)]
// Les lignes sqlx sont lues en tuples typés, souvent longs : c'est voulu.
#![allow(clippy::type_complexity)]

pub mod account;
pub mod ai;
pub mod assets;
pub mod auth;
pub mod billing;
pub mod bus;
pub mod calendar;
pub mod calsync;
pub mod compliance;
pub mod config;
pub mod convert;
pub mod entitlements;
pub mod error;
pub mod history;
pub mod jobs;
pub mod library;
pub mod mailer;
pub mod middleware;
pub mod mcp;
pub mod misc;
pub mod notes;
pub mod rights;
pub mod orgs;
pub mod sharing;
pub mod storage;
pub mod sync;
pub mod telemetry;
pub mod transcription;
pub mod util;
pub mod workspaces;
pub mod youtube;

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use axum::routing::get;
use axum::Router;
use dashmap::DashMap;
use metrics_exporter_prometheus::PrometheusHandle;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use uuid::Uuid;

use crate::ai::AiProvider;
use crate::auth::oidc::OidcRegistry;
use crate::bus::{Bus, Dispatcher, InProcessBus};
use crate::calendar::{CalendarCache, CalendarProviders};
use crate::config::Config;
use crate::entitlements::Plans;
use crate::jobs::JobSignal;
use crate::mailer::Mailer;
use crate::middleware::RateLimiter;
use crate::orgs::DnsVerifier;
use crate::storage::BlobStore;
use crate::sync::hub::Hub;
use crate::transcription::{HandwritingRecognizer, Transcriber};
use crate::util::Clock;

/// État partagé de l'application.
pub struct AppInner {
    /// Configuration.
    pub cfg: Config,
    /// Base.
    pub db: PgPool,
    /// Horloge.
    pub clock: Arc<dyn Clock>,
    /// Stockage objet.
    pub store: Arc<dyn BlobStore>,
    /// Bus.
    pub bus: Arc<dyn Bus>,
    /// E-mails.
    pub mailer: Arc<dyn Mailer>,
    /// Acteurs de notes.
    pub hub: Arc<Hub>,
    /// Plans.
    pub plans: Plans,
    /// IA.
    pub ai: Arc<dyn AiProvider>,
    /// Transcription.
    pub transcriber: Arc<dyn Transcriber>,
    /// Écriture manuscrite.
    pub handwriting: Arc<dyn HandwritingRecognizer>,
    /// Source YouTube.
    pub youtube: Arc<dyn youtube::YouTubeSource>,
    /// Calendriers.
    pub calendar: CalendarProviders,
    /// Synchronisation des calendriers (phase 5).
    pub calsync: calsync::CalSync,
    /// Service unique de droits (phase 6) : magasins, octrois, organisations.
    pub rights: rights::Rights,
    /// Cache des calendriers.
    pub calendar_cache: CalendarCache,
    /// Facturation.
    pub billing: billing::Billing,
    /// Fournisseurs OIDC.
    pub oidc: OidcRegistry,
    /// DNS (domaines d'organisation).
    pub dns: Arc<dyn DnsVerifier>,
    /// Réveil des travailleurs de tâches.
    pub jobs: JobSignal,
    /// Limitation de débit.
    pub rate: RateLimiter,
    /// Client HTTP sortant.
    pub http: reqwest::Client,
    /// Métriques Prometheus.
    pub metrics: Option<PrometheusHandle>,
    /// Arrêt progressif en cours.
    pub draining: AtomicBool,
    /// Cache des sessions (révocation).
    pub(crate) sessions: DashMap<Uuid, auth::CachedSession>,
    /// Cache des instantanés matérialisés `(note, head)`.
    pub snapshot_cache: DashMap<(Uuid, u64), Vec<u8>>,
    /// Cache des versions `(note, head)`.
    pub versions_cache: DashMap<(Uuid, u64), Arc<Vec<history::Version>>>,
}

/// État des routes.
pub type AppState = Arc<AppInner>;

impl AppInner {
    /// Paramètres du convertisseur Office.
    pub fn convert_config(&self) -> convert::ConvertConfig {
        convert::ConvertConfig {
            soffice: self.cfg.soffice_path.clone(),
            timeout: Duration::from_secs(self.cfg.convert_timeout_secs),
            max_input_bytes: self.cfg.convert_max_input_bytes,
            max_output_bytes: self.cfg.convert_max_output_bytes,
            sandbox: self.cfg.convert_sandbox.clone(),
        }
    }
}

/// Fournisseurs externes (remplaçables dans les tests).
pub struct Providers {
    /// Horloge.
    pub clock: Arc<dyn Clock>,
    /// E-mails.
    pub mailer: Arc<dyn Mailer>,
    /// IA.
    pub ai: Arc<dyn AiProvider>,
    /// Transcription.
    pub transcriber: Arc<dyn Transcriber>,
    /// Écriture.
    pub handwriting: Arc<dyn HandwritingRecognizer>,
    /// YouTube.
    pub youtube: Arc<dyn youtube::YouTubeSource>,
    /// Calendriers.
    pub calendar: CalendarProviders,
    /// Synchronisation des calendriers (phase 5) : clients OAuth, bases d'API, webhooks.
    pub calsync: calsync::Settings,
    /// Droits (phase 6) : Stripe, App Store, Google Play, organisations.
    pub rights: rights::Settings,
    /// Facturation.
    pub billing: billing::Billing,
    /// OIDC.
    pub oidc: OidcRegistry,
    /// DNS.
    pub dns: Arc<dyn DnsVerifier>,
    /// Stockage (sinon construit depuis la configuration).
    pub store: Option<Arc<dyn BlobStore>>,
}

impl Providers {
    /// Fournisseurs de production d'après la configuration (démonstration là où rien n'est
    /// configuré).
    pub fn from_config(cfg: &Config, http: &reqwest::Client) -> Self {
        let ai: Arc<dyn AiProvider> = match &cfg.anthropic_api_key {
            Some(k) => Arc::new(ai::AnthropicProvider::new(http.clone(), k.clone(), cfg.anthropic_base_url.clone(), cfg.ai_model.clone(), cfg.ai_model_cheap.clone())),
            None => {
                tracing::warn!("ANTHROPIC_API_KEY absent : fournisseur IA de démonstration");
                Arc::new(ai::MockProvider::default())
            }
        };
        let transcriber: Arc<dyn Transcriber> = match std::env::var("DOWZE_NOTE_TRANSCRIBE_URL").ok().filter(|s| !s.is_empty()) {
            Some(url) => Arc::new(transcription::HttpTranscriber { http: http.clone(), url, token: std::env::var("DOWZE_NOTE_TRANSCRIBE_TOKEN").ok() }),
            None => Arc::new(transcription::FakeTranscriber),
        };
        let mut calendar = CalendarProviders::default();
        calendar.map.insert("google".into(), Arc::new(calendar::GoogleCalendar(http.clone())));
        calendar.map.insert("microsoft".into(), Arc::new(calendar::MicrosoftCalendar(http.clone())));
        let mut b = billing::Billing::default();
        if let (Some(k), Some(w)) = (&cfg.stripe_secret_key, &cfg.stripe_webhook_secret) {
            b.payment = Some(Arc::new(billing::StripeProvider::new(http.clone(), k.clone(), w.clone(), cfg.stripe_prices.clone(), cfg.public_url.clone())));
        } else if cfg.fake_billing {
            b.payment = Some(Arc::new(billing::FakePayment { webhook_secret: cfg.stripe_webhook_secret.clone().unwrap_or_default(), public_url: cfg.public_url.clone() }));
        }
        b.stores.insert("apple".into(), Arc::new(billing::UnconfiguredStore("App Store")));
        b.stores.insert("google".into(), Arc::new(billing::UnconfiguredStore("Google Play")));
        if cfg.fake_billing {
            b.stores.insert("fake".into(), Arc::new(billing::FakeStore));
            calendar.map.insert("fake".into(), Arc::new(calendar::FakeCalendar));
        }
        Providers {
            clock: Arc::new(util::SystemClock),
            mailer: mailer::from_env(http),
            ai,
            transcriber,
            handwriting: Arc::new(transcription::NullRecognizer),
            youtube: Arc::new(youtube::YouTubeDataApi {
                http: http.clone(),
                api_key: cfg.youtube_api_key.clone(),
                oauth_token: cfg.youtube_oauth_token.clone(),
                allow_audio_download: cfg.youtube_allow_audio_download,
                ytdlp: cfg.ytdlp_path.clone(),
                max_audio_bytes: 300 << 20,
            }),
            calendar,
            calsync: calsync::Settings::from_env(&cfg.public_url),
            rights: rights::Settings::from_env(cfg),
            billing: b,
            oidc: OidcRegistry::new(&cfg.oidc, http),
            dns: Arc::new(orgs::NoDns),
            store: None,
        }
    }
}

static METRICS: OnceLock<Option<PrometheusHandle>> = OnceLock::new();

fn metrics_handle() -> Option<PrometheusHandle> {
    METRICS
        .get_or_init(|| metrics_exporter_prometheus::PrometheusBuilder::new().install_recorder().ok())
        .clone()
}

/// Client HTTP sortant commun.
pub fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("dowze-note-server/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()
        .expect("client HTTP")
}

/// Connexion à la base et migrations.
pub async fn connect_db(cfg: &Config) -> anyhow::Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(cfg.db_max_connections)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&cfg.database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Construit l'état de l'application et lance les tâches de fond.
pub async fn build(cfg: Config, p: Providers) -> anyhow::Result<AppState> {
    let db = connect_db(&cfg).await?;
    let store: Arc<dyn BlobStore> = match p.store {
        Some(s) => s,
        None => Arc::new(storage::ObjectBlobStore::from_config(&cfg.storage)?),
    };
    let dispatcher = Arc::new(Dispatcher::default());
    let bus: Arc<dyn Bus> = match &cfg.redis_url {
        #[cfg(feature = "redis-bus")]
        Some(url) => Arc::new(bus::RedisBus::connect(url, dispatcher.clone()).await?),
        #[cfg(not(feature = "redis-bus"))]
        Some(_) => anyhow::bail!("bus Redis non compilé (fonction `redis-bus`)"),
        None => Arc::new(InProcessBus::new(dispatcher.clone())),
    };
    let plans = Plans::default();
    plans.reload(&db).await?;
    let st = Arc::new(AppInner {
        cfg,
        db,
        clock: p.clock,
        store,
        bus,
        mailer: p.mailer,
        hub: Arc::new(Hub::default()),
        plans,
        ai: p.ai,
        transcriber: p.transcriber,
        handwriting: p.handwriting,
        youtube: p.youtube,
        calendar: p.calendar,
        calsync: calsync::CalSync::new(p.calsync),
        rights: rights::Rights::new(p.rights),
        calendar_cache: CalendarCache::default(),
        billing: p.billing,
        oidc: p.oidc,
        dns: p.dns,
        jobs: JobSignal::default(),
        rate: RateLimiter::default(),
        http: http_client(),
        metrics: metrics_handle(),
        draining: AtomicBool::new(false),
        sessions: DashMap::new(),
        snapshot_cache: DashMap::new(),
        versions_cache: DashMap::new(),
    });
    st.hub.set_app(Arc::downgrade(&st));
    let weak = Arc::downgrade(&st);
    dispatcher.set_note_sink(Arc::new(move |note, ev| {
        if let Some(app) = weak.upgrade() {
            app.hub.event(note, ev);
        }
    }));
    jobs::spawn_workers(&st);
    misc::spawn_janitor(&st);
    calsync::spawn_background(&st);
    rights::spawn_background(&st);
    Ok(st)
}

/// Routeur complet.
pub fn router(st: AppState) -> Router {
    let api = Router::new()
        .route("/v1/sync", get(sync::ws::ws_handler))
        .merge(auth::routes::router())
        .merge(auth::apple::router())
        .merge(account::router())
        .merge(entitlements::router())
        .merge(library::router())
        .merge(notes::router())
        .merge(assets::router())
        .merge(sharing::router())
        .merge(workspaces::router())
        .merge(history::router())
        .merge(ai::router())
        .merge(youtube::router())
        .merge(convert::router())
        .merge(mcp::router(&st))
        .merge(transcription::router())
        .merge(calendar::router())
        .merge(calsync::router())
        .merge(rights::router())
        .merge(billing::router())
        .merge(orgs::router())
        .merge(misc::router())
        .merge(compliance::router())
        .layer(axum::middleware::from_fn_with_state(st.clone(), middleware::idempotency))
        .layer(axum::middleware::from_fn_with_state(st.clone(), middleware::rate_limit))
        .layer(axum::middleware::from_fn_with_state(st.clone(), middleware::client_header));
    let mut app = api;
    if st.cfg.admin_bind.is_none() {
        app = app.merge(misc::ops_router());
    }
    app.layer(TraceLayer::new_for_http())
        .layer(CatchPanicLayer::new())
        .layer(CorsLayer::permissive())
        .with_state(st)
}

/// Sert l'API jusqu'à `shutdown`, puis arrêt progressif (goodbye `draining`, 30 s au plus).
pub async fn serve(st: AppState, listener: tokio::net::TcpListener, shutdown: impl std::future::Future<Output = ()> + Send + 'static) -> anyhow::Result<()> {
    if let Some(admin) = st.cfg.admin_bind {
        let ops = misc::ops_router().with_state(st.clone());
        let l = tokio::net::TcpListener::bind(admin).await?;
        tokio::spawn(async move {
            let _ = axum::serve(l, ops).await;
        });
    }
    let st2 = st.clone();
    let app = router(st.clone()).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            shutdown.await;
            tracing::info!("arrêt progressif : envoi de goodbye(draining)");
            st2.draining.store(true, Ordering::Relaxed);
            let _ = st2.hub.drain.send(());
        })
        .await?;
    st.hub.wait_idle(Duration::from_secs(30)).await;
    Ok(())
}
