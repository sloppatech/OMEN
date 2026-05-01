## char_to_byte

**Syntax:**
```rs
fn char_to_byte(&self, char_idx: usize) -> usize
```

**Description:**
Retrieves the byte index corresponding to a given character index within the input buffer. If the character index is out of bounds, it returns the total length of the buffer.

**Parameters:**
- `char_idx` — The zero-based index of the character whose byte position is required.

**Returns:**
The byte offset (usize) corresponding to the specified character index.

**Example:**
```rs
// Get the byte index for the third character (index 2).
let byte_pos = state.char_to_byte(2);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clamp_cursor](clamp_cursor.md)
- [insert_at_cursor](insert_at_cursor.md)
- [insert_str_at_cursor](insert_str_at_cursor.md)
- [delete_before_cursor](delete_before_cursor.md)
<!-- OMEN:SEE_ALSO:END -->
