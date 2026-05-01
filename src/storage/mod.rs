pub mod postgres;
pub mod sqlite;

use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::llm::Message;

#[async_trait]
pub trait Storage: Send + Sync {
    async fn create_session(&self, name: &str, model: &str) -> Result<String>;
    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<()>;
    async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>>;
    async fn list_sessions(&self) -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>>;
    async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>>;
    async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<()>;
    async fn delete_session(&self, session_id: &str) -> Result<()>;
    async fn rename_session(&self, session_id: &str, name: &str) -> Result<()>;
}

pub use sqlite::SqliteStorage;
