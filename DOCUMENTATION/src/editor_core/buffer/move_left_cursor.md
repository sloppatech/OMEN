## move_left_cursor

**Syntax:**
```rs
fn move_left_cursor(buffer: &EditorBuffer, cursor: &mut Cursor)
```

**Description:**  
Moves the cursor one position left in the buffer, wrapping to the last character of the previous line if at the start of a line. Updates `desired_x` to match the new column for rendering/input handling.

**Parameters:**
- `buffer` — Reference to the editor content buffer (provides line lengths).
- `cursor` — Mutable cursor position reference to modify (`x`, `y`).

**Example:**
```rs
move_left_cursor(&editor_buffer, &mut cursor);
// Moves cursor left or wraps to end of previous line.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [line_len](line_len.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
