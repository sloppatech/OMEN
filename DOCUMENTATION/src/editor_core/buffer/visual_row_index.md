## visual_row_index

**Syntax:**
```rs
fn visual_row_index(&self, width: usize, position: Position) -> usize
```

**Description:**
Calculates the visible line number (visual row index) for a given logical text `position` based on a specific display `width`. It accounts for soft wrapping by iterating through lines and accumulating segment counts until the target line is found.

**Parameters:**
- `width` — The column width used to determine where lines wrap; minimum value of 8 if provided value is smaller.
- `position` — A `Position` struct containing the logical `(x, y)` coordinates (column index and row index) within the buffer.

**Returns:**
The zero-based index representing the visual line number on the screen corresponding to the given logical position.

**Example:**
```rs
// Calculate which visual row a cursor at column 20 of line 5 falls into 
// when the editor width is set to 40 columns.
let visual_row = buffer.visual_row_index(40, Position { x: 20, y: 5 });
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wrap_segments](wrap_segments.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
<!-- OMEN:SEE_ALSO:END -->
