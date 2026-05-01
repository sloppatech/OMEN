## get_word_wrap_visual_pos

**Syntax:**
```rs
pub fn get_word_wrap_visual_pos(text: &str, cursor_char: usize, width: usize) -> (usize, usize)
```

**Description:**
Calculates the visual screen coordinates (X, Y) for a specific character index within a given text string, accounting for word wrap constraints.

**Parameters:**
- `text` — The input string to measure the position against.
- `cursor_char` — The zero-based character index whose visual position is being requested.
- `width` — The maximum line width available on the screen or container.

**Returns:**
A tuple `(x, y)` representing the column (X) and row (Y) coordinates of the specified character.

**Example:**
```rs
let text = "This is a long sentence.";
let visual_pos = get_word_wrap_visual_pos(text, 10, 20);
// visual_pos will contain the (x, y) coordinates for the 11th character ('l' in 'long')
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [get_input_visual_pos](get_input_visual_pos.md)
- [WrappedInputLine](WrappedInputLine.md)
- [wrap_text](wrap_text.md)
- [get_visual_pos](get_visual_pos.md)
- [wrap_words](wrap_words.md)
- [flush_word](flush_word.md)
- [append_fragment](append_fragment.md)
- [wrapped_input_lines](wrapped_input_lines.md)
<!-- OMEN:SEE_ALSO:END -->
