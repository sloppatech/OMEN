## evals_compute_code_synthesis_rs_ratchet

**Syntax:**
```rs
fn evals_compute_code_synthesis_rs_ratchet()
```

**Description:**
Sets a regression threshold for the line count of `src/evals/compute/code_synthesis.rs` to prevent uncontrolled module growth.

**Example:**
```rs
// Typically invoked during guardrails test execution
evals_compute_code_synthesis_rs_ratchet();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [ratchet_warn](ratchet_warn.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
