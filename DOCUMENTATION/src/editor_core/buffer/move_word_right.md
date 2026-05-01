## move_word_right

**Syntax:**
```rs
pub fn move_word_right(&mut self, selecting: bool)
```

**Description:**
Moves the cursor one word to the right within the editor buffer. If `selecting` is true, it extends the current selection; otherwise, it moves the caret without extending a selection.

**Parameters:**
- `selecting` — A boolean flag indicating whether to extend an existing selection (`true`) or just move the cursor (`false`).

**Example:**
```rs
// Move cursor one word right without selecting
buffer.move_word_right(false);

// Extend selection one word to the right
buffer.move_word_right(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [flush_pending_group](flush_pending_group.md)
- [move_word_right_internal](move_word_right_internal.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
<!-- OMEN:SEE_ALSO:END -->
