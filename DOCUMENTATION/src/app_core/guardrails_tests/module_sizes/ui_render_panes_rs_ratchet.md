## ui_render_panes_rs_ratchet

**Syntax:**
```rs
fn ui_render_panes_rs_ratchet()
```

**Description:**
Verifies that the source file `src/ui/render/panes.rs` does not exceed the defined line count limit of 374. If the file size grows beyond this threshold, the function panics to enforce code extraction before further growth.

**Parameters:**
None

**Returns:**
This is a void function; it either returns normally or terminates execution via `panic!`.

**Example:**
```rs
// This test will pass if panes.rs is <= 374 lines.
ui_render_panes_rs_ratchet();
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
