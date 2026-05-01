## ui_render_overlays_plan_rs_ratchet

**Syntax:**
```rs
fn ui_render_overlays_plan_rs_ratchet()
```

**Description:**
Enforces a maximum line count limit on the `src/ui/render/overlays/plan.rs` file to prevent code bloat. If the file exceeds 51 lines, it panics and lists the specific files or modules that contributed to the violation, requiring code extraction before further growth.

**Parameters:**
- None

**Returns:**
None (function causes a panic on failure).

**Example:**
```rs
// Minimal usage example within a test suite
#[test]
fn verify_plan_file_size() {
    ui_render_overlays_plan_rs_ratchet(); // Panics if plan.rs > 51 lines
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
