## history\_body\_width

**Syntax:**
```rs
fn history_body_width(inner_width: u16) -> usize
```

**Description:**
Calculates the effective width available for displaying the history body, accounting for fixed left padding.

**Parameters:**
- `inner_width` — The total inner width of the container element.

**Returns:**
The calculated usable width as a `usize`, guaranteed to be at least 1.

**Example:**
```rs
// If inner_width is 40 and MESSAGE_LEFT_PAD_WIDTH is 2:
let width = history_body_width(40); // Returns 38
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
- [shift_channel](shift_channel.md)
- [derived_message_bg](derived_message_bg.md)
- [message_bg](message_bg.md)
- [render_message_text](render_message_text.md)
<!-- OMEN:SEE_ALSO:END -->
