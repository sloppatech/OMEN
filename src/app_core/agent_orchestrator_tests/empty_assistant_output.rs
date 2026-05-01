use super::*;
use crate::app_core::bus::EventBus;
use crate::app_core::events::{AppEvent, DomainEvent};
use crate::app_core::interfaces::{DomainError, Indexer, LlmProvider, StorageRepo, StreamEvent};
use crate::config::Config;
use crate::llm::Message;
use async_trait::async_trait;
use std::sync::Arc;

enum EmptyMode {
    DoneEmpty,
    StopEmpty,
}

struct MockLlmEmptyAssistant {
    mode: EmptyMode,
}

#[async_trait]
impl LlmProvider for MockLlmEmptyAssistant {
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
        match self.mode {
            EmptyMode::DoneEmpty => {
                let _ = sender.send(StreamEvent::Done(Some(String::new()))).await;
            }
            EmptyMode::StopEmpty => {
                let _ = sender
                    .send(StreamEvent::Stop(None, "stop".to_string()))
                    .await;
            }
        }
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

fn make_session(cfg: &Config) -> Arc<tokio::sync::Mutex<crate::agent::session::Session>> {
    let tools = Arc::new(crate::agent::tools::ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    ));

    Arc::new(tokio::sync::Mutex::new(
        crate::agent::session::Session::new(
            crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm.clone()),
            "sys".to_string(),
            tools,
            Arc::new(parking_lot::Mutex::new(None)),
            50,
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        ),
    ))
}

#[tokio::test]
async fn empty_done_completion_falls_back_to_visible_assistant_message() {
    let cfg = Config::default();
    let session = make_session(&cfg);
    let llm: Arc<dyn LlmProvider> = Arc::new(MockLlmEmptyAssistant {
        mode: EmptyMode::DoneEmpty,
    });
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let _indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let event_bus = Arc::new(EventBus::new(64));
    let mut rx = event_bus.subscribe();

    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "hello".to_string(),
            turn_context: None,
        },
        session.clone(),
        llm,
        storage,
        event_bus.clone(),
        cfg.security.clone(),
        cfg.clone(),
    )
    .await
    .unwrap();

    let mut saw_done = false;
    let mut saw_turn_complete = false;
    while let Ok(e) = rx.try_recv() {
        match e {
            AppEvent::Domain(DomainEvent::MessageDone(Some(content)))
                if content.contains("completed without emitting assistant text") =>
            {
                saw_done = true;
            }
            AppEvent::Domain(DomainEvent::AgentTurnComplete) => saw_turn_complete = true,
            _ => {}
        }
    }

    assert!(saw_done);
    assert!(saw_turn_complete);

    let guard = session.lock().await;
    let assistant = guard
        .history
        .iter()
        .rev()
        .find(|m| m.role == "assistant")
        .expect("assistant fallback");
    assert!(assistant
        .content
        .contains("completed without emitting assistant text"));
}

#[tokio::test]
async fn empty_stop_completion_falls_back_to_visible_assistant_message() {
    let cfg = Config::default();
    let session = make_session(&cfg);
    let llm: Arc<dyn LlmProvider> = Arc::new(MockLlmEmptyAssistant {
        mode: EmptyMode::StopEmpty,
    });
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let _indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let event_bus = Arc::new(EventBus::new(64));
    let mut rx = event_bus.subscribe();

    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "hello".to_string(),
            turn_context: None,
        },
        session.clone(),
        llm,
        storage,
        event_bus.clone(),
        cfg.security.clone(),
        cfg.clone(),
    )
    .await
    .unwrap();

    let mut saw_stop = false;
    let mut saw_turn_complete = false;
    while let Ok(e) = rx.try_recv() {
        match e {
            AppEvent::Domain(DomainEvent::MessageStop {
                content: Some(content),
                reason,
            }) if reason == "stop" && content.contains("ended the turn without assistant text") => {
                saw_stop = true;
            }
            AppEvent::Domain(DomainEvent::AgentTurnComplete) => saw_turn_complete = true,
            _ => {}
        }
    }

    assert!(saw_stop);
    assert!(saw_turn_complete);

    let guard = session.lock().await;
    let assistant = guard
        .history
        .iter()
        .rev()
        .find(|m| m.role == "assistant")
        .expect("assistant fallback");
    assert!(assistant
        .content
        .contains("ended the turn without assistant text"));
}
