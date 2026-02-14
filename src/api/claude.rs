use anyhow::Result;
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info};

use crate::config::ClaudeConfig;
use crate::models::messages::{ChatMessage, ChatResponse};

/// Claude API request format
#[derive(Debug, Serialize)]
struct ClaudeRequest {
    model: String,
    max_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    messages: Vec<ClaudeMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ClaudeMessage {
    role: String,
    content: String,
}

/// Claude API response format
#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    id: String,
    content: Vec<ClaudeContent>,
    model: String,
    stop_reason: Option<String>,
    usage: Option<ClaudeUsage>,
}

#[derive(Debug, Deserialize)]
struct ClaudeContent {
    #[serde(rename = "type")]
    content_type: String,
    text: String,
}

#[derive(Debug, Deserialize)]
struct ClaudeUsage {
    input_tokens: u32,
    output_tokens: u32,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct ClaudeError {
    #[serde(rename = "type")]
    error_type: String,
    error: ClaudeErrorDetail,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct ClaudeErrorDetail {
    #[serde(rename = "type")]
    error_type: String,
    message: String,
}

/// Send a chat request to Claude API
pub async fn chat(
    client: &reqwest::Client,
    config: &ClaudeConfig,
    messages: &[ChatMessage],
    max_tokens: Option<u32>,
    temperature: Option<f32>,
) -> Result<ChatResponse> {
    let url = format!("{}/messages", config.base_url);

    // Extract system message if present (Claude handles it separately)
    let system_msg = messages
        .iter()
        .find(|m| m.role == "system")
        .map(|m| m.content.clone());

    let claude_messages: Vec<ClaudeMessage> = messages
        .iter()
        .filter(|m| m.role != "system")
        .map(|m| ClaudeMessage {
            role: m.role.clone(),
            content: m.content.clone(),
        })
        .collect();

    let request = ClaudeRequest {
        model: config.model.clone(),
        max_tokens: max_tokens.unwrap_or(config.max_tokens),
        system: system_msg,
        messages: claude_messages,
        temperature: Some(temperature.unwrap_or(config.temperature)),
    };

    debug!("Sending request to Claude: model={}", request.model);

    let response = client
        .post(&url)
        .header("x-api-key", &config.api_key)
        .header("anthropic-version", "2023-06-01")
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await?;

    let status = response.status();

    if !status.is_success() {
        let error_text = response.text().await.unwrap_or_default();
        if let Ok(api_error) = serde_json::from_str::<ClaudeError>(&error_text) {
            error!("Claude API error: {}", api_error.error.message);
            anyhow::bail!(
                "Claude API error ({}): {}",
                status,
                api_error.error.message
            );
        }
        anyhow::bail!("Claude API error ({}): {}", status, error_text);
    }

    let api_response: ClaudeResponse = response.json().await?;

    let content = api_response
        .content
        .iter()
        .filter(|c| c.content_type == "text")
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    let usage = api_response.usage.as_ref();

    info!(
        "Claude response: id={}, input_tokens={}, output_tokens={}",
        api_response.id,
        usage.map(|u| u.input_tokens).unwrap_or(0),
        usage.map(|u| u.output_tokens).unwrap_or(0),
    );

    Ok(ChatResponse {
        content,
        provider: "claude".to_string(),
        model: api_response.model,
        finish_reason: api_response.stop_reason,
        usage_prompt_tokens: usage.map(|u| u.input_tokens),
        usage_completion_tokens: usage.map(|u| u.output_tokens),
        request_id: Some(api_response.id),
    })
}
