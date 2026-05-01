use super::*;

#[test]
fn state_synced_event_is_a_reducer_noop() {
    let mut s = ArchonState::default();
    s.model_name = "m".to_string();
    s.input_buffer = "hello".to_string();
    s.tool_confirm_index = 2;
    s.pending_tool_call = Some(crate::agent::tools::ToolCall {
        name: "file_read".to_string(),
        arguments: serde_json::json!({"path": "Cargo.toml"}),
        id: "tc".to_string(),
    });

    let before = serde_json::to_value(&s).unwrap();
    s.apply(&AppEvent::System(
        crate::app_core::events::SystemEvent::StateSynced,
    ));
    let after = serde_json::to_value(&s).unwrap();

    assert_eq!(before, after);
}
