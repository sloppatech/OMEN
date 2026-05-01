## selection_range

**Syntax:**
```rs
pub fn selection_range(&self) -> Option<(Position, Position)>
```

**Description:**
Returns the start and end positions of the current text selection as a tuple. If no active selection exists (i.e., the anchor equals the cursor), it returns `None`.

**Parameters:**
- None

**Returns:**
An `Option` containing a tuple `(Position, Position)` representing the range `[start, end]`, or `None` if there is no selection. The positions are always ordered from lower to higher value regardless of anchor direction.

**Example:**
```rs
// Assuming an active selection between line 10 and line 20:
let range = buffer.selection_range();
match range {
    Some((start, end)) => println!("Selection range: {} to {}", start.line, end.line),
    None => println!("No selection"),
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
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
