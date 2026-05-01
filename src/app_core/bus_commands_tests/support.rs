use super::*;
use crate::app_core::interfaces::HealthLogRepo;
use crate::app_core::interfaces::{Indexer, LlmProvider, StorageRepo, StreamEvent};
use crate::llm::Message;
use async_trait::async_trait;
use chrono::Utc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::time::Duration;

pub struct MockHealthLogs {
    pub lines: Arc<std::sync::Mutex<Vec<crate::app_core::health_logs::AuditLogLine>>>,
}

#[async_trait]
impl HealthLogRepo for MockHealthLogs {
    async fn tail_audit_log(
        &self,
        max_lines: usize,
    ) -> Result<Vec<crate::app_core::health_logs::AuditLogLine>, DomainError> {
        let max_lines = max_lines.max(1);
        let guard = self.lines.lock().unwrap();
        if guard.len() <= max_lines {
            return Ok(guard.clone());
        }
        Ok(guard[guard.len() - max_lines..].to_vec())
    }
}

pub struct MockLlm {
    pub loaded: Arc<AtomicBool>,
    pub stream_calls: Arc<AtomicUsize>,
    pub load_calls: Arc<AtomicUsize>,
    pub load_delay_ms: u64,
    pub inventory_reflects_loaded: bool,
    pub last_model_id: Arc<std::sync::Mutex<String>>,
}

#[async_trait]
impl LlmProvider for MockLlm {
    async fn list_models(&self) -> Result<Vec<String>, DomainError> {
        Ok(vec![self.last_model_id.lock().unwrap().clone()])
    }
    async fn list_model_inventory(
        &self,
    ) -> Result<Vec<crate::app_core::interfaces::LlmModelInfo>, DomainError> {
        let loaded_instances =
            if self.inventory_reflects_loaded && self.loaded.load(Ordering::SeqCst) {
                1
            } else {
                0
            };
        Ok(vec![crate::app_core::interfaces::LlmModelInfo {
            id: self.last_model_id.lock().unwrap().clone(),
            loaded_instances,
        }])
    }
    async fn chat_complete(
        &self,
        _messages: Vec<Message>,
        _tools: Vec<serde_json::Value>,
    ) -> Result<serde_json::Value, DomainError> {
        Ok(serde_json::json!({"choices": [{"message": {"content": "mock"}}]}))
    }
    async fn chat_complete_stream(
        &self,
        _messages: Vec<Message>,
        _tools: Vec<serde_json::Value>,
        sender: tokio::sync::mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError> {
        self.stream_calls.fetch_add(1, Ordering::SeqCst);
        let _ = sender.send(StreamEvent::Chunk("Hello".to_string())).await;
        let _ = sender
            .send(StreamEvent::Done(Some("Hello world".to_string())))
            .await;
        Ok(())
    }
    async fn embeddings(&self, _model: &str, _input: &str) -> Result<Vec<f32>, DomainError> {
        Ok(vec![0.0])
    }
    async fn load_model(
        &self,
        model_id: &str,
        _context_length: Option<usize>,
    ) -> Result<(), DomainError> {
        self.load_calls.fetch_add(1, Ordering::SeqCst);
        if self.load_delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(self.load_delay_ms)).await;
        }
        *self.last_model_id.lock().unwrap() = model_id.to_string();
        self.loaded.store(true, Ordering::SeqCst);
        Ok(())
    }
    async fn unload_model(&self, _model_id: &str) -> Result<(), DomainError> {
        self.loaded.store(false, Ordering::SeqCst);
        Ok(())
    }
}

pub struct MockStorage {
    pub sessions:
        Arc<std::sync::Mutex<Vec<(String, String, chrono::DateTime<Utc>, Option<String>)>>>,
    pub messages: Arc<std::sync::Mutex<Vec<(String, String)>>>,
}

#[async_trait]
impl StorageRepo for MockStorage {
    async fn create_session(&self, name: &str, _model: &str) -> Result<String, DomainError> {
        let id = format!("sess-{}", name);
        self.sessions.lock().unwrap().push((
            id.clone(),
            "m".to_string(),
            Utc::now(),
            Some(name.to_string()),
        ));
        Ok(id)
    }
    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError> {
        self.messages
            .lock()
            .unwrap()
            .push((session_id.to_string(), msg.content.clone()));
        Ok(())
    }
    async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError> {
        let msgs = self.messages.lock().unwrap();
        Ok(msgs
            .iter()
            .filter(|(sid, _)| sid == session_id)
            .map(|(_, content)| Message {
                role: "user".into(),
                content: content.clone(),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            })
            .collect())
    }
    async fn list_sessions(
        &self,
    ) -> Result<Vec<(String, String, chrono::DateTime<Utc>, Option<String>)>, DomainError> {
        Ok(self.sessions.lock().unwrap().clone())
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
    async fn delete_session(&self, session_id: &str) -> Result<(), DomainError> {
        self.sessions
            .lock()
            .unwrap()
            .retain(|(id, _, _, _)| id != session_id);
        Ok(())
    }
    async fn rename_session(&self, _session_id: &str, _name: &str) -> Result<(), DomainError> {
        Ok(())
    }
}

pub struct MockIndexer {
    pub indexed: Arc<AtomicBool>,
}

#[async_trait]
impl Indexer for MockIndexer {
    async fn index_codebase(&self) -> Result<(), DomainError> {
        self.indexed.store(true, Ordering::SeqCst);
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
        self.indexed.load(Ordering::SeqCst)
    }
}

pub fn make_bus_with_delay(
    load_delay_ms: u64,
    inventory_reflects_loaded: bool,
) -> (
    Arc<CommandBus>,
    Arc<EventBus>,
    Arc<MockLlm>,
    Arc<MockStorage>,
    Arc<MockIndexer>,
) {
    let event_bus = Arc::new(EventBus::new(256));
    let loaded = Arc::new(AtomicBool::new(false));
    let stream_calls = Arc::new(AtomicUsize::new(0));
    let load_calls = Arc::new(AtomicUsize::new(0));
    let last_model_id = Arc::new(std::sync::Mutex::new("mock-model".to_string()));
    let llm = Arc::new(MockLlm {
        loaded: loaded.clone(),
        stream_calls: stream_calls.clone(),
        load_calls: load_calls.clone(),
        load_delay_ms,
        inventory_reflects_loaded,
        last_model_id: last_model_id.clone(),
    });
    let sessions = Arc::new(std::sync::Mutex::new(Vec::new()));
    let messages = Arc::new(std::sync::Mutex::new(Vec::new()));
    let storage = Arc::new(MockStorage {
        sessions: sessions.clone(),
        messages: messages.clone(),
    });
    let indexed = Arc::new(AtomicBool::new(false));
    let indexer = Arc::new(MockIndexer {
        indexed: indexed.clone(),
    });
    let health_logs: Arc<dyn HealthLogRepo> = Arc::new(MockHealthLogs {
        lines: Arc::new(std::sync::Mutex::new(Vec::new())),
    });
    let tools = Arc::new(crate::agent::tools::ToolRegistry::new(
        Arc::new(AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    ));
    let security = crate::config::SecurityConfig {
        allowed_commands: Vec::new(),
        require_confirmation: false,
        restrict_to_cwd: false,
        session_allowed_commands: Vec::new(),
        session_allowed_tools: Vec::new(),
        session_allow_unsafe_selfmod: false,
        max_steps: 50,
    };
    let config = Config::default();
    let bus = Arc::new(CommandBus::new(
        llm.clone(),
        storage.clone(),
        indexer.clone(),
        tools,
        health_logs,
        security,
        config,
        event_bus.clone(),
    ));
    (bus, event_bus, llm, storage, indexer)
}

pub fn make_bus() -> (
    Arc<CommandBus>,
    Arc<EventBus>,
    Arc<MockLlm>,
    Arc<MockStorage>,
    Arc<MockIndexer>,
) {
    make_bus_with_delay(0, true)
}

pub fn make_bus_with_health_logs(
    lines: Vec<crate::app_core::health_logs::AuditLogLine>,
) -> (
    Arc<CommandBus>,
    Arc<EventBus>,
    Arc<MockLlm>,
    Arc<MockStorage>,
    Arc<MockIndexer>,
    Arc<MockHealthLogs>,
) {
    let event_bus = Arc::new(EventBus::new(256));
    let loaded = Arc::new(AtomicBool::new(false));
    let stream_calls = Arc::new(AtomicUsize::new(0));
    let load_calls = Arc::new(AtomicUsize::new(0));
    let last_model_id = Arc::new(std::sync::Mutex::new("mock-model".to_string()));
    let llm = Arc::new(MockLlm {
        loaded: loaded.clone(),
        stream_calls: stream_calls.clone(),
        load_calls: load_calls.clone(),
        load_delay_ms: 0,
        inventory_reflects_loaded: true,
        last_model_id: last_model_id.clone(),
    });
    let sessions = Arc::new(std::sync::Mutex::new(Vec::new()));
    let messages = Arc::new(std::sync::Mutex::new(Vec::new()));
    let storage = Arc::new(MockStorage {
        sessions: sessions.clone(),
        messages: messages.clone(),
    });
    let indexed = Arc::new(AtomicBool::new(false));
    let indexer = Arc::new(MockIndexer {
        indexed: indexed.clone(),
    });
    let mock_health = Arc::new(MockHealthLogs {
        lines: Arc::new(std::sync::Mutex::new(lines)),
    });
    let health_logs: Arc<dyn HealthLogRepo> = mock_health.clone();
    let tools = Arc::new(crate::agent::tools::ToolRegistry::new(
        Arc::new(AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    ));
    let security = crate::config::SecurityConfig {
        allowed_commands: Vec::new(),
        require_confirmation: false,
        restrict_to_cwd: false,
        session_allowed_commands: Vec::new(),
        session_allowed_tools: Vec::new(),
        session_allow_unsafe_selfmod: false,
        max_steps: 50,
    };
    let config = Config::default();
    let bus = Arc::new(CommandBus::new(
        llm.clone(),
        storage.clone(),
        indexer.clone(),
        tools,
        health_logs,
        security,
        config,
        event_bus.clone(),
    ));
    (bus, event_bus, llm, storage, indexer, mock_health)
}
