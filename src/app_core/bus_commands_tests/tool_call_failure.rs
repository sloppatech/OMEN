use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, DomainEvent};

#[tokio::test]
async fn tool_call_emits_started_and_failed_exactly_once_on_error() {
    let (bus, event_bus, _llm, _storage, _indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::ExecuteTool {
        tool_call: crate::agent::tools::ToolCall {
            name: "read_file".to_string(),
            arguments: serde_json::json!({"path": "__omen_definitely_missing__"}),
            id: "tc-1".to_string(),
        },
    })
    .await
    .unwrap();

    let mut started = 0usize;
    let mut completed = 0usize;
    let mut failed = 0usize;
    let mut failed_error = None::<String>;

    while let Ok(e) = rx.try_recv() {
        match e {
            AppEvent::Domain(DomainEvent::ToolCallStarted { name, .. }) if name == "read_file" => {
                started += 1
            }
            AppEvent::Domain(DomainEvent::ToolCallCompleted { name, .. })
                if name == "read_file" =>
            {
                completed += 1
            }
            AppEvent::Domain(DomainEvent::ToolCallFailed { name, error, .. })
                if name == "read_file" =>
            {
                failed += 1;
                failed_error = Some(error);
            }
            _ => {}
        }
    }

    assert_eq!(started, 1);
    assert_eq!(completed, 0);
    assert_eq!(failed, 1);
    assert!(
        failed_error.unwrap_or_default().starts_with("Error: "),
        "expected ToolRegistry error wrapping to be preserved"
    );
}
