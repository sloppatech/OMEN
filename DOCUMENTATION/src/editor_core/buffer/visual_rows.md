## visual_rows

**Syntax:**
```rs
pub fn visual_rows(&self, width: usize) -> Vec<VisualRow>
```

**Description:**
Calculates the visual layout of all lines in the buffer by wrapping text segments to a specified column width. Returns a vector where each entry represents a single screen row containing the source line index and character offsets for that segment. If the buffer is empty, it returns a single empty row at offset 0,0.

**Parameters:**
- `width` — The maximum number of columns per visual row; automatically adjusted to be at least 8 if smaller.

**Returns:**
A vector of `VisualRow` structs, where each struct contains the original line index and the start/end character indices for that specific visual segment.

**Example:**
```rs
// Given a buffer with one line "Hello World" (11 chars)
let rows = buffer.visual_rows(5);
// Returns 3 VisualRows: ["Hello", " Worl", "d"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wrap_segments](wrap_segments.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
<!-- OMEN:SEE_ALSO:END -->
