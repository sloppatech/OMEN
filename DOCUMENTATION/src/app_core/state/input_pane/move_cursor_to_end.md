## move_cursor_to_end

**Syntax:**
```rs
move_cursor_to_end(&mut self)
```

**Description:**
Sets the internal cursor position to match the total number of characters currently held in the input buffer, effectively moving the cursor to the end of the text.

**Parameters:**
- `self` — The instance containing the input state and buffer.

**Returns:**
None

**Example:**
```rs
// Assume self is an initialized InputPaneState instance
self.move_cursor_to_end(); 
// Now self.input_cursor equals the length of self.input_buffer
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
