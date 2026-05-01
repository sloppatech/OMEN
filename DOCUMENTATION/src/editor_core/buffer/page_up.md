## page_up

**Syntax:**
```rs
pub fn page_up(&mut self, selecting: bool, page: usize, width: usize)
```

**Description:**
Moves the cursor vertically upwards by the specified number of pages or lines within the buffer. If `selecting` is true, it initiates a selection mode before moving.

**Parameters:**
- `selecting` — Whether to begin a new text selection operation.
- `page` — The number of vertical moves (pages/lines) to perform for each cursor.
- `width` — The width context used by the movement logic to calculate line boundaries.

**Example:**
```rs
// Move up 5 lines starting a selection
editor.page_up(true, 5, buffer_width);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [begin_selection](begin_selection.md)
- [finish_selection](finish_selection.md)
- [flush_pending_group](flush_pending_group.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [move_vertical_cursor](move_vertical_cursor.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
<!-- OMEN:SEE_ALSO:END -->
