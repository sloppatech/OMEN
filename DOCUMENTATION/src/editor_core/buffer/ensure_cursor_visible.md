## ensure_cursor_visible

**Syntax:**
```rs
pub fn ensure_cursor_visible(&mut self, width: usize, height: usize)
```

**Description:**
Adjusts the scroll offset (`scroll_y`) to ensure the current cursor position remains visible within the viewport of the specified dimensions. It also clamps the vertical scroll range to the available content and resets the horizontal scroll offset.

**Parameters:**
- `width` — The width of the viewport in characters; used to calculate visual rows and minimum buffer size (minimum 8).
- `height` — The height of the viewport in lines; used to determine how many rows can be displayed at once for scrolling calculations.

**Example:**
```rs
// Ensure cursor is visible when resizing a terminal window or changing font size
editor.ensure_cursor_visible(80, 24);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position.md)
- [visual_rows](visual_rows.md)
- [visual_row_index](visual_row_index.md)
- [cursor_position](cursor_position_2.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
<!-- OMEN:SEE_ALSO:END -->
