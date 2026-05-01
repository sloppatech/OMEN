## evals_compute_docs_retrieval_rs_ratchet

**Syntax:**
```rs
fn evals_compute_docs_retrieval_rs_ratchet()
```

**Description:**
Enforces a maximum line count threshold for `src/evals/compute/docs_retrieval.rs` using a ratchet mechanism to prevent unbounded file growth.

**Example:**
```rs
// Invoked during guardrails size verification tests
evals_compute_docs_retrieval_rs_ratchet();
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
