use axum::{extract::State, http::StatusCode, Json};
use tracing::{error, info};

use crate::models::messages::{ApiError, ChatMessage, ChatRequest, ChatResponse};
use crate::AppState;

/// POST /api/chat - Send a message to AI
pub async fn chat_handler(
    State(state): State<AppState>,
    Json(mut request): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, Json<ApiError>)> {
    info!(
        "Chat request: provider={:?}, messages={}",
        request.provider,
        request.messages.len()
    );

    // If system_prompt is provided, prepend it as a system message
    if let Some(system_prompt) = request.system_prompt.take() {
        request.messages.insert(
            0,
            ChatMessage {
                role: "system".to_string(),
                content: system_prompt,
            },
        );
    }

    match state.ai_client.chat(&request).await {
        Ok(response) => {
            info!(
                "Chat response: provider={}, tokens={:?}",
                response.provider, response.usage_completion_tokens
            );
            Ok(Json(response))
        }
        Err(e) => {
            error!("Chat error: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError {
                    error: e.to_string(),
                    code: "ai_error".to_string(),
                }),
            ))
        }
    }
}

/// POST /api/chat/openai - Force OpenAI provider
pub async fn chat_openai_handler(
    State(state): State<AppState>,
    Json(mut request): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, Json<ApiError>)> {
    request.provider = Some("openai".to_string());
    chat_handler(State(state), Json(request)).await
}

/// POST /api/chat/claude - Force Claude provider
pub async fn chat_claude_handler(
    State(state): State<AppState>,
    Json(mut request): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, Json<ApiError>)> {
    request.provider = Some("claude".to_string());
    chat_handler(State(state), Json(request)).await
}
