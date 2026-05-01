## move_right

**Syntax:**
```rs
pub fn move_right(&mut self, selecting: bool)
```

**Description:**
Moves the cursor(s) one position to the right within the buffer. If `selecting` is true, it initiates or extends a selection; otherwise, it simply moves the insertion point without selecting text.

**Parameters:**
- `&self` — The editor buffer instance being modified (passed by mutable reference).
- `selecting: bool` — A flag indicating whether to start/extend a selection (`true`) or just move the cursor (`false`).

**Example:**
```rs
// Move cursor right without selecting text
editor.move_right(false);

// Start a selection and move right
editor.move_right(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [begin_selection](begin_selection.md)
- [finish_selection](finish_selection.md)
- [flush_pending_group](flush_pending_group.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [move_right_cursor](move_right_cursor.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
<!-- OMEN:SEE_ALSO:END -->
