## is_word_char

**Syntax:**
```rs
fn is_word_char(ch: char) -> bool
```

**Description:**
Determines if a character qualifies as part of a word identifier in the editor buffer. Returns true for alphanumeric characters and underscores.

**Parameters:**
- `ch` — The character to evaluate.

**Returns:**
True if the character is alphanumeric or an underscore; otherwise false.

**Example:**
```rs
let result = is_word_char('_'); // returns true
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
