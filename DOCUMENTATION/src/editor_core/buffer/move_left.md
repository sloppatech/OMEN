## move_left

**Syntax:**
```rs
pub fn move_left(&mut self, selecting: bool)
```

**Description:**
Moves the cursor(s) to the left within the buffer. If `selecting` is true, it initiates a selection operation instead of simply moving the caret.

**Parameters:**
- `self` — The mutable editor instance containing the cursors and buffer state.
- `selecting` — A boolean flag indicating whether to start a new selection (true) or just move the cursor (false).

**Example:**
```rs
// Move cursor left without starting a selection
editor.move_left(false);

// Start selecting characters to the left of the current position
editor.move_left(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [begin_selection](begin_selection.md)
- [finish_selection](finish_selection.md)
- [flush_pending_group](flush_pending_group.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [move_left_cursor](move_left_cursor.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
<!-- OMEN:SEE_ALSO:END -->
