## evals_suite_rs_ratchet

**Syntax:**
```rs
fn evals_suite_rs_ratchet()
```

**Description:**
Enforces a size threshold for `src/evals/suite.rs` to prevent the evaluation suite runner from exceeding the established limit of 94 lines/units.

**Example:**
```rs
#[test]
fn test_module_sizes() {
    evals_suite_rs_ratchet();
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
