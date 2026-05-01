## move_up

**Syntax:**
```rs
pub fn move_up(&mut self, selecting: bool, width: usize)
```

**Description:**
Moves the cursor(s) up by one line within the buffer. If in selection mode and already at the top of the document (line 0), it extends the selection to the end of that line instead of moving the cursor position.

**Parameters:**
- `selecting` — Determines whether to extend a current selection (`true`) or start a new one (`false`).
- `width` — The width parameter passed to the underlying vertical movement logic (used for multi-cursor handling).

**Example:**
```rs
// Move cursor up, starting a new selection if not already selecting
buffer.move_up(false, 0);

// Extend existing selection upward; if at line 0, select entire top line
buffer.move_up(true, 0);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [line_len](line_len.md)
- [begin_selection](begin_selection.md)
- [finish_selection](finish_selection.md)
- [flush_pending_group](flush_pending_group.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [move_vertical_cursor](move_vertical_cursor.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
<!-- OMEN:SEE_ALSO:END -->
