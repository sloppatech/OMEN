## cap_debug_output

**Syntax:**
```rust
pub(super) fn cap_debug_output(&mut self);
```

**Description:**
Invokes the `cap_output` method on the current instance's `debug_state` field to handle debug output logic. This function acts as a wrapper to encapsulate state changes within the draw module context.

**Parameters:**
- None (The function operates on the mutable reference `self`).

**Returns:**
None (This is a void procedure).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
