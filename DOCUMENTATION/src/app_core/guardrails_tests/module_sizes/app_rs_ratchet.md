## app_rs_ratchet

**Syntax:**
```rs
fn app_rs_ratchet()
```

**Description:**
Enforces a maximum line-of-code limit for `src/app.rs` to prevent uncontrolled growth. The function panics if the file exceeds the current ratchet threshold, signaling that code extraction is required before further additions.

**Parameters:**
None

**Returns:**
This function returns nothing; it terminates execution via panic on failure.

**Example:**
```rs
// Usage in a test suite:
#[test]
fn ensure_app_size_limits() {
    app_rs_ratchet(); // Passes if src/app.rs <= 1285 lines, panics otherwise.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
- [app_memory_context_rs_ratchet](app_memory_context_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
