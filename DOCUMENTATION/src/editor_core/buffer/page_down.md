## page_down

**Syntax:**
```rs
pub fn page_down(&mut self, selecting: bool, page: usize, width: usize)
```

**Description:**
Moves the cursor(s) vertically down by the specified number of pages within the buffer. If `selecting` is true, it prepares the editor to extend an existing selection; otherwise, it moves the caret without selecting.

**Parameters:**
- `selecting` — Indicates whether the operation should initiate or continue a text selection (`true`) or simply move the cursor (`false`).
- `page` — The number of pages to move down.
- `width` — The horizontal width (number of columns) used to calculate vertical page boundaries for each line wrap.

**Returns:**
None (void).

**Example:**
```rs
// Move down 2 pages without selecting text
buffer.page_down(false, 2, 80);

// Move down 1 page and start a selection
buffer.page_down(true, 1, 80);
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
