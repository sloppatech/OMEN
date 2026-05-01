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
async fn tool_batch_persists_failed_tool_output_and_resumes() {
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

    let calls = vec![crate::agent::tools::ToolCall {
        name: "read_file".to_string(),
        arguments: serde_json::json!({"path": "__omen_definitely_missing__"}),
        id: "tc-1".to_string(),
    }];

    bus.execute(AgentCommand::BeginToolBatch {
        session_id: "s".to_string(),
        calls,
    })
    .await
    .unwrap();

    // Verify we still resume once for the batch.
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
        msgs.iter()
            .any(|(_, c)| c.contains("<tool_output>") && c.contains("Error:")),
        "expected failed tool output to be persisted via StorageRepo"
    );
}
