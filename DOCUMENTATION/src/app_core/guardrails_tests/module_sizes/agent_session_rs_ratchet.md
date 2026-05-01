## agent_session_rs_ratchet

**Syntax:**
```rs
fn agent_session_rs_ratchet()
```

**Description:**
Test utility enforcing a line-count ratchet on `src/agent/session.rs`. Panics if the module exceeds 900 lines, preventing growth and prompting code extraction per ADR 0008.

**Example:**
```rs
// Invoked by module_sizes_test suite to validate constraints
agent_session_rs_ratchet();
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
