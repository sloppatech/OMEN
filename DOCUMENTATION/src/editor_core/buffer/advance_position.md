## advance_position

**Syntax:**
```rs
fn advance_position(lines: &[String], start: Position, grapheme_delta: usize) -> Position;
```

**Description:**
Computes a new cursor position by advancing the current `start` location by a specified number of graphemes within the buffer structure. It handles the conversion between multi-line indices and linear offsets internally.

**Parameters:**
- `lines` — The slice of strings containing the current buffer content to be indexed.
- `start` — The initial Position from which the calculation begins.
- `grapheme_delta` — The unsigned integer offset indicating how many graphemes to advance forward.

**Returns:**
A new Position resulting from moving the start position by the delta amount across the text lines.

**Example:**
```rs
// Advance cursor one grapheme forward
let next_pos = advance_position(&buffer.lines, current_cursor, 1);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [flatten_index](flatten_index.md)
- [expand_index](expand_index.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
<!-- OMEN:SEE_ALSO:END -->
