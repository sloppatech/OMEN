## cursor_targets_desc

**Syntax:**
```rs
fn cursor_targets_desc(&self) -> Vec<Position>
```

**Description:**
Returns a sorted and deduplicated list of all active cursor positions in the buffer, prioritized from bottom to top. This includes both the primary cursor location and any additional cursors defined by `extra_cursors`.

**Parameters:**
- None

**Returns:**
A vector containing unique `Position` values representing all current cursor locations, sorted in descending order (highest line/column first).

**Example:**
```rs
// Retrieve all unique cursor positions for rendering or range selection
let cursors: Vec<Position> = editor.cursor_targets_desc();
for pos in cursors {
    // Process each unique cursor location
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position.md)
- [cursor_position](cursor_position_2.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
<!-- OMEN:SEE_ALSO:END -->
