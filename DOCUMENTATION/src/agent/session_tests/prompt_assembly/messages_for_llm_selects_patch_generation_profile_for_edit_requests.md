## messages_for_llm_selects_patch_generation_profile_for_edit_requests

**Syntax:**
```rs
async fn messages_for_llm_selects_patch_generation_profile_for_edit_requests()
```

**Description:**
Executes a test sequence that initializes a session, simulates user input related to patching, and asserts that the subsequent call to message assembly correctly selects the "patch\_generation" profile. This function serves as a setup verification for prompt generation logic.

**Parameters:**
None

**Returns:**
(Asynchronous) None

**Example:**
```rs
// Example usage within a test context:
messages_for_llm_selects_patch_generation_profile_for_edit_requests().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session_with_plan](make_session_with_plan.md)
- [messages_for_llm_orders_router_plan_and_hidden_context_before_user](messages_for_llm_orders_router_plan_and_hidden_context_before_user.md)
- [messages_for_llm_preserves_conversation_chronology_after_first_turn](messages_for_llm_preserves_conversation_chronology_after_first_turn.md)
- [messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context](messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context.md)
- [messages_for_llm_includes_shell_summary_artifacts_in_debug_profile](messages_for_llm_includes_shell_summary_artifacts_in_debug_profile.md)
<!-- OMEN:SEE_ALSO:END -->
