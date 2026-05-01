## evals_compute_verifier_rs_ratchet

**Syntax:**
```rs
fn evals_compute_verifier_rs_ratchet()
```

**Description:**
Enforces a size threshold (ratchet) for the `src/evals/compute/verifier.rs` module to prevent regression in metric limits.

**Example:**
```rs
#[test]
fn test_verifier_size_ratchet() {
    evals_compute_verifier_rs_ratchet();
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
