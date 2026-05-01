[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## messages_for_llm_orders_router_plan_and_hidden_context_before_user

**Syntax:**
```rs
async fn messages_for_llm_orders_router_plan_and_hidden_context_before_user()
```

**Description:**
This function simulates and validates the complete sequence of messages assembled for an LLM. It verifies that system prompts, structured tool contexts (Router, SCP), retrieved memory, and the user's turn are correctly ordered before the model processes the request.

**Example:**
```rs
// Called within a test environment to verify prompt structure
messages_for_llm_orders_router_plan_and_hidden_context_before_user().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session_with_plan](make_session_with_plan.md)
- [messages_for_llm_preserves_conversation_chronology_after_first_turn](messages_for_llm_preserves_conversation_chronology_after_first_turn.md)
- [messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context](messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context.md)
- [messages_for_llm_selects_patch_generation_profile_for_edit_requests](messages_for_llm_selects_patch_generation_profile_for_edit_requests.md)
- [messages_for_llm_includes_shell_summary_artifacts_in_debug_profile](messages_for_llm_includes_shell_summary_artifacts_in_debug_profile.md)
<!-- OMEN:SEE_ALSO:END -->
