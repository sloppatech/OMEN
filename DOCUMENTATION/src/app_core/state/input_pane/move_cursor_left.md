## move_cursor_left

**Syntax:**
```rs
move_cursor_left(&mut self)
```

**Description:**
Decrements the internal input cursor position by one, provided it is currently greater than zero. This simulates moving the text cursor one character to the left.

**Parameters:**
- `self` — A mutable reference to the state object containing the cursor position.

**Returns:**
None (void).

**Example:**
```rs
// Assuming 'state' holds the current input context
state.move_cursor_left();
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
