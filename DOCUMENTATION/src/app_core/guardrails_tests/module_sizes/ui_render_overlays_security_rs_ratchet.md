## ui_render_overlays_security_rs_ratchet

**Syntax:**
```rs
fn ui_render_overlays_security_rs_ratchet()
```

**Description:**
Executes a size ratchet check to ensure the file `src/ui/render/overlays/security.rs` does not exceed 119 lines. Panics with a detailed list of offenders if the limit is violated, enforcing code extraction practices per ADR 0008.

**Parameters:**
- None.

**Example:**
```rs
// Minimal usage in a test module:
fn main() {
    ui_render_overlays_security_rs_ratchet();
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
