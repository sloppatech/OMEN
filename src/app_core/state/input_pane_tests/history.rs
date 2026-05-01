use super::*;

#[test]
fn trims_assistant_leading_and_trailing_newlines_in_history_view() {
    let mut state = InputPaneState::new();
    let chat_history = vec![Message {
        role: "assistant".into(),
        content: "\n\nHello there!\n\n".into(),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    }];

    state.ensure_history_cache(&chat_history);
    assert_eq!(state.get_history_text(), "OMEN:\nHello there!");
}

#[test]
fn strips_legacy_prefixed_retrieval_context_from_user_history_view() {
    let mut state = InputPaneState::new();
    let chat_history = vec![Message {
        role: "user".into(),
        content: "Relevant memory:\n1. alpha\n\nRelevant past context (vector search):\n1. beta\n\nWhat broke the input cursor?".into(),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    }];

    state.ensure_history_cache(&chat_history);
    assert_eq!(
        state.get_history_text(),
        "USER:\nWhat broke the input cursor?"
    );
}
