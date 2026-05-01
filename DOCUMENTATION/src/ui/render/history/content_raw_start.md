## content_raw_start

**Syntax:**
```rs
fn content_raw_start(message: &HistoryRenderMessage) -> usize
```

**Description:**
Calculates the starting index within a raw message payload, accounting for the header length and surrounding formatting characters.

**Parameters:**
- `message` — A reference to the history render message containing rendering metadata.

**Returns:**
The zero-based index (usize) where the actual content of the message begins.

**Example:**
```rs
let start_index = content_raw_start(&my_message);
// Use start_index to slice the raw data payload
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [header_len](header_len.md)
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
- [shift_channel](shift_channel.md)
- [derived_message_bg](derived_message_bg.md)
<!-- OMEN:SEE_ALSO:END -->
