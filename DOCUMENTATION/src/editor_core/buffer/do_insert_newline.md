## do_insert_newline

**Syntax:**
```rs
fn do_insert_newline(&mut self) -> EditOutcome;
```

**Description:**
Inserts a newline at the current cursor position in all active cursors, splitting the line and preserving indentation for the new line. This operation is treated as a structural edit within the buffer's undo stack.

**Parameters:**
- None (this method operates on `self`).

**Returns:**
`EditOutcome::Changed` — indicates that the buffer content was modified by this operation.

**Example:**
```rs
// Inserts a newline at the current cursor position across all cursors
let outcome = my_buffer.do_insert_newline();
if outcome == EditOutcome::Changed {
    // Buffer state updated; new line created with preserved indentation
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [delete_selection_if_any](delete_selection_if_any.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [cursor_targets_desc](cursor_targets_desc.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [leading_indent](leading_indent.md)
- [grapheme_count](grapheme_count.md)
- [grapheme_byte_index](grapheme_byte_index.md)
<!-- OMEN:SEE_ALSO:END -->
