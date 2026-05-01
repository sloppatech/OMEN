## ui_render_overlays_docs_rs_ratchet

**Syntax:**
```rs
fn ui_render_overlays_docs_rs_ratchet()
```

**Description:**
Enforces a line-of-code (LOC) limit on `src/ui/render/overlays/docs.rs` to prevent uncontrolled growth. If the file exceeds the current ratchet threshold, it panics and suggests code extraction as defined in ADR 0008.

**Parameters:**
- None

**Returns:**
None

**Example:**
```rs
// Usage within a test suite:
#[test]
fn enforce_docs_ratchet() {
    ui_render_overlays_docs_rs_ratchet();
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
