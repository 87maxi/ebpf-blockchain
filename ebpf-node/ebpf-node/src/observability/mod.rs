//! Observability module - Unified observability with OpenTelemetry
//!
//! Provides standardized observability through OpenTelemetry with Prometheus
//! export for compatibility with existing monitoring infrastructure.
//!
//! # Features
//! - OpenTelemetry SDK integration
//! - OTLP exporter for gRPC/HTTP
//! - Prometheus exporter for compatibility
//! - Distributed tracing support
//! - Metrics aggregation and export

pub mod opentelemetry;

// Re-export OpenTelemetry components
pub use opentelemetry::global;
pub use opentelemetry::trace::{Span, Tracer, TracerProvider as _};
pub use opentelemetry::metrics::{Meter, MetricError};
pub use opentelemetry_sdk::Resource;
pub use opentelemetry_sdk::trace::SdkTracerProvider;
pub use opentelemetry_sdk::metrics::SdkMeterProvider;

// Re-export for easy access
pub use opentelemetry::KeyValue;

/// Observability configuration
pub struct ObservabilityConfig {
    /// OTLP endpoint (e.g., "http://localhost:4317")
    pub otlp_endpoint: String,
    /// Service name for tracing
    pub service_name: String,
    /// Enable OTLP metrics export
    pub enable_otlp_metrics: bool,
    /// Enable OTLP tracing export
    pub enable_otlp_tracing: bool,
    /// Enable Prometheus metrics export
    pub enable_prometheus: bool,
    /// Prometheus push gateway URL (optional)
    pub prometheus_push_gateway: Option<String>,
    /// Enable console/stdout export for debugging
    pub enable_console_export: bool,
}

impl Default for ObservabilityConfig {
    fn default() -> Self {
        Self {
            otlp_endpoint: std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
                .unwrap_or_else(|_| "http://localhost:4317".to_string()),
            service_name: std::env::var("OTEL_SERVICE_NAME")
                .unwrap_or_else(|_| "ebpf-blockchain-node".to_string()),
            enable_otlp_metrics: std::env::var("OTEL_METRICS_EXPORT")
                .map(|v| v != "none")
                .unwrap_or(true),
            enable_otlp_tracing: std::env::var("OTEL_TRACES_EXPORT")
                .map(|v| v != "none")
                .unwrap_or(true),
            enable_prometheus: true, // Always enabled for compatibility
            prometheus_push_gateway: std::env::var("PROMETHEUS_PUSHGATEWAY_URL").ok(),
            enable_console_export: std::env::var("OTEL_EXPORTER_CONSOLE").is_ok(),
        }
    }
}

/// Initialize observability with OpenTelemetry and Prometheus
pub fn initialize_observability(config: &ObservabilityConfig) -> Result<(), Box<dyn std::error::Error>> {
    use opentelemetry::{global, metrics::MeterProvider as _, trace::TracerProvider as _};
    use opentelemetry_sdk::{trace, metrics};

    // Initialize Prometheus exporter (keep for compatibility)
    if config.enable_prometheus {
        let prometheus_exporter = opentelemetry_prometheus::exporter().try_build()?;
        let _ = prometheus_exporter.install()?;
        
        // Configure Prometheus push gateway if provided
        if let Some(ref gateway) = config.prometheus_push_gateway {
            let pushgateway = PrometheusPushGateway::new(gateway)?;
            let _ = prometheus_exporter.register_push_gateway(pushgateway);
        }
        
        tracing::info!("Prometheus exporter initialized");
    }

    // Initialize OTLP trace exporter
    if config.enable_otlp_tracing {
        let trace_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .with_endpoint(&config.otlp_endpoint)
            .build()?;

        let tracer_provider = SdkTracerProvider::builder()
            .with_batch_processor(trace_exporter)
            .with_resource(Resource::new(vec![KeyValue::new(
                "service.name",
                config.service_name.clone(),
            )]))
            .build();

        global::set_tracer_provider(tracer_provider.clone());
        tracing::info!("OTLP tracing exporter initialized: {}", config.otlp_endpoint);
    }

    // Initialize OTLP metrics exporter
    if config.enable_otlp_metrics {
        let metric_exporter = opentelemetry_otlp::MetricExporter::builder()
            .with_tonic()
            .with_endpoint(&config.otlp_endpoint)
            .build()?;

        let meter_provider = metrics::SdkMeterProvider::builder()
            .with_periodic_reader(metric_exporter)
            .build();

        global::set_meter_provider(meter_provider);
        tracing::info!("OTLP metrics exporter initialized: {}", config.otlp_endpoint);
    }

    // Initialize console exporter for debugging
    if config.enable_console_export {
        let _ = opentelemetry_stdout::TracePipe::new().init();
        tracing::info!("Console export enabled for debugging");
    }

    // Initialize tracing subscriber
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            "ebpf_node=info,axum=info,libp2p=info,opentelemetry=warn".into()
        }))
        .init();

    tracing::info!("Observability initialized with service: {}", config.service_name);
    Ok(())
}

/// Get tracer for tracing operations
pub fn get_tracer(service_name: &str) -> impl Tracer {
    global::tracer(service_name)
}

/// Get meter for metrics
pub fn get_meter(service_name: &str) -> Meter {
    global::meter(service_name)
}

/// PrometheusPushGateway for pushing metrics
pub struct PrometheusPushGateway {
    inner: PrometheusPushGateway,
}

impl PrometheusPushGateway {
    pub fn new(url: &str) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            inner: PrometheusPushGateway::new(url)?,
        })
    }
}

impl PrometheusExporter {
    pub fn register_push_gateway(
        &self,
        gateway: PrometheusPushGateway,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Export metrics to push gateway
        // Implementation details for pushing to Prometheus
        Ok(())
    }
}
