use super::*;

#[test]
fn tool_prompt_is_sovereign() {
    let mut s = ArchonState::default();
    let call = crate::agent::tools::ToolCall {
        name: "file_read".to_string(),
        arguments: serde_json::json!({"path": "Cargo.toml"}),
        id: "tc-1".to_string(),
    };

    s.apply(&AppEvent::Domain(
        crate::app_core::events::DomainEvent::ToolPromptPresented {
            session_id: "s".to_string(),
            call: call.clone(),
        },
    ));
    assert!(s.pending_tool_call.is_some());
    assert_eq!(s.tool_confirm_index, 0);

    s.apply(&AppEvent::UI(UIEvent::ToolPromptIndexSet(2)));
    assert_eq!(s.tool_confirm_index, 2);

    s.apply(&AppEvent::Domain(
        crate::app_core::events::DomainEvent::ToolDecisionConfirmed {
            session_id: "s".to_string(),
            call: call.clone(),
            allow_session: false,
        },
    ));
    assert!(s.pending_tool_call.is_none());
    assert_eq!(s.tool_confirm_index, 0);
}
