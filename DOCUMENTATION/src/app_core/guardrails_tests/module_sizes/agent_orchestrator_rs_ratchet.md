## agent_orchestrator_rs_ratchet

**Syntax:**
```rs
fn agent_orchestrator_rs_ratchet() { ... }
```

**Description:**
A test function that enforces a size ratchet on `src/app_core/agent_orchestrator.rs`, ensuring the file does not exceed 504 lines of code. It panics if new code additions cause the line count to surpass this limit, mandating code extraction as per ADR 0008.

**Parameters:**
None.

**Returns:**
None (void function).

**Example:**
```rs
// Run this test during CI or locally to verify file size constraints:
// cargo test agent_orchestrator_rs_ratchet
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
