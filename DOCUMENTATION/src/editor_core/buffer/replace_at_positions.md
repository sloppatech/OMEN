## replace_at_positions

**Syntax:**
```rs
fn replace_at_positions(lines: &mut Vec<String>, positions: &[Position], text: &str)
```

**Description:**
Inserts the provided `text` into the buffer at multiple `positions`. It handles multi-line insertions by splitting the input and adjusting line indices to accommodate new lines. Positions are processed in reverse order to ensure that earlier insertions do not invalidate indices for subsequent ones.

**Parameters:**
- `lines` — A mutable reference to the vector of strings representing the buffer lines.
- `positions` — A slice of `Position` structs indicating where each insertion should occur (column and row).
- `text` — The string content to insert; may contain newlines for multi-line replacements.

**Returns:**
None (void function).

**Example:**
```rs
// Insert "Hello\nWorld" at column 5, line 2 of the buffer:
let mut lines = vec![String::from("Initial text...")];
let pos = Position { x: 5, y: 0 };
replace_at_positions(&mut lines, &[pos], "Hello\nWorld");
// Resulting lines will contain the inserted multi-line text.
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
