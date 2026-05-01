## app_core_modules_stay_bounded

**Syntax:**
```rs
fn app_core_modules_stay_bounded()
```

**Description:**
Verifies that no source file in `src/app_core` exceeds the 1000-line limit, excluding specific files with their own size checks. This guardrail ensures module complexity remains bounded per ADR 0008.

**Parameters:**
None.

**Returns:**
This function returns nothing; it panics if any file violates the size constraint.

**Example:**
```rs
// Run this test to validate source code limits:
#[test]
fn app_core_modules_stay_bounded() {
    // Implementation checks src/app_core/*.rs files for line count > 1000.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
- [app_memory_context_rs_ratchet](app_memory_context_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
