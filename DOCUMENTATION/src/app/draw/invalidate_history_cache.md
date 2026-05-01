## invalidate_history_cache

**Syntax:**
```rs
pub(super) fn invalidate_history_cache(&mut self);
```

**Description:**
Marks the history cache as stale by delegating to `input_pane` and flags the component for an immediate redraw.

**Parameters:**
- None

**Example:**
```rs
// Invalidate the history state before a major UI update
doc.invalidate_history_cache();
```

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
