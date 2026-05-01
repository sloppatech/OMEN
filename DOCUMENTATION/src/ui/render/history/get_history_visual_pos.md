## get_history_visual_pos

**Syntax:**
```rs
fn get_history_visual_pos(
    messages: &[HistoryRenderMessage],
    raw_pos: usize,
    inner_width: usize,
) -> (usize, usize)
```

**Description:**
Calculates the visual screen position (line and column) corresponding to a specified raw character offset within a rendered history message list.

**Parameters:**
- `messages` — A slice of messages containing content that needs to be rendered for history display.
- `raw_pos` — The zero-based character index in the combined message stream where the position is sought.
- `inner_width` — The available width (in characters) for rendering the history body, used for layout calculations.

**Returns:**
A tuple `(line, column)` representing the screen coordinates of the requested raw position within the rendered view.

**Example:**
```rs
// Assuming 'history' is &[HistoryRenderMessage] and 80 is the width.
let pos = get_history_visual_pos(&history, 125, 80);
// pos will be (line: usize, column: usize)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [header_len](header_len.md)
- [content_raw_start](content_raw_start.md)
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
- [shift_channel](shift_channel.md)
<!-- OMEN:SEE_ALSO:END -->
