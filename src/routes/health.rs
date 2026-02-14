use axum::{extract::State, Json};
use tracing::debug;

use crate::models::messages::HealthResponse;
use crate::AppState;

/// GET /api/health - Health check endpoint
pub async fn health_handler(
    State(state): State<AppState>,
) -> Json<HealthResponse> {
    let uptime = state.start_time.elapsed().as_secs();
    let providers = state.ai_client.available_providers();

    // Get memory usage (Linux-specific, lightweight)
    let memory_mb = get_memory_usage_mb();

    debug!("Health check: uptime={}s, providers={}", uptime, providers.len());

    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_secs: uptime,
        providers,
        memory_usage_mb: memory_mb,
    })
}

/// Get current process memory usage in MB (Linux)
fn get_memory_usage_mb() -> Option<f64> {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("VmRSS:"))
                .and_then(|line| {
                    line.split_whitespace()
                        .nth(1)
                        .and_then(|kb| kb.parse::<f64>().ok())
                        .map(|kb| kb / 1024.0)
                })
        })
}
