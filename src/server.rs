use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
    Json, Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::warn;

use crate::models::messages::ApiError;
use crate::routes;
use crate::AppState;

/// Build the HTTP router with all routes and middleware
pub fn build_router(state: AppState) -> Router {
    let api_routes = Router::new()
        // Health (no auth required)
        .route("/health", get(routes::health::health_handler))
        // Chat endpoints (auth required)
        .route("/chat", post(routes::chat::chat_handler))
        .route("/chat/openai", post(routes::chat::chat_openai_handler))
        .route("/chat/claude", post(routes::chat::chat_claude_handler));

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .nest("/api", api_routes)
        .route("/", get(root_handler))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Root endpoint - basic info
async fn root_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "AI Bridge Server",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "Lightweight bridge between local machines and AI APIs",
        "endpoints": {
            "health": "GET /api/health",
            "chat": "POST /api/chat",
            "chat_openai": "POST /api/chat/openai",
            "chat_claude": "POST /api/chat/claude",
        }
    }))
}

/// Authentication middleware - validates bridge API key
async fn auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, (StatusCode, Json<ApiError>)> {
    let path = request.uri().path();

    // Skip auth for health check and root
    if path == "/api/health" || path == "/" {
        return Ok(next.run(request).await);
    }

    // Check for API key in Authorization header
    let api_key = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    // Also check X-API-Key header as alternative
    let api_key = api_key.or_else(|| {
        headers
            .get("X-API-Key")
            .and_then(|v| v.to_str().ok())
    });

    match api_key {
        Some(key) if key == state.config.security.bridge_api_key => {
            Ok(next.run(request).await)
        }
        Some(_) => {
            warn!("Invalid API key from request to {}", path);
            Err((
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    error: "Invalid API key".to_string(),
                    code: "unauthorized".to_string(),
                }),
            ))
        }
        None => {
            warn!("Missing API key from request to {}", path);
            Err((
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    error: "API key required. Use Authorization: Bearer <key> or X-API-Key header".to_string(),
                    code: "unauthorized".to_string(),
                }),
            ))
        }
    }
}
