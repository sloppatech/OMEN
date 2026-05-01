## cursor_visual_position

**Syntax:**
```rs
pub fn cursor_visual_position(&self, width: usize) -> (usize, usize)
```

**Description:**
Calculates and returns the visual row and column indices of the current cursor position based on a given display width. It accounts for text wrapping by iterating through visual rows or falling back to a direct calculation if the exact wrap point is not found in the iteration loop.

**Parameters:**
- `width` — The total width of the editor viewport, used to determine how lines are wrapped visually.

**Returns:**
A tuple `(usize, usize)` representing the visual row index and the column offset within that row where the cursor is located.

**Example:**
```rs
// Calculate cursor location assuming an 80-column wide buffer
let (row, col) = editor.cursor_visual_position(80);
println!("Cursor is at visual line {}, column {}", row, col);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position.md)
- [visual_rows](visual_rows.md)
- [visual_row_index](visual_row_index.md)
- [cursor_position](cursor_position_2.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
<!-- OMEN:SEE_ALSO:END -->
