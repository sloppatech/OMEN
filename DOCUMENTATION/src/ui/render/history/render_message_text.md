## render_message_text

**Syntax:**
```rs
fn render_message_text(
    message: &HistoryRenderMessage,
    body_width: usize,
    theme: &crate::ui::theme::Theme,
) -> Text<'static>
```

**Description:**
Renders a structured message containing both a label and potentially markdown-formatted content into a `Text` object. It correctly handles padding and applies theme styling to the output lines.

**Parameters:**
- `message`: The message structure containing the label and raw content to be rendered.
- `body_width`: The maximum width available for the message body, used during markdown rendering.
- `theme`: The current application theme, used to determine appropriate colors and styles.

**Returns:**
A structured `Text` object composed of multiple styled lines representing the fully rendered message content.

**Example:**
```rs
let msg = &history_message;
let width = 80;
let theme = &app_theme;

let rendered_text = render_message_text(msg, width, theme);
// Use rendered_text to display the formatted history message
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [role_style](role_style.md)
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [shift_channel](shift_channel.md)
- [derived_message_bg](derived_message_bg.md)
- [message_bg](message_bg.md)
<!-- OMEN:SEE_ALSO:END -->
