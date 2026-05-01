## move_vertical_cursor

**Syntax:**
```rs
fn move_vertical_cursor(buffer: &EditorBuffer, cursor: &mut Cursor, width: usize, delta: isize);
```

**Description:**
Moves the editor cursor vertically by a specified number of rows relative to its current visual position. The calculation accounts for line wrapping and ensures the target row remains within the visible buffer boundaries.

**Parameters:**
- `buffer` — The editor buffer containing the text content and layout information.
- `cursor` — A mutable reference to the cursor structure, which is updated with new coordinates after movement.
- `width` — The display width used to calculate visual rows; clamped to a minimum of 8 pixels.
- `delta` — The number of rows to move; positive values move down, negative values move up.

**Example:**
```rs
// Move cursor 2 lines down in an editor with a viewport width of 100 characters
move_vertical_cursor(buffer, &mut my_cursor, 100, 2);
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
