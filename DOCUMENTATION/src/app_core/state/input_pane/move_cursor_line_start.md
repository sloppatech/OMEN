## move_cursor_line_start

**Syntax:**
```rs
move_cursor_line_start(&mut self)
```

**Description:**
Resets the input cursor position to the beginning of the current line within the input buffer. This method calculates the index right after the last newline character (`\n`) encountered in the buffer's history.

**Example:**
```rs
// Moves the cursor back to column 0 on the current line, regardless of previous typing.
self.move_cursor_line_start();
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
