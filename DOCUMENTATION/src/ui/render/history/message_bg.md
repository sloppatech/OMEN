## message_bg

**Syntax:**
```rs
fn message_bg(message: &HistoryRenderMessage, theme: &Theme) -> Option<Color>
```

**Description:**
Determines and returns the appropriate background color for a rendered chat history message based on whether the sender is the user or the assistant.

**Parameters:**
- `message` — A reference to the historical message object used to determine if the sender is the user (`is_user`).
- `theme` — The current application theme providing default and fallback background colors for different roles.

**Returns:**
An optional `Color` value representing the calculated background color; returns `None` if no suitable color can be determined.

**Example:**
```rs
let message = // ... get message object
let theme = // ... get current theme
match message_bg(&message, &theme) {
    Some(color) => println!("Background color: {:?}", color),
    None => println!("Could not determine background color."),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [derived_message_bg](derived_message_bg.md)
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
- [shift_channel](shift_channel.md)
- [render_message_text](render_message_text.md)
<!-- OMEN:SEE_ALSO:END -->
