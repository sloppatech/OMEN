## selected_text

**Syntax:**
```rs
pub fn selected_text(&self) -> Option<String>
```

**Description:**
Retrieves the text content currently selected within the editor buffer. Returns `None` if a valid selection range does not exist.

**Returns:**
The selected text as an optional string, or `None` when no selection is active.

**Example:**
```rs
let text = buffer.selected_text();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [selection_range](selection_range.md)
- [text_in_range](text_in_range.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
