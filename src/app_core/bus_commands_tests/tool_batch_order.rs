use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, DomainEvent};

#[tokio::test]
async fn tool_batch_prompts_in_order_and_prompts_next_after_confirm() {
    let (bus, event_bus, _llm, _storage, _indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    {
        let mut sec = bus.security.write().await;
        sec.require_confirmation = true;
    }

    let call1 = crate::agent::tools::ToolCall {
        name: "context_status".to_string(),
        arguments: serde_json::json!({}),
        id: "tc-1".to_string(),
    };
    let call2 = crate::agent::tools::ToolCall {
        name: "context_status".to_string(),
        arguments: serde_json::json!({}),
        id: "tc-2".to_string(),
    };

    bus.execute(AgentCommand::BeginToolBatch {
        session_id: "s".to_string(),
        calls: vec![call1.clone(), call2.clone()],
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
            if session_id == "s" && call.id == "tc-1"
    ));

    bus.execute(AgentCommand::ToolBatchConfirm {
        session_id: "s".to_string(),
        call: call1.clone(),
        allow_session: false,
    })
    .await
    .unwrap();

    // After confirming call1, the tool runs and then the batch should prompt call2.
    let e3 = rx.try_recv().unwrap();
    let e4 = rx.try_recv().unwrap();
    let e5 = rx.try_recv().unwrap();
    assert!(matches!(
        e3,
        AppEvent::Domain(DomainEvent::ToolCallStarted { name, .. }) if name == "context_status"
    ));
    assert!(matches!(
        e4,
        AppEvent::Domain(DomainEvent::ToolCallCompleted { name, .. }) if name == "context_status"
    ));
    assert!(matches!(
        e5,
        AppEvent::Domain(DomainEvent::ToolPromptPresented { session_id, call })
            if session_id == "s" && call.id == "tc-2"
    ));
}

#[tokio::test]
async fn tool_batch_allow_session_autoexecs_followup_call() {
    let (bus, event_bus, _llm, _storage, _indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    {
        let mut sec = bus.security.write().await;
        sec.require_confirmation = true;
    }

    let call1 = crate::agent::tools::ToolCall {
        name: "context_status".to_string(),
        arguments: serde_json::json!({}),
        id: "tc-1".to_string(),
    };
    let call2 = crate::agent::tools::ToolCall {
        name: "context_status".to_string(),
        arguments: serde_json::json!({}),
        id: "tc-2".to_string(),
    };

    bus.execute(AgentCommand::BeginToolBatch {
        session_id: "s".to_string(),
        calls: vec![call1.clone(), call2.clone()],
    })
    .await
    .unwrap();

    // Drain the initial clear + first prompt.
    let _ = rx.try_recv().unwrap();
    let _ = rx.try_recv().unwrap();

    bus.execute(AgentCommand::ToolBatchConfirm {
        session_id: "s".to_string(),
        call: call1.clone(),
        allow_session: true,
    })
    .await
    .unwrap();

    {
        let sec = bus.security.read().await;
        assert!(sec
            .session_allowed_tools
            .iter()
            .any(|t| t == "context_status"));
    }

    // Confirming with allow_session=true should allow the same tool to auto-execute next time.
    let mut started = 0usize;
    let mut completed = 0usize;
    let mut prompted_tc2 = false;
    while let Ok(e) = rx.try_recv() {
        match e {
            AppEvent::Domain(DomainEvent::ToolCallStarted { name, .. })
                if name == "context_status" =>
            {
                started += 1
            }
            AppEvent::Domain(DomainEvent::ToolCallCompleted { name, .. })
                if name == "context_status" =>
            {
                completed += 1
            }
            AppEvent::Domain(DomainEvent::ToolPromptPresented { call, .. })
                if call.id == "tc-2" =>
            {
                prompted_tc2 = true
            }
            _ => {}
        }
    }

    assert_eq!(started, 2, "expected both tool calls to execute");
    assert_eq!(completed, 2, "expected both tool calls to complete");
    assert!(!prompted_tc2, "expected call2 to auto-execute, not prompt");
}
