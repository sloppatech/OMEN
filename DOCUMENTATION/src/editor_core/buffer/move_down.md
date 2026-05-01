## move_down

**Syntax:**
```rs
pub fn move_down(&mut self, selecting: bool, width: usize)
```

**Description:**
Moves the cursor down by one visual row. It handles edge cases for end-of-file selection and attempts to jump to the next wrapping line if the current line is visually wrapped.

**Parameters:**
- `selecting` — If true, initiates or extends a selection; otherwise moves the cursor normally.
- `width` — The display width (in columns) used to calculate visual row indices for wrapped text logic.

**Example:**
```rs
// Move down one line without selecting
buffer.move_down(false, 80);

// Select everything from current position down to the end of file if at EOF
buffer.move_down(true, 80);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [begin_selection](begin_selection.md)
- [finish_selection](finish_selection.md)
- [flush_pending_group](flush_pending_group.md)
- [visual_rows](visual_rows.md)
- [visual_row_index](visual_row_index.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
<!-- OMEN:SEE_ALSO:END -->
