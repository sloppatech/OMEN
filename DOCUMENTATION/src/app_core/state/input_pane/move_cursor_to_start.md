## move_cursor_to_start

**Syntax:**
```rs
move_cursor_to_start(&mut self)
```

**Description:**
Resets the input cursor position to the beginning of the text area. This method modifies the internal state of the component.

**Parameters:**
- `self` — A mutable reference to the input pane instance, required to update the cursor state.

**Returns:**
None

**Example:**
```rs
// When focusing on a new input field, call this method first.
input_pane.move_cursor_to_start();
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
