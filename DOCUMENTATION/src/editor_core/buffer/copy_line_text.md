## copy_line_text

**Syntax:**
```rs
pub fn copy_line_text(&self) -> String
```

**Description:**
Returns the text of the current line as a string. If there is another line following the cursor, it appends a newline character; otherwise, it returns the raw line content without a trailing newline.

**Parameters:**
None

**Returns:**
The text of the current line, optionally terminated with `\n` depending on whether a subsequent line exists in the buffer.

**Example:**
```rs
// Assuming cursor is at row 0 and there are more lines:
// Returns "Some text\n"

// Assuming cursor is at the last row:
// Returns "Last text" (no newline)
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
