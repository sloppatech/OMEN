## clamp_cursor

**Syntax:**
```rs
fn clamp_cursor(&mut self)
```

**Description:**
Clamps the internal input cursor position to ensure it does not exceed the total number of characters in the input buffer. This is typically called after modifying the input buffer's content.

**Parameters:**
- `self` — A mutable reference to the state object containing the input buffer and cursor position.

**Returns:**
None

**Example:**
```rs
// After removing text, ensure the cursor stays within bounds.
state.clamp_cursor();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [char_to_byte](char_to_byte.md)
- [insert_at_cursor](insert_at_cursor.md)
- [insert_str_at_cursor](insert_str_at_cursor.md)
- [delete_before_cursor](delete_before_cursor.md)
<!-- OMEN:SEE_ALSO:END -->
