## move_line_end

**Syntax:**
```rs
pub fn move_line_end(&mut self, selecting: bool)
```

**Description:**
Moves the cursor to the end of the current line for all active cursors. It optionally initiates or continues a text selection based on the `selecting` flag.

**Parameters:**
- `selecting` — If true, begins a new selection at the current position before moving; otherwise, it simply moves the cursor without extending a selection.

**Returns:**
None (void function).

**Example:**
```rs
// Move cursor to end of line and start selecting text
editor.move_line_end(true); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [line_len](line_len.md)
- [begin_selection](begin_selection.md)
- [finish_selection](finish_selection.md)
- [flush_pending_group](flush_pending_group.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
<!-- OMEN:SEE_ALSO:END -->
