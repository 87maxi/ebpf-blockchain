//! OpenTelemetry configuration and initialization
//!
//! This module provides OpenTelemetry setup with support for multiple exporters:
//! - OTLP (gRPC/HTTP) for Jaeger, Tempo, SigNoz
//! - Prometheus for metrics
//! - Console for debugging

use std::sync::Arc;

use opentelemetry::{global, KeyValue};
use opentelemetry_otlp::{WithExportConfig};
use opentelemetry_sdk::{
    trace::{self, TracerProvider},
    metrics::{self, SdkMeterProvider},
    Resource,
};
use opentelemetry_prometheus::PrometheusExporter;
use opentelemetry_stdout::{TracePipe, MetricPipe};

use crate::observability::{ObservabilityConfig, PrometheusPushGateway};

/// Initialize OpenTelemetry with the given configuration
pub fn initialize_otlp(config: &ObservabilityConfig) -> Result<(), Box<dyn std::error::Error>> {
    // Configure Prometheus exporter (always enabled for compatibility)
    if config.enable_prometheus {
        configure_prometheus(config)?;
    }

    // Configure OTLP trace exporter
    if config.enable_otlp_tracing {
        configure_otlp_tracing(config)?;
    }

    // Configure OTLP metrics exporter
    if config.enable_otlp_metrics {
        configure_otlp_metrics(config)?;
    }

    // Configure console exporter for debugging
    if config.enable_console_export {
        configure_console_export()?;
    }

    Ok(())
}

/// Configure Prometheus exporter
fn configure_prometheus(config: &ObservabilityConfig) -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = opentelemetry_prometheus::exporter().with_namespace("ebpf_node");
    
    // Add custom prefix
    builder = builder.with_prefix("ebpf_");

    let exporter = builder.build()?;
    
    // Install the Prometheus collector
    exporter.install_simple()?;
    
    tracing::info!("Prometheus exporter configured at {}m", config.otlp_endpoint);

    // Register push gateway if configured
    if let Some(ref url) = config.prometheus_push_gateway {
        let _pushgateway = PrometheusPushGateway::new(url)?;
        tracing::info!("Prometheus push gateway configured at {}", url);
    }

    Ok(())
}

/// Configure OTLP trace exporter
fn configure_otlp_tracing(config: &ObservabilityConfig) -> Result<(), Box<dyn std::error::Error>> {
    let trace_exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_tonic()
        .with_endpoint(&config.otlp_endpoint)
        .with_protocol(opentelemetry_otlp::Protocol::Grpc)
        .build()?;

    let tracer_provider = TracerProvider::builder()
        .with_batch_processor(trace_exporter)
        .with_resource(Resource::new(vec![
            KeyValue::new("service.name", config.service_name.as_str()),
            KeyValue::new("telemetry.sdk.name", "opentelemetry"),
            KeyValue::new("telemetry.sdk.language", "rust"),
        ]))
        .build();

    // Set as global tracer provider
    let _ = tracer_provider.set_global_as_default();

    tracing::info!(
        "OTLP trace exporter initialized: {} (protocol: Grpc)",
        config.otlp_endpoint
    );

    Ok(())
}

/// Configure OTLP metrics exporter
fn configure_otlp_metrics(config: &ObservabilityConfig) -> Result<(), Box<dyn std::error::Error>> {
    let metric_exporter = opentelemetry_otlp::MetricExporter::builder()
        .with_tonic()
        .with_endpoint(&config.otlp_endpoint)
        .build()?;

    let meter_provider = SdkMeterProvider::builder()
        .with_reader(metrics::PeriodicReader::builder(metric_exporter).build())
        .build();

    // Set as global meter provider
    let _ = meter_provider.set_global_as_default();

    tracing::info!(
        "OTLP metrics exporter initialized: {} (protocol: Grpc)",
        config.otlp_endpoint
    );

    Ok(())
}

/// Configure console/stdout exporter for debugging
fn configure_console_export() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize stdout trace exporter
    let _ = TracePipe::new().init();
    
    // Initialize stdout metrics exporter
    let _ = MetricPipe::new().init();

    tracing::info!("Console/stdout export enabled for debugging");

    Ok(())
}

/// Get the current tracer
pub fn get_tracer(service_name: &str) -> trace::Tracer {
    global::tracer(service_name)
}

/// Get the current meter
pub fn get_meter(service_name: &str) -> opentelemetry::metrics::Meter {
    global::meter(service_name)
}

/// Create observability config from environment variables
pub fn config_from_env() -> ObservabilityConfig {
    ObservabilityConfig::default()
}

/// Validate observability configuration
pub fn validate_config(config: &ObservabilityConfig) -> Vec<String> {
    let mut warnings = Vec::new();

    // Check OTLP endpoint
    if config.otlp_endpoint.is_empty() {
        warnings.push("OTLP endpoint is empty, using default".to_string());
    }

    if config.otlp_endpoint.starts_with("http://") && config.enable_otlp_metrics {
        warnings.push("OTLP endpoint uses HTTP, consider using HTTPS for production".to_string());
    }

    // Check service name
    if config.service_name.is_empty() {
        warnings.push("Service name is empty, using default".to_string());
    }

    // Check if any exporter is enabled
    if !config.enable_prometheus && !config.enable_otlp_metrics && !config.enable_otlp_tracing {
        warnings.push("No exporters enabled, observability will not work".to_string());
    }

    warnings
}
