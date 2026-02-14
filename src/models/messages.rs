use serde::{Deserialize, Serialize};

/// A single message in a conversation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Role: "system", "user", or "assistant"
    pub role: String,
    /// Message content
    pub content: String,
}

/// Incoming chat request from the main machine
#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    /// List of messages (conversation history)
    pub messages: Vec<ChatMessage>,
    /// Provider to use: "openai", "claude" (optional, uses default)
    pub provider: Option<String>,
    /// Override max tokens (optional)
    pub max_tokens: Option<u32>,
    /// Override temperature (optional)
    pub temperature: Option<f32>,
    /// Context about what the assistant should do (optional, added as system message)
    pub system_prompt: Option<String>,
}

/// Response from the AI provider
#[derive(Debug, Serialize)]
pub struct ChatResponse {
    /// The AI's response text
    pub content: String,
    /// Which provider answered
    pub provider: String,
    /// Model used
    pub model: String,
    /// Why the response ended
    pub finish_reason: Option<String>,
    /// Token usage
    pub usage_prompt_tokens: Option<u32>,
    pub usage_completion_tokens: Option<u32>,
    /// Request ID from the provider
    pub request_id: Option<String>,
}

/// Provider info
#[derive(Debug, Serialize)]
pub struct Provider {
    pub name: String,
    pub model: String,
    pub enabled: bool,
}

/// Health check response
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub uptime_secs: u64,
    pub providers: Vec<Provider>,
    pub memory_usage_mb: Option<f64>,
}

/// Generic API error response
#[derive(Debug, Serialize)]
pub struct ApiError {
    pub error: String,
    pub code: String,
}

/// Request to execute a system command on the main machine
/// (This will be sent FROM the bridge TO the main machine)
#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct SystemCommandRequest {
    /// The command to execute
    pub command: String,
    /// Arguments
    pub args: Vec<String>,
    /// Whether this requires sudo
    pub requires_sudo: bool,
    /// Working directory (optional)
    pub working_dir: Option<String>,
}

/// Response from system command execution
#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct SystemCommandResponse {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}

/// Request to register the main machine with the bridge
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct RegisterMachineRequest {
    pub machine_name: String,
    pub machine_ip: String,
    pub capabilities: Vec<String>,
}
