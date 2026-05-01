## messages_for_llm_preserves_conversation_chronology_after_first_turn

**Syntax:**
```rs
async fn messages_for_llm_preserves_conversation_chronology_after_first_turn()
```

**Description:**
This function verifies that the `messages_for_llm()` method correctly gathers and preserves the chronological sequence of user and assistant turns in a conversation session. It ensures the history is ready for consumption by an LLM, excluding system messages.

**Example:**
```rs
// Demonstrates asserting correct message chronology:
async fn test_chronology() {
    let mut session = make_session_with_plan();
    session.begin_user_turn("First prompt".to_string());
    session.record_assistant_message("First answer".to_string());
    session.begin_user_turn("Second prompt".to_string());

    let messages = session.messages_for_llm().await.unwrap();
    // Assert that the visible history matches expected chronological turns.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session_with_plan](make_session_with_plan.md)
- [messages_for_llm_orders_router_plan_and_hidden_context_before_user](messages_for_llm_orders_router_plan_and_hidden_context_before_user.md)
- [messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context](messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context.md)
- [messages_for_llm_selects_patch_generation_profile_for_edit_requests](messages_for_llm_selects_patch_generation_profile_for_edit_requests.md)
- [messages_for_llm_includes_shell_summary_artifacts_in_debug_profile](messages_for_llm_includes_shell_summary_artifacts_in_debug_profile.md)
<!-- OMEN:SEE_ALSO:END -->
