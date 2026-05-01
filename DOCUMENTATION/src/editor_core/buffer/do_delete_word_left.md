## do_delete_word_left

**Syntax:**
```rs
fn do_delete_word_left(&mut self) -> EditOutcome;
```

**Description:**
Deletes the word immediately to the left of the cursor or selection. If a selection exists, it deletes that first; otherwise, it moves the caret left by one word boundary and removes any resulting selected text.

**Parameters:**
None (instance method).

**Returns:**
`EditOutcome::Changed` if an edit was performed, `EditOutcome::Unchanged` if no characters were deleted.

**Example:**
```rs
// Assuming a cursor at the end of "hello world"
cursor = do_delete_word_left(); 
// Result: "hello worl", cursor positioned after 'w'
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [selection_range](selection_range.md)
- [delete_selection_if_any](delete_selection_if_any.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [move_word_left_internal](move_word_left_internal.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
<!-- OMEN:SEE_ALSO:END -->
