## move_line_start

**Syntax:**
```rs
pub fn move_line_start(&mut self, selecting: bool)
```

**Description:**
Moves the horizontal position of all cursors to the beginning of their current line's content, respecting leading indentation. If a cursor is already at the first non-whitespace column, it moves to the absolute start (column 0).

**Parameters:**
- `selecting` — if true, starts or continues a text selection; otherwise, just moves the caret position without selecting.

**Returns:**
None (void function).

**Example:**
```rs
// Move cursor to line start without selecting
buffer.move_line_start(false);

// Extend selection from current position to line start
buffer.move_line_start(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [begin_selection](begin_selection.md)
- [finish_selection](finish_selection.md)
- [flush_pending_group](flush_pending_group.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [leading_indent_width](leading_indent_width.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
<!-- OMEN:SEE_ALSO:END -->
