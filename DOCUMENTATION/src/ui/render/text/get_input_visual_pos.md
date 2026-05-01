## get_input_visual_pos

**Syntax:**
```rs
get_input_visual_pos(text: &str, cursor_char: usize, width: usize) -> (usize, usize)
```

**Description:**
Calculates the visual row and column position on a screen buffer for a given character index within an input text string. This accounts for word wrapping based on the provided maximum line `width`.

**Parameters:**
- `text` — The full content of the user's current input string.
- `cursor_char` — The zero-based index specifying which character in the raw `text` corresponds to the cursor position.
- `width` — The effective terminal width used for wrapping calculations.

**Returns:**
A tuple `(row, column)` representing the visual line index and the 0-based column offset of the cursor's location.

**Example:**
```rs
// Assuming "Hello World" is wrapped at a width of 10.
let pos = get_input_visual_pos("Hello World", 6, 10);
// If the cursor is on 'W', it might return (1, 0) or similar coordinates depending on wrapping logic.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wrapped_input_lines](wrapped_input_lines.md)
- [WrappedInputLine](WrappedInputLine.md)
- [wrap_text](wrap_text.md)
- [get_visual_pos](get_visual_pos.md)
- [wrap_words](wrap_words.md)
- [flush_word](flush_word.md)
- [append_fragment](append_fragment.md)
- [wrap_input_lines](wrap_input_lines.md)
<!-- OMEN:SEE_ALSO:END -->
