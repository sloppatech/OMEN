## openai_compat_rs_ratchet

**Syntax:**
```rs
fn openai_compat_rs_ratchet()
```

**Description:**
Verifies that the file `src/llm/openai_compat.rs` does not exceed a line count of 617. If the current size exceeds this limit, the function triggers a panic to enforce code extraction requirements per ADR 0008.

**Parameters:**
None.

**Example:**
```rs
// minimal usage example
openai_compat_rs_ratchet();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
- [app_memory_context_rs_ratchet](app_memory_context_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
