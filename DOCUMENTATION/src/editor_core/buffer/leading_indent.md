## leading_indent

**Syntax:**
```rs
pub fn leading_indent(line: &str) -> String;
```

**Description:**
Extracts and returns the sequence of leading whitespace characters (spaces or tabs) from the provided line. This function is used to preserve indentation when modifying text within a buffer.

**Parameters:**
- `line` — The input string slice to scan for leading whitespace.

**Returns:**
A new `String` containing only the contiguous whitespace found at the beginning of the input, or an empty string if no such characters exist.

**Example:**
```rs
let text = "    \t  Indented line";
let indent = leading_indent(text); // Returns "    \t"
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
