## delete_selection_if_any

**Syntax:**
```rs
fn delete_selection_if_any(&mut self) -> bool
```

**Description:**
Deletes the current text selection if one exists, merging the remaining lines or characters as necessary. If no selection is present, it returns immediately without modification.

**Returns:**
`true` if a selection was found and deleted; `false` otherwise.

**Example:**
```rs
if editor.delete_selection_if_any() {
    // Selection removed, cursor moved to start of previous selection
} else {
    // No active selection
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [selection_range](selection_range.md)
- [grapheme_byte_index](grapheme_byte_index.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
<!-- OMEN:SEE_ALSO:END -->
