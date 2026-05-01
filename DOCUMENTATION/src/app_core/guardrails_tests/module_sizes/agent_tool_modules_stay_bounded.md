## agent_tool_modules_stay_bounded

**Syntax:**
```rs
fn agent_tool_modules_stay_bounded()
```

**Description:**
Verifies that no source files in the `src/agent/tools` directory exceed 1200 lines of code, excluding paths under `/selfmod/`. This guardrail enforces the constraints defined in ADR 0008.

**Parameters:**
None

**Returns:**
This function returns nothing; it panics if any file violates the size constraint.

**Example:**
```rs
// Minimal usage example within a test suite
#[test]
fn test_module_sizes() {
    agent_tool_modules_stay_bounded();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
- [app_memory_context_rs_ratchet](app_memory_context_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
