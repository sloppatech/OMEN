## get_history_raw_pos_from_visual

**Syntax:**
```rs
get_history_raw_pos_from_visual(messages: &[HistoryRenderMessage], visual_line: usize, visual_col: usize, inner_width: usize) -> usize
```

**Description:**
Calculates the raw internal position corresponding to a given visual (screen) coordinate within the history message list. This is useful for mapping user clicks or cursor positions back to source data indices.

**Parameters:**
- `messages` — The slice of rendered messages representing the history content.
- `visual_line` — The zero-based index of the visible line in the rendering viewport.
- `visual_col` — The zero-based index of the visible column in the rendering viewport.
- `inner_width` — The effective width available for content within the message container.

**Returns:**
The raw character position (index) corresponding to the visual coordinate, or 0 if no match is found.

**Example:**
```rs
// Assuming messages and dimensions are set up:
let history_messages = &my_history_data;
let raw_pos = get_history_raw_pos_from_visual(
    history_messages,
    5, // Target visual line 5
    10, // Target visual column 10
    80,  // Inner width of 80 characters
);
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
