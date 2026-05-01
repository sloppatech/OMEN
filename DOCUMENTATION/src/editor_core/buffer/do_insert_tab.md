## do_insert_tab

**Syntax:**
```rs
fn do_insert_tab(&mut self, size: usize) -> EditOutcome
```

**Description:**
Inserts a tab character (expanded to spaces based on `size`) at the current cursor position(s), handling multiple cursors simultaneously. The operation automatically deletes any pending selection before insertion and updates all cursor positions to reflect the new content length.

**Parameters:**
- `&mut self` — A mutable reference to the buffer instance performing the edit.
- `size: usize` — The number of spaces used to represent a single tab character (minimum 1).

**Returns:**
Always returns `EditOutcome::Changed`, indicating that the document content was modified during this operation.

**Example:**
```rs
// Inserting a tab with width 4 at all active cursors in the buffer:
let outcome = editor.buffer.do_insert_tab(4);
if outcome == EditOutcome::Changed {
    // The buffer now contains spaces where tabs were inserted, and cursors advanced.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [delete_selection_if_any](delete_selection_if_any.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [cursor_targets_desc](cursor_targets_desc.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [replace_at_positions](replace_at_positions.md)
- [grapheme_count](grapheme_count.md)
- [from_text](from_text.md)
<!-- OMEN:SEE_ALSO:END -->
