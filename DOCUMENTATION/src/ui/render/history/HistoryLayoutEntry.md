## HistoryLayoutEntry

**Syntax:**
```rs
struct HistoryLayoutEntry<'a> {
    message: &'a HistoryRenderMessage,
    top_line: usize,
    block_line_count: usize,
    content_line_count: usize,
    has_spacer: bool,
}
```

**Description:**
A container struct used to hold the layout metadata required for rendering a single history message entry in the UI. It tracks where the message appears and how much space it consumes.

**Parameters:**
N/A (Structure definition)

**Returns:**
N/A

**Example:**
```rs
let entry = HistoryLayoutEntry {
    message: &message_data,
    top_line: 0,
    block_line_count: 3,
    content_line_count: 2,
    has_spacer: false,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
- [shift_channel](shift_channel.md)
- [derived_message_bg](derived_message_bg.md)
- [message_bg](message_bg.md)
- [render_message_text](render_message_text.md)
<!-- OMEN:SEE_ALSO:END -->
