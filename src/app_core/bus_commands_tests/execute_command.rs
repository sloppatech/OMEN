use super::support::*;
use crate::app_core::commands::AgentCommand;

#[tokio::test]
async fn execute_command_allow_once_is_ephemeral() {
    let (bus, _event_bus, _llm, _storage, _indexer) = make_bus();

    let call = crate::agent::tools::ToolCall {
        name: "execute_command".to_string(),
        arguments: serde_json::json!({"command": "ls -la"}),
        id: "tc-1".to_string(),
    };

    bus.execute(AgentCommand::ToolBatchConfirm {
        session_id: "s".to_string(),
        call: call.clone(),
        allow_session: false,
    })
    .await
    .unwrap();

    let sec = bus.security.read().await;
    assert!(
        !sec.session_allowed_commands.iter().any(|c| c == "ls"),
        "expected allow-once for execute_command to be removed after execution"
    );
}

#[tokio::test]
async fn execute_command_allow_session_persists_command_base() {
    let (bus, _event_bus, _llm, _storage, _indexer) = make_bus();

    let call = crate::agent::tools::ToolCall {
        name: "execute_command".to_string(),
        arguments: serde_json::json!({"command": "ls -la"}),
        id: "tc-1".to_string(),
    };

    bus.execute(AgentCommand::ToolBatchConfirm {
        session_id: "s".to_string(),
        call: call.clone(),
        allow_session: true,
    })
    .await
    .unwrap();

    let sec = bus.security.read().await;
    assert!(
        sec.session_allowed_commands.iter().any(|c| c == "ls"),
        "expected allow-session for execute_command to persist"
    );
}
