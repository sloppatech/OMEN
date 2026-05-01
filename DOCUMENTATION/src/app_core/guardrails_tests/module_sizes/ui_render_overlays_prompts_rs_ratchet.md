## ui_render_overlays_prompts_rs_ratchet

**Syntax:**
```rs
fn ui_render_overlays_prompts_rs_ratchet()
```

**Description:**
Enforces a line-of-code (LOC) limit on the file `src/ui/render/overlays/prompts.rs` to prevent uncontrolled growth. If the current file size exceeds the ratchet limit of 183 lines, the function panics and instructs developers to extract code before adding more.

**Parameters:**
None

**Returns:**
This is a void function; it returns nothing but may terminate execution via panic if constraints are violated.

**Example:**
```rs
// Usage within tests or build scripts:
ui_render_overlays_prompts_rs_ratchet(); 
// Panics with details if src/ui/render/overlays/prompts.rs > 183 lines.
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
