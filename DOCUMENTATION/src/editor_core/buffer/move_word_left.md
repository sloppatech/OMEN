## move_word_left

**Syntax:**
```rs
pub fn move_word_left(&mut self, selecting: bool)
```

**Description:**
Moves the cursor to the beginning of the previous word within the text buffer. The operation behavior depends on the `selecting` flag regarding selection range handling.

**Parameters:**
- `selecting` — If true, extends the current selection range; if false, resets selection and moves only the caret position.

**Example:**
```rs
// Move caret left one word without selecting text
buffer.move_word_left(false);

// Extend selection left by one word
buffer.move_word_left(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [flush_pending_group](flush_pending_group.md)
- [move_word_left_internal](move_word_left_internal.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
<!-- OMEN:SEE_ALSO:END -->
