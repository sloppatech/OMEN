use super::*;
use crate::app_core::bus::EventBus;
use crate::app_core::interfaces::{DomainError, Indexer, LlmProvider, StorageRepo, StreamEvent};
use crate::config::Config;
use crate::llm::Message;
use async_trait::async_trait;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
enum ResponsePlan {
    ToolCallsReadFile,
    Stop,
}

#[derive(Clone, Debug)]
struct CallSnapshot {
    tool_names: Vec<String>,
    has_router_prompt: bool,
}

struct CapturingLlm {
    plans: Vec<ResponsePlan>,
    calls: Arc<Mutex<Vec<CallSnapshot>>>,
}

impl CapturingLlm {
    fn new(plans: Vec<ResponsePlan>) -> Self {
        Self {
            plans,
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn snapshots(&self) -> Vec<CallSnapshot> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl LlmProvider for CapturingLlm {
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
        messages: Vec<Message>,
        tools: Vec<serde_json::Value>,
        sender: tokio::sync::mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError> {
        let tool_names = tool_names_from_schemas(&tools);
        let has_router_prompt = messages
            .iter()
            .any(|message| message.role == "system" && message.content.starts_with("[ROUTER]"));

        let call_index = {
            let mut calls = self.calls.lock().unwrap();
            calls.push(CallSnapshot {
                tool_names,
                has_router_prompt,
            });
            calls.len() - 1
        };

        match self
            .plans
            .get(call_index)
            .cloned()
            .unwrap_or(ResponsePlan::Stop)
        {
            ResponsePlan::ToolCallsReadFile => {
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
            }
            ResponsePlan::Stop => {
                let _ = sender
                    .send(StreamEvent::Stop(
                        Some("done".to_string()),
                        "stop".to_string(),
                    ))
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

fn tool_names_from_schemas(schemas: &[serde_json::Value]) -> Vec<String> {
    let mut names: Vec<String> = schemas
        .iter()
        .filter_map(|schema| {
            schema
                .get("function")
                .and_then(|f| f.get("name"))
                .and_then(|n| n.as_str())
                .map(|name| name.to_string())
        })
        .collect();
    names.sort();
    names
}

fn assert_edit_turn_policy(snapshot: &CallSnapshot) {
    let tool_names: HashSet<&str> = snapshot.tool_names.iter().map(String::as_str).collect();

    assert!(
        snapshot.has_router_prompt,
        "router prompt should persist across the turn"
    );
    assert!(tool_names.contains("selfmod_plan"));
    assert!(tool_names.contains("selfmod_apply"));
    assert!(tool_names.contains("read_file"));
    assert!(!tool_names.contains("write_file"));
    assert!(!tool_names.contains("append_file"));
    assert!(!tool_names.contains("search_replace"));
    assert!(!tool_names.contains("create_plan"));
}

#[tokio::test]
async fn edit_turn_policy_persists_across_tool_result_resume() {
    let mut cfg = Config::default();
    cfg.selfmod.enabled = true;

    let session = make_session(&cfg);
    let llm_impl = Arc::new(CapturingLlm::new(vec![
        ResponsePlan::ToolCallsReadFile,
        ResponsePlan::Stop,
    ]));
    let llm: Arc<dyn LlmProvider> = llm_impl.clone();
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let _indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let event_bus = Arc::new(EventBus::new(64));

    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "fix regression in tool policy".to_string(),
            turn_context: None,
        },
        session.clone(),
        llm.clone(),
        storage.clone(),
        event_bus.clone(),
        cfg.security.clone(),
        cfg.clone(),
    )
    .await
    .unwrap();

    run(
        Kickoff::ToolResult {
            session_id: "s".to_string(),
            tool_call: ToolCall {
                name: "read_file".to_string(),
                arguments: serde_json::json!({ "path": "Cargo.toml" }),
                id: "tc-1".to_string(),
            },
            result: "ok".to_string(),
        },
        session,
        llm,
        storage,
        event_bus,
        cfg.security.clone(),
        cfg,
    )
    .await
    .unwrap();

    let snapshots = llm_impl.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert_edit_turn_policy(&snapshots[0]);
    assert_edit_turn_policy(&snapshots[1]);
}

#[tokio::test]
async fn edit_turn_policy_persists_across_continue_resume() {
    let mut cfg = Config::default();
    cfg.selfmod.enabled = true;

    let session = make_session(&cfg);
    let llm_impl = Arc::new(CapturingLlm::new(vec![
        ResponsePlan::Stop,
        ResponsePlan::Stop,
    ]));
    let llm: Arc<dyn LlmProvider> = llm_impl.clone();
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let _indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let event_bus = Arc::new(EventBus::new(64));

    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "fix regression in tool policy".to_string(),
            turn_context: None,
        },
        session.clone(),
        llm.clone(),
        storage.clone(),
        event_bus.clone(),
        cfg.security.clone(),
        cfg.clone(),
    )
    .await
    .unwrap();

    run(
        Kickoff::Continue {
            session_id: "s".to_string(),
        },
        session,
        llm,
        storage,
        event_bus,
        cfg.security.clone(),
        cfg,
    )
    .await
    .unwrap();

    let snapshots = llm_impl.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert_edit_turn_policy(&snapshots[0]);
    assert_edit_turn_policy(&snapshots[1]);
}

#[tokio::test]
async fn edit_turn_policy_persists_across_tool_batch_resume() {
    let mut cfg = Config::default();
    cfg.selfmod.enabled = true;

    let session = make_session(&cfg);
    let llm_impl = Arc::new(CapturingLlm::new(vec![
        ResponsePlan::Stop,
        ResponsePlan::Stop,
    ]));
    let llm: Arc<dyn LlmProvider> = llm_impl.clone();
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let _indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let event_bus = Arc::new(EventBus::new(64));

    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "fix regression in tool policy".to_string(),
            turn_context: None,
        },
        session.clone(),
        llm.clone(),
        storage.clone(),
        event_bus.clone(),
        cfg.security.clone(),
        cfg.clone(),
    )
    .await
    .unwrap();

    run(
        Kickoff::ToolBatchResults {
            session_id: "s".to_string(),
            exchanges: vec![(
                ToolCall {
                    name: "read_file".to_string(),
                    arguments: serde_json::json!({ "path": "Cargo.toml" }),
                    id: "tc-1".to_string(),
                },
                "ok".to_string(),
            )],
        },
        session,
        llm,
        storage,
        event_bus,
        cfg.security.clone(),
        cfg,
    )
    .await
    .unwrap();

    let snapshots = llm_impl.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert_edit_turn_policy(&snapshots[0]);
    assert_edit_turn_policy(&snapshots[1]);
}
