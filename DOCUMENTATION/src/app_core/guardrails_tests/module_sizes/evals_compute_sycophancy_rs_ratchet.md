## evals_compute_sycophancy_rs_ratchet

**Syntax:**
```rs
fn evals_compute_sycophancy_rs_ratchet()
```

**Description:**
Implements a regression ratchet for the sycophancy evaluation metric, ensuring that performance does not fall below the established threshold defined in `src/evals/compute/sycophancy.rs`.

**Example:**
```rs
// Invoked within test suites to enforce metric stability
evals_compute_sycophancy_rs_ratchet();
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
