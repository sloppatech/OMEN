## move_cursor_right

**Syntax:**
```rs
move_cursor_right(&mut self)
```

**Description:**
Increments the internal cursor position by one, provided that the current cursor is not already at the end of the input buffer.

**Parameters:**
- `self` — A mutable reference to the state object containing the input buffer and cursor position.

**Returns:**
None (modifies self).

**Example:**
```rs
// Assuming 'state' holds the InputPane structure
state.move_cursor_right();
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
