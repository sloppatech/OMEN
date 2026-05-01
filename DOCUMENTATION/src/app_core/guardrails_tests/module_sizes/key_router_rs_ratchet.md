## key_router_rs_ratchet

**Syntax:**
```rs
fn key_router_rs_ratchet()
```

**Description:**
Verifies that the source file `src/app/key_router.rs` does not exceed its current line count limit of 720. This function enforces a ratchet to prevent uncontrolled growth, triggering a panic if new lines are added without prior code extraction.

**Parameters:**
None

**Returns:**
This function returns nothing; it panics if the size check fails.

**Example:**
```rs
// Usage within the test suite:
#[test]
fn key_router_rs_ratchet() {
    // Executes the ratchet check and panics if exceeded
    key_router_rs_ratchet(); 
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
