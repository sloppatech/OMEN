## do_insert_char

**Syntax:**
```rs
fn do_insert_char(&mut self, ch: char) -> EditOutcome;
```

**Description:**
Inserts a specified character into the buffer at all current cursor positions. This operation handles selection deletion and updates cursor coordinates to reflect the insertion.

**Parameters:**
- `ch` — The character to be inserted into the buffer lines.

**Returns:**
`EditOutcome::Changed` indicating that the buffer state was modified.

**Example:**
```rs
// Inserts 'X' at all active cursors in the editor buffer
let result = buffer.do_insert_char('X');
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [delete_selection_if_any](delete_selection_if_any.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [cursor_targets_desc](cursor_targets_desc.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [grapheme_byte_index](grapheme_byte_index.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
<!-- OMEN:SEE_ALSO:END -->
