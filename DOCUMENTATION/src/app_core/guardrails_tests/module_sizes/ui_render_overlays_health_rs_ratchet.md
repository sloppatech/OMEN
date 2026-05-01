## ui_render_overlays_health_rs_ratchet

**Syntax:**
```rs
fn ui_render_overlays_health_rs_ratchet() {
    let offenders = check_loc("src/ui/render/overlays/health.rs", 245, None);
    if !offenders.is_empty() {
        panic!(
            "ui/render/overlays/health.rs ratchet exceeded — extract code before adding more:\n{}",
            offenders.join("\n")
        );
    }
}
```

**Description:**
A test function enforcing a size limit (245 lines) on the `src/ui/render/overlays/health.rs` file to prevent uncontrolled growth. It panics with specific details if the file exceeds this "ratchet" threshold, mandating code extraction before further expansion.

**Parameters:**
None.

**Returns:**
This function returns nothing; it terminates execution via panic if constraints are violated.

**Example:**
```rs
// Invoked during test runs to ensure health.rs size compliance
ui_render_overlays_health_rs_ratchet(); 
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
