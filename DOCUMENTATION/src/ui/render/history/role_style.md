## role_style

**Syntax:**
```rs
role_style(message: &HistoryRenderMessage, theme: &crate::ui::theme::Theme) -> Style
```

**Description:**
Determines the appropriate style object (`Style`) for rendering a history message based on whether it originated from a user or if it is a header/system element.

**Parameters:**
- `message` — A reference to the historical render message, used to check the source role (user vs. system).
- `theme` — A reference to the current application theme, providing base styles and modifiers.

**Returns:**
A calculated `Style` object ready for rendering.

**Example:**
```rs
let style = role_style(&message, &app_theme);
// Use 'style' when drawing the message text.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [shift_channel](shift_channel.md)
- [derived_message_bg](derived_message_bg.md)
- [message_bg](message_bg.md)
- [render_message_text](render_message_text.md)
<!-- OMEN:SEE_ALSO:END -->
