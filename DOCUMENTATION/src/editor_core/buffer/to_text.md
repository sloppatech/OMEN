## to_text

**Syntax:**
```rs
pub fn to_text(&self) -> String;
```

**Description:**
Converts the buffer's internal line collection into a single formatted string. The function joins all stored lines using a newline character as a separator.

**Parameters:**
None.

**Returns:**
A `String` containing the complete text content of the buffer, with each original line separated by `\n`.

**Example:**
```rs
// Assuming 'buffer' contains lines ["Line 1", "Line 2"]
let text: String = buffer.to_text();
// Result: "Line 1\nLine 2"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_text](from_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
- [cursor_visual_position](cursor_visual_position.md)
<!-- OMEN:SEE_ALSO:END -->
