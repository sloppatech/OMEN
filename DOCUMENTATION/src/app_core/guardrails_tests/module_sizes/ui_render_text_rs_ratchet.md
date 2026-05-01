## ui_render_text_rs_ratchet

**Syntax:**
```rs
fn ui_render_text_rs_ratchet()
```

**Description:**
Verifies that the source file `src/ui/render/text.rs` has not exceeded a strict line-of-code limit (78 lines) to enforce code extraction. The function panics with details of any size violations if the limit is breached.

**Parameters:**
None

**Returns:**
This function returns nothing; it terminates execution via panic upon failure.

**Example:**
```rs
// Ensure text.rs stays within bounds before adding new features
ui_render_text_rs_ratchet();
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
