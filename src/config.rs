use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use anyhow::{Context, Result};

/// Main configuration structure
/// All sensitive data stays in config.toml (gitignored)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub openai: OpenAIConfig,
    pub claude: ClaudeConfig,
    pub system: SystemConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Host to bind to (use 0.0.0.0 for LAN access)
    pub host: String,
    /// Port for the bridge server
    pub port: u16,
    /// Max concurrent requests (keep low for weak machine)
    pub max_concurrent_requests: usize,
    /// Request timeout in seconds
    pub request_timeout_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIConfig {
    pub enabled: bool,
    pub api_key: String,
    pub model: String,
    /// Base URL (allows custom endpoints)
    pub base_url: String,
    pub max_tokens: u32,
    pub temperature: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeConfig {
    pub enabled: bool,
    pub api_key: String,
    pub model: String,
    pub base_url: String,
    pub max_tokens: u32,
    pub temperature: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemConfig {
    /// Allowed IPs that can connect to the bridge
    pub allowed_ips: Vec<String>,
    /// Log level: trace, debug, info, warn, error
    pub log_level: String,
    /// Path to store conversation history (optional)
    pub history_path: Option<String>,
    /// Max history entries to keep in memory
    pub max_history_entries: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// API key required to access the bridge (shared secret between machines)
    pub bridge_api_key: String,
    /// Admin password for the main machine (for sudo commands)
    pub admin_password: Option<String>,
}

impl AppConfig {
    /// Load configuration from file
    pub fn load(path: Option<&str>) -> Result<Self> {
        let config_path = Self::resolve_config_path(path);

        if !config_path.exists() {
            anyhow::bail!(
                "Config file not found at: {}\nCopy config.example.toml to config.toml and fill in your keys.",
                config_path.display()
            );
        }

        let content = fs::read_to_string(&config_path)
            .with_context(|| format!("Failed to read config file: {}", config_path.display()))?;

        let config: AppConfig = toml::from_str(&content)
            .with_context(|| "Failed to parse config.toml - check the format")?;

        config.validate()?;
        Ok(config)
    }

    /// Resolve config file path
    fn resolve_config_path(path: Option<&str>) -> PathBuf {
        if let Some(p) = path {
            PathBuf::from(p)
        } else if let Ok(p) = std::env::var("AI_BRIDGE_CONFIG") {
            PathBuf::from(p)
        } else {
            PathBuf::from("config.toml")
        }
    }

    /// Validate configuration
    fn validate(&self) -> Result<()> {
        if self.openai.enabled && self.openai.api_key.is_empty() {
            anyhow::bail!("OpenAI is enabled but api_key is empty");
        }
        if self.claude.enabled && self.claude.api_key.is_empty() {
            anyhow::bail!("Claude is enabled but api_key is empty");
        }
        if self.security.bridge_api_key.is_empty() {
            anyhow::bail!("bridge_api_key cannot be empty - this secures your bridge");
        }
        if self.server.port == 0 {
            anyhow::bail!("Server port must be > 0");
        }
        Ok(())
    }

    /// Get the provider to use (prefers Claude, falls back to OpenAI)
    pub fn get_default_provider(&self) -> Option<&str> {
        if self.claude.enabled {
            Some("claude")
        } else if self.openai.enabled {
            Some("openai")
        } else {
            None
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 8390,
                max_concurrent_requests: 4,
                request_timeout_secs: 120,
            },
            openai: OpenAIConfig {
                enabled: false,
                api_key: String::new(),
                model: "gpt-4o".to_string(),
                base_url: "https://api.openai.com/v1".to_string(),
                max_tokens: 4096,
                temperature: 0.7,
            },
            claude: ClaudeConfig {
                enabled: false,
                api_key: String::new(),
                model: "claude-sonnet-4-20250514".to_string(),
                base_url: "https://api.anthropic.com/v1".to_string(),
                max_tokens: 4096,
                temperature: 0.7,
            },
            system: SystemConfig {
                allowed_ips: vec!["127.0.0.1".to_string(), "192.168.0.0/24".to_string()],
                log_level: "info".to_string(),
                history_path: Some("./history".to_string()),
                max_history_entries: 100,
            },
            security: SecurityConfig {
                bridge_api_key: String::new(),
                admin_password: None,
            },
        }
    }
}
