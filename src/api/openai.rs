use anyhow::Result;
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info};

use crate::config::OpenAIConfig;
use crate::models::messages::{ChatMessage, ChatResponse};

/// OpenAI API request format
#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    max_tokens: u32,
    temperature: f32,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

/// OpenAI API response format
#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    id: String,
    choices: Vec<OpenAIChoice>,
    usage: Option<OpenAIUsage>,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct OpenAIError {
    error: OpenAIErrorDetail,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct OpenAIErrorDetail {
    message: String,
    #[serde(rename = "type")]
    error_type: Option<String>,
}

/// Send a chat request to OpenAI API
pub async fn chat(
    client: &reqwest::Client,
    config: &OpenAIConfig,
    messages: &[ChatMessage],
    max_tokens: Option<u32>,
    temperature: Option<f32>,
) -> Result<ChatResponse> {
    let url = format!("{}/chat/completions", config.base_url);

    let openai_messages: Vec<OpenAIMessage> = messages
        .iter()
        .map(|m| OpenAIMessage {
            role: m.role.clone(),
            content: m.content.clone(),
        })
        .collect();

    let request = OpenAIRequest {
        model: config.model.clone(),
        messages: openai_messages,
        max_tokens: max_tokens.unwrap_or(config.max_tokens),
        temperature: temperature.unwrap_or(config.temperature),
        stream: false,
    };

    debug!("Sending request to OpenAI: model={}", request.model);

    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await?;

    let status = response.status();

    if !status.is_success() {
        let error_text = response.text().await.unwrap_or_default();
        if let Ok(api_error) = serde_json::from_str::<OpenAIError>(&error_text) {
            error!("OpenAI API error: {}", api_error.error.message);
            anyhow::bail!("OpenAI API error ({}): {}", status, api_error.error.message);
        }
        anyhow::bail!("OpenAI API error ({}): {}", status, error_text);
    }

    let api_response: OpenAIResponse = response.json().await?;

    let choice = api_response
        .choices
        .first()
        .ok_or_else(|| anyhow::anyhow!("No response choices from OpenAI"))?;

    let usage = api_response.usage.as_ref();

    info!(
        "OpenAI response: id={}, tokens={}",
        api_response.id,
        usage.map(|u| u.total_tokens).unwrap_or(0)
    );

    Ok(ChatResponse {
        content: choice.message.content.clone(),
        provider: "openai".to_string(),
        model: request.model,
        finish_reason: choice.finish_reason.clone(),
        usage_prompt_tokens: usage.map(|u| u.prompt_tokens),
        usage_completion_tokens: usage.map(|u| u.completion_tokens),
        request_id: Some(api_response.id),
    })
}
