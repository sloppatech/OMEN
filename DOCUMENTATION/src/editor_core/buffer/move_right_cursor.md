## move_right_cursor

**Syntax:**
```rs
fn move_right_cursor(buffer: &EditorBuffer, cursor: &mut Cursor)
```

**Description:**
Moves the editor cursor one position to the right. If at the end of a line, it wraps to the first column of the next line if available. It also synchronizes `desired_x` with the new `x` coordinate.

**Parameters:**
- `buffer` — A reference to the `EditorBuffer` containing text data and metadata (line lengths, total lines).
- `cursor` — A mutable reference to the `Cursor` representing the current editor selection position (`x`, `y`) and visual state.

**Returns:**
None (void function).

**Example:**
```rs
// Move cursor right, handling line wrapping automatically
move_right_cursor(&editor_buffer, &mut editor_cursor);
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
