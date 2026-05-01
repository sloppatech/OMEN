## config_rs_ratchet

**Syntax:**
```rs
fn config_rs_ratchet()
```

**Description:**
Enforces a line-of-code (LOC) ratchet on `src/config.rs` to prevent uncontrolled growth. It panics if the file exceeds 710 lines, enforcing code extraction for any new functionality.

**Parameters:**
None

**Example:**
```rs
// Usage in tests
#[test]
fn test_config_size_limit() {
    config_rs_ratchet();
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
