//! Binaire du serveur Encre.

use encre_server::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = Config::from_env()?;
    encre_server::telemetry::init(cfg.otlp_endpoint.as_deref());
    let http = encre_server::http_client();
    let providers = encre_server::Providers::from_config(&cfg, &http);
    let bind = cfg.bind;
    let st = encre_server::build(cfg, providers).await?;
    let listener = tokio::net::TcpListener::bind(bind).await?;
    tracing::info!(addr = %listener.local_addr()?, "serveur Encre à l'écoute");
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
    encre_server::serve(st, listener, shutdown).await
}
