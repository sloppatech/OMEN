## draw_history

**Syntax:**
```rs
draw_history(
    frame: &mut Frame,
    area: Rect,
    messages: &[HistoryRenderMessage],
    auto_scroll: bool,
    scroll: u16,
    cursor: usize,
    selection: Option<(usize, usize)>,
    history_char_count: usize,
    focus: &str,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders the chat history messages into a specified UI area on the given frame. It handles scrolling logic based on whether auto-scrolling is enabled and manages visual positioning relative to the current cursor.

**Parameters:**
- `frame` — The mutable rendering context used to draw widgets onto the screen.
- `area` — The rectangular region defining where the history panel should be drawn.
- `messages` — A slice of messages containing the content to be displayed in the history log.
- `auto_scroll` — If true, the view automatically scrolls to the latest message; otherwise, scrolling is controlled by user input or cursor position.
- `scroll` — The current vertical scroll offset (in lines) for the history area.
- `cursor` — The current line index of the active cursor within the history messages.
- `selection` — An optional tuple defining the currently selected range of messages (start_line, end_line).
- `history_char_count` — The total character count of all rendered history messages.
- `focus` — A string indicating which UI component has focus (e.g., "Chat").
- `theme` — The current application theme used for determining colors and border styles.

**Example:**
```rs
// Assume 'frame', 'history_area', 'messages', etc., are initialized
draw_history(
    &mut frame, 
    history_area, 
    &messages_list, 
    true, // auto_scroll
    0, 
    cursor_pos, 
    None, 
    total_chars, 
    "Chat", 
    &theme
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [message_bg](message_bg.md)
- [render_message_text](render_message_text.md)
- [fill_rect](fill_rect.md)
- [get_history_visual_pos](get_history_visual_pos.md)
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
<!-- OMEN:SEE_ALSO:END -->
