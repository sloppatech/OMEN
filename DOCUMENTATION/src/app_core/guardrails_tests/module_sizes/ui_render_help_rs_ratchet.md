## ui_render_help_rs_ratchet

**Syntax:**
```rs
fn ui_render_help_rs_ratchet()
```

**Description:**
Enforces a maximum line count limit on `src/ui/render/help.rs` to prevent code bloat. It panics with offender details if the file exceeds 75 lines, requiring extraction before further growth.

**Example:**
```rs
// Called within test suite to validate module size constraints
ui_render_help_rs_ratchet();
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
