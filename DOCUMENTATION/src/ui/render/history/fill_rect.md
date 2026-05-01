## fill_rect

**Syntax:**
```rs
fn fill_rect(frame: &mut Frame, rect: Rect, bg: Option<Color>)
```

**Description:**
Fills a specified rectangular area within the given frame with a default character and optional background color.

**Parameters:**
- `frame` — A mutable reference to the drawing context (`Frame`) into which the rectangle will be drawn.
- `rect` — The bounding box (`Rect`) defining the top-left and bottom-right corners of the area to fill.
- `bg` — An optional background color used for filling; if `None`, no filling occurs.

**Example:**
```rs
// Fills a 10x5 rectangle starting at (2, 3) with blue background.
fill_rect(frame, Rect::new(2, 3, 12, 8), Some(Color::Blue));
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
