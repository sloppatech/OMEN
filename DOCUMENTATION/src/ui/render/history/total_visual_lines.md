## total_visual_lines

**Syntax:**
```rs
total_visual_lines(entries: &[HistoryLayoutEntry<'_>]) -> usize
```

**Description:**
Calculates the total number of visual lines represented by the last entry in a slice of history layout entries. This value is used to determine the visible height of the displayed content block.

**Parameters:**
- `entries` — A slice containing historical layout entries, from which the calculation uses the final element.

**Returns:**
The total count of visual lines represented by the last entry in the provided slice.

**Example:**
```rs
// Assuming 'history_data' is a populated &[HistoryLayoutEntry]
let line_count = total_visual_lines(history_data);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [role_style](role_style.md)
- [shift_channel](shift_channel.md)
- [derived_message_bg](derived_message_bg.md)
- [message_bg](message_bg.md)
- [render_message_text](render_message_text.md)
<!-- OMEN:SEE_ALSO:END -->
