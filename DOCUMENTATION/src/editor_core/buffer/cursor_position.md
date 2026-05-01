## cursor_position

**Syntax:**
```rs
pub fn cursor_position(&self) -> Position
```

**Description:**
Retrieves the current coordinates of the text cursor within the editor buffer.

**Returns:**
A `Position` struct containing the x and y grid coordinates of the cursor.

**Example:**
```rs
let pos = buffer.cursor_position();
println!("Cursor at X: {}, Y: {}", pos.x, pos.y);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position_2.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
