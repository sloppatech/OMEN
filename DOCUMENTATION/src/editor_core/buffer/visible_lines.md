## visible_lines

**Syntax:**
```rs
pub fn visible_lines(&self, height: usize, width: usize) -> Vec<VisibleLine>
```

**Description:**
Calculates the list of lines currently visible on the screen based on the given dimensions and scroll offset. It processes visual rows to extract text segments, apply selection highlighting, and identify secondary cursor positions within the viewport.

**Parameters:**
- `height` — The number of vertical rows (lines) to retrieve from the buffer.
- `width` — The horizontal width used to determine how the buffer wraps into visual rows.

**Returns:**
A vector of `VisibleLine` structs, each containing the text content, an optional selection range for that line, and a list of secondary cursor column offsets relative to the start of the visible line segment.

**Example:**
```rs
let lines = buffer.visible_lines(24, 80);
for line in &lines {
    println!("{}", line.text);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [selection_range](selection_range.md)
- [visual_rows](visual_rows.md)
- [wrapped_selection](wrapped_selection.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
<!-- OMEN:SEE_ALSO:END -->
