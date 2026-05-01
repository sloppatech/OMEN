## messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context

**Syntax:**
```rs
async fn messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context()
```

**Description:**
A test utility demonstrating that the session messaging mechanism correctly includes necessary artifacts (like routers and active plans) upon repeated calls, while simultaneously ensuring critical context markers are deduplicated across subsequent message sets.

**Parameters:**
- None

**Returns:**
None

**Example:**
```rs
// The function executes an internal assertion sequence to validate artifact handling.
messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session_with_plan](make_session_with_plan.md)
- [messages_for_llm_orders_router_plan_and_hidden_context_before_user](messages_for_llm_orders_router_plan_and_hidden_context_before_user.md)
- [messages_for_llm_preserves_conversation_chronology_after_first_turn](messages_for_llm_preserves_conversation_chronology_after_first_turn.md)
- [messages_for_llm_selects_patch_generation_profile_for_edit_requests](messages_for_llm_selects_patch_generation_profile_for_edit_requests.md)
- [messages_for_llm_includes_shell_summary_artifacts_in_debug_profile](messages_for_llm_includes_shell_summary_artifacts_in_debug_profile.md)
<!-- OMEN:SEE_ALSO:END -->
