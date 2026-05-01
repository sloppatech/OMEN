## do_replace_selection_or_insert

**Syntax:**
```rs
fn do_replace_selection_or_insert(&mut self, text: &str) -> EditOutcome
```

**Description:**
Replaces any currently selected content with the provided `text` string, or inserts the text at the current cursor position if no selection exists. It updates the editor state to reflect this change and moves the cursor to the end of the newly inserted text.

**Parameters:**
- `text` — The string content to insert into the buffer.

**Returns:**
An `EditOutcome::Changed` value indicating that the buffer has been modified.

**Example:**
```rs
// Inserts "Hello" at the current cursor location if nothing is selected,
// or replaces the selected text with "Hello".
let result: EditOutcome = editor.do_replace_selection_or_insert("Hello");
if result == EditOutcome::Changed {
    println!("Buffer updated successfully.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position.md)
- [delete_selection_if_any](delete_selection_if_any.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [cursor_position](cursor_position_2.md)
- [replace_at_positions](replace_at_positions.md)
- [end_position_after_insert](end_position_after_insert.md)
- [from_text](from_text.md)
<!-- OMEN:SEE_ALSO:END -->
