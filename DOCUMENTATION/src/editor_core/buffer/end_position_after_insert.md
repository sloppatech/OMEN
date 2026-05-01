## end_position_after_insert

**Syntax:**
```rs
fn end_position_after_insert(_lines: &[String], start: Position, text: &str) -> Position
```

**Description:**
Calculates the cursor position following a text insertion by accounting for multiline content and grapheme cluster widths.

**Parameters:**
- `_lines` — The current buffer lines (unused in this calculation).
- `start` — The initial cursor coordinates before the insertion occurs.
- `text` — The string content being inserted into the editor buffer.

**Returns:**
The new `Position` indicating where the cursor should be placed after processing the text.

**Example:**
```rs
// Inserting "Hello" at (0, 0) results in position (0, 5)
let next_pos = end_position_after_insert(&[], Position { y: 0, x: 0 }, "Hello");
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
