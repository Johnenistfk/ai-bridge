mod api;
mod config;
mod models;
mod routes;
mod server;

use std::time::Instant;

use anyhow::Result;
use tokio::signal;
use tracing::info;

use crate::api::AiClient;
use crate::config::AppConfig;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub ai_client: AiClient,
    pub config: AppConfig,
    pub start_time: Instant,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Load configuration
    let config = AppConfig::load(None)?;

    // Initialize logging
    let log_level = config.system.log_level.clone();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(&log_level)),
        )
        .compact()
        .init();

    info!("AI Bridge Server v{}", env!("CARGO_PKG_VERSION"));
    info!("Log level: {}", log_level);

    // Create AI client
    let ai_client = AiClient::new(config.clone())?;

    // Log available providers
    let providers = ai_client.available_providers();
    if providers.is_empty() {
        tracing::warn!("No AI providers enabled! Enable at least one in config.toml to use chat endpoints");
    }
    for p in &providers {
        info!("Provider enabled: {} (model: {})", p.name, p.model);
    }

    // Build state
    let state = AppState {
        ai_client,
        config: config.clone(),
        start_time: Instant::now(),
    };

    // Build router
    let app = server::build_router(state);

    // Bind and serve
    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("🚀 Bridge server listening on http://{}", addr);
    info!(
        "Max concurrent requests: {}",
        config.server.max_concurrent_requests
    );

    // Serve with graceful shutdown
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("Server shut down gracefully");
    Ok(())
}

/// Wait for shutdown signal (Ctrl+C or SIGTERM)
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => info!("Received Ctrl+C, shutting down..."),
        _ = terminate => info!("Received SIGTERM, shutting down..."),
    }
}
