## make_session_with_plan

**Syntax:**
```pascal
make_session_with_plan: Session;
```

**Description:**
Initializes and returns a fully configured `Session` object suitable for integration testing or scenarios requiring specific pre-defined plans (e.g., "Wire ADR0018"). This function sets up default tool registries, context length, and operational counters.

**Parameters:**
None

**Returns:**
A newly instantiated and fully configured `TSession` object containing the specified plan and system settings.

**Example:**
```pascal
var
  MyTestSession: TSession;
begin
  // Obtain a pre-configured session instance
  MyTestSession := make_session_with_plan();
end;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_for_llm_orders_router_plan_and_hidden_context_before_user](messages_for_llm_orders_router_plan_and_hidden_context_before_user.md)
- [messages_for_llm_preserves_conversation_chronology_after_first_turn](messages_for_llm_preserves_conversation_chronology_after_first_turn.md)
- [messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context](messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context.md)
- [messages_for_llm_selects_patch_generation_profile_for_edit_requests](messages_for_llm_selects_patch_generation_profile_for_edit_requests.md)
- [messages_for_llm_includes_shell_summary_artifacts_in_debug_profile](messages_for_llm_includes_shell_summary_artifacts_in_debug_profile.md)
<!-- OMEN:SEE_ALSO:END -->
