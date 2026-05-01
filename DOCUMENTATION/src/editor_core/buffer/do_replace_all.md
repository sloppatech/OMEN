## do_replace_all

**Syntax:**
```rs
fn do_replace_all(&mut self, query: &str, replacement: &str) -> EditOutcome
```

**Description:**
Replaces all occurrences of the specified `query` string with the `replacement` string within the buffer. Returns whether any changes were actually made to the document state.

**Parameters:**
- `&self` — The mutable reference to the editor buffer instance performing the operation.
- `query: &str` — The substring pattern to search for and replace. Empty queries result in no action.
- `replacement: &str` — The string to insert in place of each matched query.

**Returns:**
- `EditOutcome::Changed` if at least one replacement occurred.
- `EditOutcome::Unchanged` if the buffer was already up-to-date, the query was empty, or no matches were found.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [to_text](to_text.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [lines_from_text](lines_from_text.md)
- [from_text](from_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
<!-- OMEN:SEE_ALSO:END -->
