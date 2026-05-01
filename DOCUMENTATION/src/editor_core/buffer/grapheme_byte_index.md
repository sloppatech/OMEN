## grapheme_byte_index

**Syntax:**
```rs
pub fn grapheme_byte_index(line: &str, grapheme_index: usize) -> usize
```

**Description:**
Calculates the byte offset corresponding to a specific grapheme cluster index within a string line. If the requested index exceeds the number of available graphemes, it returns the total length of the line to maintain bounds safety.

**Parameters:**
- `line` — The input string slice containing text where graphemes are analyzed.
- `grapheme_index` — The zero-based position of the target grapheme cluster.

**Returns:**
The byte offset where the specified grapheme begins, or the length of the line if out of bounds.

**Example:**
```rs
let text = "Hello 世界";
let index = grapheme_byte_index(text, 1); // Returns byte index of 'e'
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
