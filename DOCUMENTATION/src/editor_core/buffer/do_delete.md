## do_delete

**Syntax:**
```rs
fn do_delete(&mut self) -> EditOutcome;
```

**Description:**
Performs a delete operation on the buffer, handling either the removal of selected text or characters/lines at the cursor. Returns `Changed` if any modification occurred, otherwise returns `Unchanged`.

**Parameters:**
- None (method operates on `self`).

**Returns:**
An `EditOutcome` value indicating whether the buffer was modified (`Changed`) or not (`Unchanged`).

**Example:**
```rs
// Trigger a delete operation in an editor instance
let outcome = my_buffer.do_delete();
if outcome == EditOutcome::Changed {
    println!("Content was deleted.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [line_len](line_len.md)
- [delete_selection_if_any](delete_selection_if_any.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [cursor_targets_desc](cursor_targets_desc.md)
- [grapheme_byte_index](grapheme_byte_index.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
<!-- OMEN:SEE_ALSO:END -->
