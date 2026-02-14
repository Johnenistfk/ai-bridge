pub mod openai;
pub mod claude;

use anyhow::Result;
use crate::models::messages::{ChatRequest, ChatResponse, Provider};
use crate::config::AppConfig;

/// Unified API client that dispatches to the correct provider
#[derive(Clone)]
pub struct AiClient {
    http: reqwest::Client,
    config: AppConfig,
}

impl AiClient {
    pub fn new(config: AppConfig) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.server.request_timeout_secs))
            .pool_max_idle_per_host(2)  // Keep connections low for weak machine
            .build()?;

        Ok(Self { http, config })
    }

    /// Send a chat request to the specified provider
    pub async fn chat(&self, request: &ChatRequest) -> Result<ChatResponse> {
        let provider = request.provider.clone().unwrap_or_else(|| {
            self.config
                .get_default_provider()
                .unwrap_or("claude")
                .to_string()
        });

        match provider.as_str() {
            "openai" | "gpt" => {
                if !self.config.openai.enabled {
                    anyhow::bail!("OpenAI provider is not enabled in config");
                }
                openai::chat(&self.http, &self.config.openai, &request.messages, request.max_tokens, request.temperature).await
            }
            "claude" | "anthropic" => {
                if !self.config.claude.enabled {
                    anyhow::bail!("Claude provider is not enabled in config");
                }
                claude::chat(&self.http, &self.config.claude, &request.messages, request.max_tokens, request.temperature).await
            }
            other => anyhow::bail!("Unknown provider: {}", other),
        }
    }

    /// List available providers
    pub fn available_providers(&self) -> Vec<Provider> {
        let mut providers = Vec::new();
        if self.config.openai.enabled {
            providers.push(Provider {
                name: "openai".to_string(),
                model: self.config.openai.model.clone(),
                enabled: true,
            });
        }
        if self.config.claude.enabled {
            providers.push(Provider {
                name: "claude".to_string(),
                model: self.config.claude.model.clone(),
                enabled: true,
            });
        }
        providers
    }
}
