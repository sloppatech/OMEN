## from_text

**Syntax:**
```rs
pub fn from_text(text: &str) -> Self;
```

**Description:**
Creates a new `Buffer` instance initialized with the provided text. If the input string is empty or contains no newline characters, it initializes the buffer with a single empty line.

**Parameters:**
- `text` — The source string used to populate the initial lines of the buffer.

**Returns:**
A new `Buffer` object containing the split text and default cursor/scrolling state.

**Example:**
```rs
let buffer = Buffer::from_text("Hello\nWorld");
// Result: buffer.lines == ["Hello", "World"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
- [cursor_visual_position](cursor_visual_position.md)
<!-- OMEN:SEE_ALSO:END -->
