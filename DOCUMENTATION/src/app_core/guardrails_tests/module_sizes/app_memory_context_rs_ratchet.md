## app_memory_context_rs_ratchet

**Syntax:**
```rs
fn app_memory_context_rs_ratchet()
```

**Description:**
Enforces a line-of-code limit on `src/app/memory_context.rs` to prevent uncontrolled file growth. The function panics if the current line count exceeds the defined ratchet threshold (170 lines), signaling that code extraction is required before further additions are permitted.

**Parameters:**
None

**Returns:**
This function does not return a value; it either completes successfully or terminates execution by panicking.

**Example:**
```rs
// Triggering the check in a test suite
#[test]
fn ensure_memory_context_size() {
    app_memory_context_rs_ratchet();
}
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
