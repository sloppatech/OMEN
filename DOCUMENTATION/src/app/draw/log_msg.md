## log_msg

**Syntax:**
```rs
pub(super) fn log_msg(&mut self, level: &str, tag: &str, msg: &str);
```

**Description:**
Logs a message with the specified severity level and tag to both the debug state buffer and persistent storage. If the level is "error", it appends a timestamped entry to `error.log`.

**Parameters:**
- `level` — The severity of the log (e.g., "error", "warn", "info"); defaults to "[DEBUG]" for unknown levels.
- `tag` — A short identifier or category label for the message source.
- `msg` — The content of the log message.

**Returns:**
None (void procedure).

**Example:**
```rs
// Logs a standard error with tag "Draw" and message "Failed to render texture".
obj.log_msg("error", "Draw", "Failed to render texture");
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
