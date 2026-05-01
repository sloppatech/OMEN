## header_len

**Syntax:**
```rs
fn header_len(message: &HistoryRenderMessage) -> usize
```

**Description:**
Calculates the total character length of a history message's label plus one unit for padding or separator space.

**Parameters:**
- `message` — A reference to the `HistoryRenderMessage` containing the text label.

**Returns:**
The calculated width, represented as an unsigned integer (`usize`).

**Example:**
```rs
// Assuming 'history_message' is a populated HistoryRenderMessage instance
let len = header_len(&history_message);
// len will be the character count of history_message.label + 1
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
- [shift_channel](shift_channel.md)
- [derived_message_bg](derived_message_bg.md)
- [message_bg](message_bg.md)
<!-- OMEN:SEE_ALSO:END -->
