## make_message

**Syntax:**
```rs
fn make_message(label: &str, content: &str, raw_start: usize) -> HistoryRenderMessage
```

**Description:**
Constructs a `HistoryRenderMessage` struct used to render user or system history messages, calculating the necessary start and end character offsets.

**Parameters:**
- `label`: The role label for the message (e.g., "USER" or "SYSTEM").
- `content`: The textual content of the message body.
- `raw_start`: The starting raw byte index where this message block begins in the overall transcript.

**Returns:**
A fully populated `HistoryRenderMessage` struct containing the formatted block, labels, content, and calculated raw character offsets.

**Example:**
```rs
let msg = make_message("USER", "Hello world.", 0);
// msg now holds the structured message data for rendering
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
