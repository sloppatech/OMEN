use crate::llm::Message;
#[allow(dead_code)]
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::mpsc;

#[derive(Debug)]
pub enum DomainError {
    Retryable(String),
    Fatal(String),
    InvalidInput(String),
    NotFound(String),
    ConnectionFailed(String),
    SerializationError(String),
}

impl std::fmt::Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DomainError::Retryable(msg) => write!(f, "Retryable: {}", msg),
            DomainError::Fatal(msg) => write!(f, "Fatal: {}", msg),
            DomainError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            DomainError::NotFound(msg) => write!(f, "Not found: {}", msg),
            DomainError::ConnectionFailed(msg) => write!(f, "Connection failed: {}", msg),
            DomainError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
        }
    }
}

impl std::error::Error for DomainError {}

impl From<anyhow::Error> for DomainError {
    fn from(err: anyhow::Error) -> Self {
        DomainError::Fatal(err.to_string())
    }
}

pub enum StreamEvent {
    Chunk(String),
    Done(Option<String>),
    Stop(Option<String>, String), // Content, FinishReason
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LlmModelInfo {
    pub id: String,
    /// Number of loaded instances as reported by the provider (0 == not loaded).
    pub loaded_instances: usize,
}

#[async_trait]
pub trait LlmProvider: Send + Sync + std::any::Any {
    /// Whether the provider supports out-of-band model management (load/unload + loaded instance inventory).
    /// Default assumes LM Studio semantics.
    fn supports_model_management(&self) -> bool {
        true
    }

    /// Current sampling temperature, if the provider exposes it.
    fn sampling_temperature(&self) -> Option<f32> {
        None
    }

    /// Set sampling temperature for subsequent requests (best-effort; may be a no-op).
    fn set_sampling_temperature(&self, _temperature: f32) {}

    async fn list_models(&self) -> Result<Vec<String>, DomainError>;
    async fn list_model_inventory(&self) -> Result<Vec<LlmModelInfo>, DomainError>;
    async fn chat_complete(
        &self,
        messages: Vec<Message>,
        tools: Vec<Value>,
    ) -> Result<Value, DomainError>;
    async fn chat_complete_with_sampling(
        &self,
        _messages: Vec<Message>,
        _tools: Vec<Value>,
        _temperature: f32,
    ) -> Result<Value, DomainError> {
        Err(DomainError::InvalidInput(
            "Provider does not support per-request sampling overrides".to_string(),
        ))
    }
    async fn chat_complete_stream(
        &self,
        messages: Vec<Message>,
        tools: Vec<Value>,
        sender: mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError>;
    async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError>;
    async fn load_model(
        &self,
        model_id: &str,
        context_length: Option<usize>,
    ) -> Result<(), DomainError>;
    async fn unload_model(&self, model_id: &str) -> Result<(), DomainError>;
}

#[async_trait]
pub trait StorageRepo: Send + Sync {
    async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError>;
    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError>;
    async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError>;
    async fn list_sessions(
        &self,
    ) -> Result<
        Vec<(
            String,
            String,
            chrono::DateTime<chrono::Utc>,
            Option<String>,
        )>,
        DomainError,
    >;
    async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>, DomainError>;
    async fn save_session_summary(
        &self,
        session_id: &str,
        summary: &str,
    ) -> Result<(), DomainError>;
    async fn delete_session(&self, session_id: &str) -> Result<(), DomainError>;
    async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError>;
}

#[async_trait]
pub trait Indexer: Send + Sync {
    async fn index_codebase(&self) -> Result<(), DomainError>;
    async fn search_codebase(&self, query: &str, limit: usize) -> Result<Vec<String>, DomainError>;
    async fn search_symbol(&self, name: &str) -> Result<Vec<String>, DomainError>;
    async fn generate_repo_map(&self) -> Result<String, DomainError>;
    fn is_indexed(&self) -> bool;
}

#[async_trait]
pub trait HealthLogRepo: Send + Sync {
    async fn tail_audit_log(
        &self,
        max_lines: usize,
    ) -> Result<Vec<crate::app_core::health_logs::AuditLogLine>, DomainError>;
}
