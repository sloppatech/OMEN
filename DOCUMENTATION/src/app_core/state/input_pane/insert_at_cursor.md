## insert_at_cursor

**Syntax:**
```rs
fn insert_at_cursor(&mut self, c: char)
```

**Description:**
Inserts the specified character into the input buffer at the current cursor position. It automatically advances the internal cursor pointer by one position after insertion.

**Parameters:**
- `c` — The single character that should be inserted into the text buffer.

**Example:**
```rs
// Assuming 'self' refers to an InputPane instance
pane.insert_at_cursor('A'); 
// The character 'A' is now at the cursor position, and the cursor moves right.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [char_to_byte](char_to_byte.md)
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clamp_cursor](clamp_cursor.md)
- [insert_str_at_cursor](insert_str_at_cursor.md)
- [delete_before_cursor](delete_before_cursor.md)
<!-- OMEN:SEE_ALSO:END -->
