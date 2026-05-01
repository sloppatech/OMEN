## app_draw_rs_ratchet

**Syntax:**
```rs
fn app_draw_rs_ratchet()
```

**Description:**
Enforces a size limit on `src/app/draw.rs` to prevent uncontrolled growth, ensuring the file does not exceed 934 lines. It triggers a panic with specific details if new code additions cause the line count to surpass this ratchet threshold.

**Parameters:**
- None

**Returns:**
None (function panics on failure).

**Example:**
```rs
// Usage in test suite:
#[test]
fn check_draw_size() {
    app_draw_rs_ratchet();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
- [app_memory_context_rs_ratchet](app_memory_context_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
