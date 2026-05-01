## flatten_index

**Syntax:**
```rs
fn flatten_index(lines: &[String], position: Position) -> usize
```

**Description:**
Calculates the absolute byte offset (or logical index) in a buffer corresponding to a specific line and column `Position`. It sums the lengths of all preceding lines, accounting for newline characters.

**Parameters:**
- `lines` — A slice of strings representing the buffer contents.
- `position` — The target location specified by its row (`y`) and column (`x`).

**Returns:**
The zero-based index in the flattened buffer content up to the specified position. If the `y` coordinate exceeds the number of lines, it returns the total length including a newline for the final line (if present).

**Example:**
```rs
// Given: lines = ["Hello", "World"], position = Position { x: 1, y: 0 }
// Result: 1 ("H" is at index 0, "e" is at index 1)
let offset = flatten_index(lines, position);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [grapheme_count](grapheme_count.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
<!-- OMEN:SEE_ALSO:END -->
