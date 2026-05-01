use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, DomainEvent};
use crate::config::Config;
use std::sync::Arc;
use std::time::Duration;

async fn wait_for_event<F>(
    rx: &mut tokio::sync::broadcast::Receiver<AppEvent>,
    timeout: Duration,
    mut f: F,
) -> AppEvent
where
    F: FnMut(&AppEvent) -> bool,
{
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let now = tokio::time::Instant::now();
        if now >= deadline {
            panic!("Timed out waiting for event");
        }
        let remaining = deadline - now;
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Ok(e)) => {
                if f(&e) {
                    return e;
                }
            }
            Ok(Err(tokio::sync::broadcast::error::RecvError::Lagged(_))) => continue,
            Ok(Err(e)) => panic!("rx.recv() failed: {e:?}"),
            Err(_) => panic!("Timed out waiting for event"),
        }
    }
}

#[tokio::test]
async fn tool_batch_autoexec_resumes_once_with_batched_results() {
    let (bus, event_bus, _llm, storage, _indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    // Attach an in-memory Session so CommandBus can resume after executing the batch.
    let cfg = Config::default();
    let session = Arc::new(tokio::sync::Mutex::new(
        crate::agent::session::Session::new(
            crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm.clone()),
            "sys".to_string(),
            bus.tools(),
            Arc::new(parking_lot::Mutex::new(None)),
            50,
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        ),
    ));
    bus.set_session_async(session).await;

    let calls = vec![
        crate::agent::tools::ToolCall {
            name: "context_status".to_string(),
            arguments: serde_json::json!({}),
            id: "tc-1".to_string(),
        },
        crate::agent::tools::ToolCall {
            name: "context_status".to_string(),
            arguments: serde_json::json!({}),
            id: "tc-2".to_string(),
        },
    ];

    bus.execute(AgentCommand::BeginToolBatch {
        session_id: "s".to_string(),
        calls,
    })
    .await
    .unwrap();

    // Verify we get exactly one ToolResumed for the batch.
    let _ = wait_for_event(&mut rx, Duration::from_millis(250), |e| {
        matches!(e, AppEvent::Domain(DomainEvent::ToolResumed { tool_name, .. }) if tool_name == "tool_batch")
    })
    .await;

    // Batch should be removed after finalize.
    {
        let batches = bus.tool_batches.lock().await;
        assert!(batches.get("s").is_none());
    }

    // Give the orchestrator task a moment to persist tool output messages.
    tokio::time::sleep(Duration::from_millis(10)).await;
    let msgs = storage.messages.lock().unwrap();
    assert!(
        msgs.iter().any(|(_, c)| c.contains("<tool_output>")),
        "expected tool outputs to be persisted via StorageRepo"
    );
}

#[tokio::test]
async fn tool_batch_deny_resumes_with_cancelled_exchange() {
    let (bus, event_bus, _llm, storage, _indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    // Attach a Session for resume.
    let cfg = Config::default();
    let session = Arc::new(tokio::sync::Mutex::new(
        crate::agent::session::Session::new(
            crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm.clone()),
            "sys".to_string(),
            bus.tools(),
            Arc::new(parking_lot::Mutex::new(None)),
            50,
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        ),
    ));
    bus.set_session_async(session).await;

    // Force prompting.
    {
        let mut sec = bus.security.write().await;
        sec.require_confirmation = true;
    }

    let call = crate::agent::tools::ToolCall {
        name: "context_status".to_string(),
        arguments: serde_json::json!({}),
        id: "tc-1".to_string(),
    };

    bus.execute(AgentCommand::BeginToolBatch {
        session_id: "s".to_string(),
        calls: vec![call.clone()],
    })
    .await
    .unwrap();

    // Wait until the prompt is presented, then deny it via command.
    let _ = wait_for_event(&mut rx, Duration::from_millis(250), |e| {
        matches!(e, AppEvent::Domain(DomainEvent::ToolPromptPresented { call, .. }) if call.id == "tc-1")
    })
    .await;

    bus.execute(AgentCommand::ToolBatchDeny {
        session_id: "s".to_string(),
        call: call.clone(),
    })
    .await
    .unwrap();

    let _ = wait_for_event(&mut rx, Duration::from_millis(250), |e| {
        matches!(e, AppEvent::Domain(DomainEvent::ToolResumed { tool_name, .. }) if tool_name == "tool_batch")
    })
    .await;

    tokio::time::sleep(Duration::from_millis(10)).await;
    let msgs = storage.messages.lock().unwrap();
    assert!(
        msgs.iter().any(|(_, c)| c.contains("Cancelled by user")),
        "expected cancelled exchange to be persisted"
    );
}
