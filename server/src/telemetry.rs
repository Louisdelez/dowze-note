//! Traces (`tracing`) et accroche OpenTelemetry (fonction `otel`, export OTLP si
//! `OTEL_EXPORTER_OTLP_ENDPOINT` est défini). Journaux JSON avec `DOWZE_NOTE_LOG_JSON=1`.

use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

/// Initialise les traces du processus.
pub fn init(otlp_endpoint: Option<&str>) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn,tower_http=info"));
    let json = std::env::var("DOWZE_NOTE_LOG_JSON").is_ok_and(|v| v == "1");
    let fmt_layer = if json { tracing_subscriber::fmt::layer().json().boxed() } else { tracing_subscriber::fmt::layer().boxed() };
    let registry = tracing_subscriber::registry().with(filter).with(fmt_layer);
    #[cfg(feature = "otel")]
    {
        if let Some(ep) = otlp_endpoint {
            use opentelemetry::trace::TracerProvider as _;
            use opentelemetry_otlp::WithExportConfig as _;
            match opentelemetry_otlp::SpanExporter::builder().with_tonic().with_endpoint(ep).build() {
                Ok(exporter) => {
                    let provider = opentelemetry_sdk::trace::TracerProvider::builder()
                        .with_batch_exporter(exporter, opentelemetry_sdk::runtime::Tokio)
                        .build();
                    let tracer = provider.tracer("dowze-note-server");
                    opentelemetry::global::set_tracer_provider(provider);
                    let _ = registry.with(tracing_opentelemetry::layer().with_tracer(tracer)).try_init();
                    return;
                }
                Err(e) => eprintln!("OTLP indisponible : {e}"),
            }
        }
    }
    let _ = otlp_endpoint;
    let _ = registry.try_init();
}

use tracing_subscriber::Layer as _;
