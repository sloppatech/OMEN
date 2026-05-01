## wrap_segments

**Syntax:**
```rs
fn wrap_segments(line: &str, width: usize) -> Vec<(usize, usize)>
```

**Description:**
Computes wrapped line segments using grapheme cluster boundaries, optimizing for whitespace to prevent mid-word breaks.

**Parameters:**
- `line` — Input text string to be processed.
- `width` — Maximum number of grapheme clusters allowed per segment.

**Returns:**
Vector of tuples containing start and end indices into the original string's grapheme sequence for each valid segment.

**Example:**
```rs
let segments = wrap_segments("Hello World", 5);
// Returns vector of index ranges representing wrapped lines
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
