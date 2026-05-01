## cursor_position

**Syntax:**
```rs
fn cursor_position(cursor: &Cursor) -> Position;
```

**Description:**
Creates and returns a `Position` structure representing the current X and Y coordinates of the provided cursor.

**Parameters:**
- `cursor` — A reference to the `Cursor` object whose coordinates are being retrieved.

**Returns:**
A new `Position` instance containing the `x` and `y` values from the input cursor.

**Example:**
```rs
let pos = cursor_position(&active_cursor);
// pos.x and pos.y now hold the cursor's location
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
