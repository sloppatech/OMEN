## editor_core_rs_ratchet

**Syntax:**
```rs
fn editor_core_rs_ratchet();
```

**Description:**
A test guardrail that enforces a maximum line count for `src/editor_core.rs` to prevent uncontrolled file growth. It triggers a panic with diagnostic output if the limit is exceeded, requiring code extraction per ADR 0008.

**Example:**
```rs
// Invoke during build or CI testing to verify size constraints
editor_core_rs_ratchet();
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
<!-- OMEN:SEE_ALSO:END -->
