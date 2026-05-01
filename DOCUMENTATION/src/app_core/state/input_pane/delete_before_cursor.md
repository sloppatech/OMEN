## delete_before_cursor

**Syntax:**
```rs
&mut self
```

**Description:**
Deletes the character immediately preceding the current cursor position within the input buffer. The cursor is then moved back one position.

**Parameters:**
- `self` — A mutable reference to the input pane state, required for modifying the buffer and cursor position.

**Returns:**
None (modifies self in place).

**Example:**
```rs
// Assuming 'input_pane' is a mutable instance of the state struct
input_pane.delete_before_cursor();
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
