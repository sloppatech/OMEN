## evals_runner_rs_ratchet

**Syntax:**
```rs
fn evals_runner_rs_ratchet()
```

**Description:**
Implements a regression threshold (ratchet) to monitor the size of `src/evals/runner.rs`, issuing a warning if the file exceeds the established limit.

**Example:**
```rs
// Typically invoked within a test suite to enforce module size constraints
#[test]
fn test_module_sizes() {
    evals_runner_rs_ratchet();
}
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
