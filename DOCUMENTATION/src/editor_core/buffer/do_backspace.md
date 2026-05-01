## do_backspace

**Syntax:**
```rs
fn do_backspace(&mut self) -> EditOutcome
```

**Description:**
Removes the character immediately preceding the cursor or merges lines if the cursor is at the start of a line. It handles both single-line deletions and line merging across multiple cursors, returning an outcome indicating whether the buffer was modified.

**Parameters:**
- None (Method on `EditorCore`/buffer context).

**Returns:**
An `EditOutcome` enum value: `Changed` if characters were deleted or lines merged; `Unchanged` if no deletion could occur (e.g., cursor at document start with empty selection); or implicitly handled via the edit lifecycle.

**Example:**
```rs
// Simulating a backspace operation on an editor instance
let outcome = editor.do_backspace();

match outcome {
    EditOutcome::Changed => println!("Character deleted or lines merged."),
    EditOutcome::Unchanged => println!("Nothing to delete (start of document)."),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [line_len](line_len.md)
- [delete_selection_if_any](delete_selection_if_any.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [cursor_targets_desc](cursor_targets_desc.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [grapheme_byte_index](grapheme_byte_index.md)
- [from_text](from_text.md)
<!-- OMEN:SEE_ALSO:END -->
