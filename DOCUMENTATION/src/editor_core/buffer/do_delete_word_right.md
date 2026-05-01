## do_delete_word_right

**Syntax:**
```rs
fn do_delete_word_right(&mut self) -> EditOutcome;
```

**Description:**
Deletes the word immediately following the cursor. If a selection exists, it deletes that selection first; otherwise, it moves the cursor to the start of the next word and attempts to select and delete that word range without moving the cursor position permanently.

**Parameters:**
- None. The method operates on the internal state of the `EditorCore` instance (`self`).

**Returns:**
- `EditOutcome::Changed` if an edit operation (deletion or selection expansion) occurred successfully.
- `EditOutcome::Unchanged` if no characters were deleted and the cursor did not move past any word boundary.

**Example:**
```rs
// Assuming a buffer containing "Hello World" with cursor at 'H':
// Calling do_delete_word_right() will:
// 1. Move cursor to start of 'World' (selecting "World")
// 2. Delete "World".
// Resulting buffer: "Hello "
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position.md)
- [selection_range](selection_range.md)
- [delete_selection_if_any](delete_selection_if_any.md)
- [begin_edit](begin_edit.md)
- [finish_edit](finish_edit.md)
- [move_word_right_internal](move_word_right_internal.md)
- [cursor_position](cursor_position_2.md)
- [from_text](from_text.md)
<!-- OMEN:SEE_ALSO:END -->
