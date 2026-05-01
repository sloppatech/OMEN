## do_cut_line

**Syntax:**
```rs
fn do_cut_line(&mut self) -> EditOutcome
```

**Description:**
Removes the current line from the buffer and moves the cursor to the beginning of the previous line (or start of buffer if at the top). This operation is treated as a structural edit, affecting undo history.

**Parameters:**
- `self` — The mutable editor buffer instance containing the lines and cursor state.

**Returns:**
`EditOutcome::Changed` — Indicates that the document content was modified by this operation.

**Example:**
```rs
// Cuts the current line in an open editor buffer
let outcome = my_buffer.do_cut_line();
if outcome == EditOutcome::Changed {
    println!("Line removed successfully.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [copy_line_text](copy_line_text.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
<!-- OMEN:SEE_ALSO:END -->
