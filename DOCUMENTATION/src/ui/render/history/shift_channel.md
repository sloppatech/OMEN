## shift_channel

**Syntax:**
```rs
fn shift_channel(channel: u8, delta: i16) -> u8
```

**Description:**
Calculates a new 8-bit channel value by adding a specified offset (`delta`) to an initial channel value while ensuring the result remains clamped between 0 and 255.

**Parameters:**
- `channel` — The original 8-bit channel value (0-255).
- `delta` — The signed integer amount to shift the channel up or down.

**Returns:**
The resulting 8-bit channel value, clamped to the range [0, 255].

**Example:**
```rs
// Shift a channel of 10 by +5 (result: 15)
let new_val = shift_channel(10, 5);

// Shift a channel of 5 by -10 (clamped to 0)
let clamped_val = shift_channel(5, -10);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
- [derived_message_bg](derived_message_bg.md)
- [message_bg](message_bg.md)
- [render_message_text](render_message_text.md)
<!-- OMEN:SEE_ALSO:END -->
