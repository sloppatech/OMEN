## delete_at_cursor

**Syntax:**
```rs
fn delete_at_cursor(&mut self)
```

**Description:**
Deletes the single character located immediately before the current cursor position in the input buffer. The cursor remains positioned correctly after deletion.

**Parameters:**
- None

**Returns:**
None

**Example:**
```rs
// Deletes the character currently highlighted by the cursor's position.
self.delete_at_cursor();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [char_to_byte](char_to_byte.md)
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clamp_cursor](clamp_cursor.md)
- [insert_at_cursor](insert_at_cursor.md)
- [insert_str_at_cursor](insert_str_at_cursor.md)
<!-- OMEN:SEE_ALSO:END -->
