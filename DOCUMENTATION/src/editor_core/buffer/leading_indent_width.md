## leading_indent_width

**Syntax:**
```rs
fn leading_indent_width(line: &str) -> usize
```

**Description:**
Calculates the visual width of the leading indentation portion of a text line, measured in grapheme clusters.

**Parameters:**
- `line` — The source string slice to analyze for leading whitespace or tab characters.

**Returns:**
The count of grapheme clusters representing only the leading indentation segment of the input.

**Example:**
```rs
let indent_width = leading_indent_width("   Hello"); // Returns width of "   "
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [leading_indent](leading_indent.md)
- [grapheme_count](grapheme_count.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
<!-- OMEN:SEE_ALSO:END -->
