use super::*;
use crate::app_core::bus::EventBus;
use crate::app_core::events::{AppEvent, DomainEvent};
use crate::app_core::interfaces::{DomainError, Indexer, LlmProvider, StorageRepo, StreamEvent};
use crate::config::Config;
use crate::llm::Message;
use async_trait::async_trait;
use std::sync::Arc;

struct MockLlm;

#[async_trait]
impl LlmProvider for MockLlm {
    async fn list_models(&self) -> Result<Vec<String>, DomainError> {
        Ok(Vec::new())
    }
    async fn list_model_inventory(
        &self,
    ) -> Result<Vec<crate::app_core::interfaces::LlmModelInfo>, DomainError> {
        Ok(Vec::new())
    }
    async fn chat_complete(
        &self,
        _messages: Vec<Message>,
        _tools: Vec<serde_json::Value>,
    ) -> Result<serde_json::Value, DomainError> {
        Ok(serde_json::json!({"choices":[{"message":{"content":""}}]}))
    }
    async fn chat_complete_stream(
        &self,
        _messages: Vec<Message>,
        _tools: Vec<serde_json::Value>,
        sender: tokio::sync::mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError> {
        let payload = serde_json::json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "id": "tc-1",
                        "type": "function",
                        "function": {
                            "name": "read_file",
                            "arguments": "{\"path\":\"Cargo.toml\"}"
                        }
                    }]
                }
            }]
        });
        let _ = sender
            .send(StreamEvent::Stop(
                Some(payload.to_string()),
                "tool_calls".to_string(),
            ))
            .await;
        Ok(())
    }
    async fn embeddings(&self, _model: &str, _input: &str) -> Result<Vec<f32>, DomainError> {
        Ok(Vec::new())
    }
    async fn load_model(
        &self,
        _model_id: &str,
        _context_length: Option<usize>,
    ) -> Result<(), DomainError> {
        Ok(())
    }
    async fn unload_model(&self, _model_id: &str) -> Result<(), DomainError> {
        Ok(())
    }
}

struct MockStorage;

#[async_trait]
impl StorageRepo for MockStorage {
    async fn create_session(&self, _name: &str, _model: &str) -> Result<String, DomainError> {
        Ok("s".to_string())
    }
    async fn save_message(&self, _session_id: &str, _msg: &Message) -> Result<(), DomainError> {
        Ok(())
    }
    async fn load_session_history(&self, _session_id: &str) -> Result<Vec<Message>, DomainError> {
        Ok(Vec::new())
    }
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
    > {
        Ok(Vec::new())
    }
    async fn load_session_summary(&self, _session_id: &str) -> Result<Option<String>, DomainError> {
        Ok(None)
    }
    async fn save_session_summary(
        &self,
        _session_id: &str,
        _summary: &str,
    ) -> Result<(), DomainError> {
        Ok(())
    }
    async fn delete_session(&self, _session_id: &str) -> Result<(), DomainError> {
        Ok(())
    }
    async fn rename_session(&self, _session_id: &str, _name: &str) -> Result<(), DomainError> {
        Ok(())
    }
}

struct MockIndexer;

#[async_trait]
impl Indexer for MockIndexer {
    async fn index_codebase(&self) -> Result<(), DomainError> {
        Ok(())
    }
    async fn search_codebase(
        &self,
        _query: &str,
        _limit: usize,
    ) -> Result<Vec<String>, DomainError> {
        Ok(Vec::new())
    }
    async fn search_symbol(&self, _name: &str) -> Result<Vec<String>, DomainError> {
        Ok(Vec::new())
    }
    async fn generate_repo_map(&self) -> Result<String, DomainError> {
        Ok(String::new())
    }
    fn is_indexed(&self) -> bool {
        true
    }
}

#[tokio::test]
async fn emits_tool_calls_proposed_when_llm_stops_for_tool_calls() {
    let cfg = Config::default();
    let tools = Arc::new(crate::agent::tools::ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    ));
    let session = Arc::new(tokio::sync::Mutex::new(
        crate::agent::session::Session::new(
            crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm.clone()),
            "sys".to_string(),
            tools,
            Arc::new(parking_lot::Mutex::new(None)),
            50,
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        ),
    ));

    let llm: Arc<dyn LlmProvider> = Arc::new(MockLlm);
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let _ = indexer;

    let event_bus = Arc::new(EventBus::new(64));
    let mut rx = event_bus.subscribe();

    let security = cfg.security.clone();
    let config = cfg.clone();
    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "hi".to_string(),
            turn_context: None,
        },
        session,
        llm,
        storage,
        event_bus.clone(),
        security,
        config,
    )
    .await
    .unwrap();

    let mut proposed: Option<Vec<ToolCall>> = None;
    while let Ok(e) = rx.try_recv() {
        if let AppEvent::Domain(DomainEvent::ToolCallsProposed { session_id, calls }) = e {
            assert_eq!(session_id, "s");
            proposed = Some(calls);
        }
    }

    let calls = proposed.expect("expected ToolCallsProposed");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].name, "read_file");
    assert_eq!(calls[0].id, "tc-1");
    assert_eq!(calls[0].arguments["path"], "Cargo.toml");
}
