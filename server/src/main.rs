//! Binaire du serveur Dowze Note.

use dowze_note_server::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = Config::from_env()?;
    dowze_note_server::telemetry::init(cfg.otlp_endpoint.as_deref());
    let http = dowze_note_server::http_client();
    let providers = dowze_note_server::Providers::from_config(&cfg, &http);
    let bind = cfg.bind;
    let st = dowze_note_server::build(cfg, providers).await?;
    let listener = tokio::net::TcpListener::bind(bind).await?;
    tracing::info!(addr = %listener.local_addr()?, "serveur Dowze Note à l'écoute");
    let shutdown = async {
        let ctrl_c = async {
            let _ = tokio::signal::ctrl_c().await;
        };
        #[cfg(unix)]
        let term = async {
            if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                s.recv().await;
            }
        };
        #[cfg(not(unix))]
        let term = std::future::pending::<()>();
        tokio::select! { _ = ctrl_c => {}, _ = term => {} }
    };
    dowze_note_server::serve(st, listener, shutdown).await
}
