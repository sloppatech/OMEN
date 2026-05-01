## ui_render_overlays_pickers_rs_ratchet

**Syntax:**
```rs
fn ui_render_overlays_pickers_rs_ratchet()
```

**Description:**
Enforces a line-count ratchet on `src/ui/render/overlays/pickers.rs`, ensuring the file does not exceed 208 lines. It panics if new code causes the file to grow beyond this limit, mandating that further growth be preceded by code extraction as per ADR 0008.

**Parameters:**
None.

**Example:**
```rs
// Invokes the check; fails if pickers.rs has grown too large.
ui_render_overlays_pickers_rs_ratchet();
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
