## move_cursor_line_end

**Syntax:**
```rs
move_cursor_line_end(&mut self)
```

**Description:**
Moves the input cursor position to the end of the current line within the input buffer. If the cursor is already at the end of a line and there are no further newlines, it moves the cursor to the absolute end of the entire input buffer.

**Parameters:**
- `self` — A mutable reference to the state object containing the input buffer and cursor position.

**Returns:**
None

**Example:**
```rs
// Moves the cursor to the rightmost printable character or the end of the text block.
state.move_cursor_line_end();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [char_to_byte](char_to_byte.md)
- [clamp_cursor](clamp_cursor.md)
- [insert_at_cursor](insert_at_cursor.md)
- [insert_str_at_cursor](insert_str_at_cursor.md)
<!-- OMEN:SEE_ALSO:END -->
