use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, DomainEvent};

#[tokio::test]
async fn tool_batch_emits_prompt_as_domain_event_when_confirmation_required() {
    let (bus, event_bus, _llm, _storage, _indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    {
        let mut sec = bus.security.write().await;
        sec.require_confirmation = true;
    }

    let calls = vec![crate::agent::tools::ToolCall {
        name: "context_status".to_string(),
        arguments: serde_json::json!({}),
        id: "tc-1".to_string(),
    }];

    bus.execute(AgentCommand::BeginToolBatch {
        session_id: "s".to_string(),
        calls,
    })
    .await
    .unwrap();

    let e1 = rx.try_recv().unwrap();
    let e2 = rx.try_recv().unwrap();

    assert!(matches!(
        e1,
        AppEvent::Domain(DomainEvent::ToolPromptCleared { session_id }) if session_id == "s"
    ));
    assert!(matches!(
        e2,
        AppEvent::Domain(DomainEvent::ToolPromptPresented { session_id, call })
            if session_id == "s" && call.name == "context_status"
    ));
}
