## expand_index

**Syntax:**
```rs
fn expand_index(lines: &[String], target: usize) -> Position
```

**Description:**
Calculates the `Position` (x, y coordinates) corresponding to a flattened character index within a multi-line buffer. It iterates through lines, treating each line's length as its grapheme count and skipping one character for the newline separator. If the target exceeds the total available characters, it returns the position of the last character in the buffer.

**Parameters:**
- `lines` — A slice of strings representing the text buffer rows.
- `target` — The zero-based index to resolve into line/column coordinates.

**Returns:**
A `Position` struct containing:
- `x`: The column offset within the target line (or last line).
- `y`: The row index in the buffer.

**Example:**
```rs
// Given lines ["abc", "def"], target 4 resolves to Position { x: 1, y: 2 }
let pos = expand_index(&["abc".into(), "def".into()], 4);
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
