## app_input_handlers_rs_ratchet

**Syntax:**
```rs
fn app_input_handlers_rs_ratchet()
```

**Description:**
Enforces a maximum line-of-code limit on `src/app/input_handlers.rs` to prevent uncontrolled growth. The function panics if the file exceeds 368 lines, mandating code extraction before further additions as per ADR 0008.

**Parameters:**
None.

**Returns:**
This function returns nothing; it panics on failure.

**Example:**
```rs
// Ensures input_handlers.rs stays within the defined ratchet limit
app_input_handlers_rs_ratchet(); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_memory_context_rs_ratchet](app_memory_context_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
