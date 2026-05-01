use super::*;
use crate::app_core::interfaces::{DomainError, LlmModelInfo, StreamEvent};
use crate::config::Config;
use crate::llm::Message;
use async_trait::async_trait;
use serde_json::json;
use std::collections::VecDeque;
use std::sync::Arc;

struct MockLlm {
    responses: parking_lot::Mutex<VecDeque<Value>>,
    seen_tool_names: parking_lot::Mutex<Vec<Vec<String>>>,
    seen_temperatures: parking_lot::Mutex<Vec<f32>>,
}

impl MockLlm {
    fn new(responses: Vec<Value>) -> Self {
        Self {
            responses: parking_lot::Mutex::new(responses.into()),
            seen_tool_names: parking_lot::Mutex::new(Vec::new()),
            seen_temperatures: parking_lot::Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl LlmProvider for MockLlm {
    fn sampling_temperature(&self) -> Option<f32> {
        Some(0.7)
    }

    async fn list_models(&self) -> Result<Vec<String>, DomainError> {
        Ok(Vec::new())
    }

    async fn list_model_inventory(&self) -> Result<Vec<LlmModelInfo>, DomainError> {
        Ok(Vec::new())
    }

    async fn chat_complete(
        &self,
        _messages: Vec<Message>,
        _tools: Vec<Value>,
    ) -> Result<Value, DomainError> {
        Err(DomainError::Fatal("unexpected chat_complete".to_string()))
    }

    async fn chat_complete_with_sampling(
        &self,
        _messages: Vec<Message>,
        tools: Vec<Value>,
        temperature: f32,
    ) -> Result<Value, DomainError> {
        self.seen_temperatures.lock().push(temperature);
        let names = tools
            .iter()
            .filter_map(|tool| {
                tool.get("function")
                    .and_then(|value| value.get("name"))
                    .and_then(|value| value.as_str())
                    .map(|value| value.to_string())
            })
            .collect::<Vec<_>>();
        self.seen_tool_names.lock().push(names);
        self.responses
            .lock()
            .pop_front()
            .ok_or_else(|| DomainError::Fatal("no mock response".to_string()))
    }

    async fn chat_complete_stream(
        &self,
        _messages: Vec<Message>,
        _tools: Vec<Value>,
        _sender: tokio::sync::mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError> {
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

fn make_session() -> Arc<TokioMutex<Session>> {
    let cfg = Config::default();
    let tools = Arc::new(crate::agent::tools::ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    ));
    Arc::new(TokioMutex::new(Session::new(
        crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm),
        "sys".to_string(),
        tools,
        Arc::new(parking_lot::Mutex::new(None)),
        50,
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
    )))
}

fn selfmod_schema() -> Value {
    json!({
        "type": "function",
        "function": {
            "name": "selfmod_plan",
            "description": "plan self modifications",
            "parameters": {
                "type": "object",
                "properties": {
                    "intent": { "type": "object" },
                    "changes": { "type": "array" }
                },
                "required": ["intent", "changes"]
            }
        }
    })
}

fn read_file_schema() -> Value {
    json!({
        "type": "function",
        "function": {
            "name": "read_file",
            "description": "read file",
            "parameters": {
                "type": "object",
                "properties": {
                    "path": { "type": "string" }
                },
                "required": ["path"]
            }
        }
    })
}

fn selfmod_call(id: &str, path: &str, diff_body: &str) -> Value {
    json!({
        "id": id,
        "type": "function",
        "function": {
            "name": "selfmod_plan",
            "arguments": json!({
                "intent": {
                    "what": "fix",
                    "why": "because",
                    "risks": "small"
                },
                "changes": [{
                    "path": path,
                    "unified_diff": diff_body
                }]
            }).to_string()
        }
    })
}

fn read_file_call(id: &str) -> Value {
    json!({
        "id": id,
        "type": "function",
        "function": {
            "name": "read_file",
            "arguments": json!({
                "path": "Cargo.toml"
            }).to_string()
        }
    })
}

fn response_with_tool_calls(tool_calls: Vec<Value>) -> Value {
    json!({
        "choices": [{
            "message": {
                "tool_calls": tool_calls
            }
        }]
    })
}

#[tokio::test]
async fn moa_filters_to_selfmod_schema_and_selects_smallest_valid_candidate() {
    let llm = MockLlm::new(vec![
        response_with_tool_calls(vec![selfmod_call(
            "tc-1",
            "src/one.rs",
            "@@\n-old\n+new\n-old2\n+new2\n",
        )]),
        response_with_tool_calls(vec![selfmod_call("tc-2", "src/two.rs", "@@\n-old\n+new\n")]),
    ]);
    let session = make_session();
    let mut cfg = Config::default();
    cfg.selfmod.candidate_count = 2;
    cfg.selfmod.candidate_selection = "min_diff_passing".to_string();

    let (selected, report) = select_selfmod_plan_call(
        &llm,
        &session,
        "fix the bug",
        &[selfmod_schema(), read_file_schema()],
        &cfg,
    )
    .await
    .expect("expected selection");

    assert_eq!(selected.id, "tc-2");
    assert_eq!(report.selected_index, 1);
    assert_eq!(report.candidates.len(), 2);
    assert_eq!(
        llm.seen_tool_names.lock().as_slice(),
        &[
            vec!["selfmod_plan".to_string()],
            vec!["selfmod_plan".to_string()]
        ]
    );
    assert_eq!(llm.seen_temperatures.lock().as_slice(), &[0.7, 0.85]);
}

#[tokio::test]
async fn moa_defaults_to_first_passing_selection() {
    let llm = MockLlm::new(vec![
        response_with_tool_calls(vec![selfmod_call(
            "tc-1",
            "src/one.rs",
            "@@\n-old\n+new\n-old2\n+new2\n",
        )]),
        response_with_tool_calls(vec![selfmod_call("tc-2", "src/two.rs", "@@\n-old\n+new\n")]),
    ]);
    let session = make_session();
    let mut cfg = Config::default();
    cfg.selfmod.candidate_count = 2;

    let (selected, report) = select_selfmod_plan_call(
        &llm,
        &session,
        "fix the bug",
        &[selfmod_schema(), read_file_schema()],
        &cfg,
    )
    .await
    .expect("expected selection");

    assert_eq!(cfg.selfmod.candidate_selection, "first_passing");
    assert_eq!(selected.id, "tc-1");
    assert_eq!(report.selected_index, 0);
}

#[tokio::test]
async fn moa_rejects_multi_tool_responses_and_retains_calls() {
    let llm = MockLlm::new(vec![
        response_with_tool_calls(vec![
            selfmod_call("tc-1", "src/one.rs", "@@\n-old\n+new\n"),
            read_file_call("tc-2"),
        ]),
        response_with_tool_calls(vec![selfmod_call("tc-3", "src/two.rs", "@@\n-old\n+new\n")]),
    ]);
    let session = make_session();
    let mut cfg = Config::default();
    cfg.selfmod.candidate_count = 2;

    let (selected, report) = select_selfmod_plan_call(
        &llm,
        &session,
        "fix the bug",
        &[selfmod_schema(), read_file_schema()],
        &cfg,
    )
    .await
    .expect("expected selection");

    assert_eq!(selected.id, "tc-3");
    assert_eq!(report.discarded_invalid_tool_count, 1);
    assert_eq!(
        report.candidates[0].discard_reason.as_deref(),
        Some("invalid_tool_count")
    );
    assert_eq!(report.candidates[0].tool_calls.len(), 2);
    assert_eq!(report.candidates[0].tool_calls[1].name, "read_file");
}
