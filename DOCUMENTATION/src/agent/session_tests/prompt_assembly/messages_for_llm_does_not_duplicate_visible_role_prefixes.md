## messages_for_llm_does_not_duplicate_visible_role_prefixes

**Syntax:**
```rs
void FunctionName()
```

**Description:**
This test function verifies that the `messages_for_llm()` method correctly filters out system roles and ensures that user and assistant message content is recorded exactly once, maintaining visible role prefixes.

**Parameters:**
None

**Returns:**
N/A (Test routine)

**Example:**
```rs
// Calls the test function to validate message assembly logic
messages_for_llm_does_not_duplicate_visible_role_prefixes();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session_with_plan](make_session_with_plan.md)
- [messages_for_llm_orders_router_plan_and_hidden_context_before_user](messages_for_llm_orders_router_plan_and_hidden_context_before_user.md)
- [messages_for_llm_preserves_conversation_chronology_after_first_turn](messages_for_llm_preserves_conversation_chronology_after_first_turn.md)
- [messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context](messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context.md)
- [messages_for_llm_selects_patch_generation_profile_for_edit_requests](messages_for_llm_selects_patch_generation_profile_for_edit_requests.md)
- [messages_for_llm_includes_shell_summary_artifacts_in_debug_profile](messages_for_llm_includes_shell_summary_artifacts_in_debug_profile.md)
<!-- OMEN:SEE_ALSO:END -->
