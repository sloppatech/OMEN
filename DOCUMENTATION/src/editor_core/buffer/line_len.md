## line_len

**Syntax:**
```rs
pub fn line_len(&self, y: usize) -> usize;
```

**Description:**
Returns the visual length of a specific text line in the buffer, calculated as the count of grapheme clusters rather than raw byte or character counts. This ensures accurate handling of complex Unicode characters and combining marks.

**Parameters:**
- `y` — The zero-based index of the line within the buffer to measure.

**Returns:**
The number of grapheme clusters in the specified line, representing its visual width in terms of user-perceived characters.

**Example:**
```rs
// Get the visual length of the 5th line (index 4)
let len = buffer.line_len(4);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [grapheme_count](grapheme_count.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
