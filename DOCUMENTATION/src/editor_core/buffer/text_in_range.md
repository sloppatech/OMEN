## text_in_range

**Syntax:**
```rs
fn text_in_range(&self, start: Position, end: Position) -> String
```

**Description:**
Extracts the substring defined by the `start` and `end` positions within the editor buffer. It correctly handles multi-line selections and preserves grapheme clusters to ensure proper character representation.

**Parameters:**
- `start` — The starting position of the range (line `y`, column `x`).
- `end` — The ending position of the range (line `y`, column `x`).

**Returns:**
The concatenated string content between the start and end positions, inclusive of newlines where applicable.

**Example:**
```rs
// Extracts text from line 2, char 5 to line 4, char 10
let selected_text: String = buffer.text_in_range(start_pos, end_pos);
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
