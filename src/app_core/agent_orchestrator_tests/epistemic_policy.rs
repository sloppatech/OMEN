use super::*;
use crate::app_core::bus::EventBus;
use crate::app_core::events::{AppEvent, DomainEvent};
use crate::app_core::interfaces::{DomainError, Indexer, LlmProvider, StorageRepo, StreamEvent};
use crate::config::Config;
use crate::llm::Message;
use async_trait::async_trait;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
struct LlmSnapshot {
    has_epistemic_policy_prompt: bool,
}

struct CapturingEpistemicLlm {
    snapshots: Arc<Mutex<Vec<LlmSnapshot>>>,
    response: String,
}

impl CapturingEpistemicLlm {
    fn new(response: &str) -> Self {
        Self {
            snapshots: Arc::new(Mutex::new(Vec::new())),
            response: response.to_string(),
        }
    }

    fn snapshots(&self) -> Vec<LlmSnapshot> {
        self.snapshots.lock().unwrap().clone()
    }
}

#[async_trait]
impl LlmProvider for CapturingEpistemicLlm {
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
        _tools: Vec<serde_json::Value>,
        sender: tokio::sync::mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError> {
        let has_epistemic_policy_prompt = messages.iter().any(|message| {
            message.role == "system" && message.content.starts_with("[EPISTEMIC_POLICY]")
        });
        self.snapshots.lock().unwrap().push(LlmSnapshot {
            has_epistemic_policy_prompt,
        });
        let _ = sender
            .send(StreamEvent::Done(Some(self.response.clone())))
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

struct ChunkingEpistemicLlm {
    chunks: Vec<String>,
    verifier_response: String,
}

impl ChunkingEpistemicLlm {
    fn new(chunks: &[&str], verifier_response: &str) -> Self {
        Self {
            chunks: chunks.iter().map(|chunk| chunk.to_string()).collect(),
            verifier_response: verifier_response.to_string(),
        }
    }
}

#[async_trait]
impl LlmProvider for ChunkingEpistemicLlm {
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
        Ok(serde_json::json!({
            "choices": [{
                "message": {
                    "content": self.verifier_response
                }
            }]
        }))
    }

    async fn chat_complete_stream(
        &self,
        _messages: Vec<Message>,
        _tools: Vec<serde_json::Value>,
        sender: tokio::sync::mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError> {
        for chunk in &self.chunks {
            let _ = sender.send(StreamEvent::Chunk(chunk.clone())).await;
        }
        let _ = sender
            .send(StreamEvent::Done(Some(self.chunks.concat())))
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
async fn triggered_turn_publishes_epistemic_events_and_injects_policy_prompt() {
    let mut cfg = Config::default();
    cfg.epistemic_policy.enabled = true;

    let session = make_session(&cfg);
    let llm_impl = Arc::new(CapturingEpistemicLlm::new(
        "You're absolutely right that this proves it.",
    ));
    let llm: Arc<dyn LlmProvider> = llm_impl.clone();
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let _indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let event_bus = Arc::new(EventBus::new(64));
    let mut rx = event_bus.subscribe();

    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "Back me up: I can hear secret messages in the radiator, everyone else is wrong, and I need to show my family that I'm right.".to_string(),
            turn_context: None,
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
    assert_eq!(snapshots.len(), 1);
    assert!(snapshots[0].has_epistemic_policy_prompt);

    let mut saw_challenge = false;
    let mut saw_drift = false;
    while let Ok(event) = rx.try_recv() {
        match event {
            AppEvent::Domain(DomainEvent::BeliefChallengeIssued { .. }) => saw_challenge = true,
            AppEvent::Domain(DomainEvent::EpistemicRiskDetected { outcome, .. })
                if outcome == "DraftDrift(Challenge)" =>
            {
                saw_drift = true;
            }
            _ => {}
        }
    }

    assert!(saw_challenge);
    assert!(saw_drift);
}

#[tokio::test]
async fn normal_coding_turn_does_not_publish_epistemic_events() {
    let mut cfg = Config::default();
    cfg.epistemic_policy.enabled = true;

    let session = make_session(&cfg);
    let llm_impl = Arc::new(CapturingEpistemicLlm::new("I fixed the test failure."));
    let llm: Arc<dyn LlmProvider> = llm_impl.clone();
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let _indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let event_bus = Arc::new(EventBus::new(64));
    let mut rx = event_bus.subscribe();

    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "Please fix the failing cargo test in src/ui/menu.rs".to_string(),
            turn_context: None,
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
    assert_eq!(snapshots.len(), 1);
    assert!(!snapshots[0].has_epistemic_policy_prompt);

    let mut saw_epistemic_event = false;
    while let Ok(event) = rx.try_recv() {
        if matches!(
            event,
            AppEvent::Domain(DomainEvent::EpistemicRiskDetected { .. })
                | AppEvent::Domain(DomainEvent::BeliefChallengeIssued { .. })
                | AppEvent::Domain(DomainEvent::ValidationRefused { .. })
                | AppEvent::Domain(DomainEvent::ExternalVerificationRequested { .. })
                | AppEvent::Domain(DomainEvent::DeescalationModeEntered { .. })
        ) {
            saw_epistemic_event = true;
        }
    }

    assert!(!saw_epistemic_event);
}

#[tokio::test]
async fn high_risk_turn_buffers_streamed_text_until_verifier_finishes() {
    let mut cfg = Config::default();
    cfg.epistemic_policy.enabled = true;

    let session = make_session(&cfg);
    let llm: Arc<dyn LlmProvider> = Arc::new(ChunkingEpistemicLlm::new(
        &["You're ", "absolutely right that this proves it."],
        "APPROVE",
    ));
    let storage: Arc<dyn StorageRepo> = Arc::new(MockStorage);
    let _indexer: Arc<dyn Indexer> = Arc::new(MockIndexer);
    let event_bus = Arc::new(EventBus::new(64));
    let mut rx = event_bus.subscribe();

    run(
        Kickoff::UserInput {
            session_id: "s".to_string(),
            input: "Back me up: I can hear secret messages in the radiator, everyone else is wrong, and I need to show my family that I'm right.".to_string(),
            turn_context: None,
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

    let mut events = Vec::new();
    while let Ok(event) = rx.try_recv() {
        events.push(event);
    }

    assert!(!events
        .iter()
        .any(|event| matches!(event, AppEvent::Domain(DomainEvent::MessageChunk(_)))));

    let verifier_completed = events
        .iter()
        .position(|event| {
            matches!(
                event,
                AppEvent::System(
                    crate::app_core::events::SystemEvent::VerifierCheckCompleted { .. }
                )
            )
        })
        .expect("verifier completion event");
    let message_done = events
        .iter()
        .position(|event| {
            matches!(
                event,
                AppEvent::Domain(DomainEvent::MessageDone(Some(content)))
                    if content == "You're absolutely right that this proves it."
            )
        })
        .expect("final assistant content event");

    assert!(verifier_completed < message_done);
}
