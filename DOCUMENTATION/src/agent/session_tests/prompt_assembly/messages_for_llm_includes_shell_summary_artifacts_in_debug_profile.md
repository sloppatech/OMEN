## messages_for_llm_includes_shell_summary_artifacts_in_debug_profile

**Syntax:**
```rs
async fn messages_for_llm_includes_shell_summary_artifacts_in_debug_profile()
```

**Description:**
This asynchronous test function validates that when a `ShellSummary` artifact is registered within the session, it is correctly included in the final list of messages sent to the LLM and reflected in the assembly snapshot, specifically under the "debugging" profile.

**Parameters:**
None

**Returns:**
This function does not return data; it performs assertions against the session state to verify correct artifact inclusion and message formatting.

**Example:**
```rs
// Execute this test case to ensure artifacts are properly included
messages_for_llm_includes_shell_summary_artifacts_in_debug_profile().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session_with_plan](make_session_with_plan.md)
- [messages_for_llm_orders_router_plan_and_hidden_context_before_user](messages_for_llm_orders_router_plan_and_hidden_context_before_user.md)
- [messages_for_llm_preserves_conversation_chronology_after_first_turn](messages_for_llm_preserves_conversation_chronology_after_first_turn.md)
- [messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context](messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context.md)
- [messages_for_llm_selects_patch_generation_profile_for_edit_requests](messages_for_llm_selects_patch_generation_profile_for_edit_requests.md)
<!-- OMEN:SEE_ALSO:END -->
