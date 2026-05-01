## wrapped_selection

**Syntax:**
```rs
fn wrapped_selection(row: &VisualRow, start: Position, end: Position) -> Option<(usize, usize)>
```

**Description:**
Computes the intersection of a logical selection range with a specific visual row. Returns normalized offsets relative to the row's starting column if an overlap exists.

**Parameters:**
- `row` — The visual line context containing start/end indices for the current view.
- `start` — The global start position (line/column) of the target selection range.
- `end` — The global end position (line/column) of the target selection range.

**Returns:**
A tuple `(usize, usize)` representing relative offsets within the row if an intersection exists; otherwise returns `None`.

**Example:**
```rs
// Retrieve clipped selection bounds for a specific visual row
if let Some((offset_start, offset_end)) = wrapped_selection(&visual_row, sel_start, sel_end) {
    // Use offsets to render highlight within this row
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
