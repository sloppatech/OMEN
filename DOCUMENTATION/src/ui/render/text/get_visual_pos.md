## get_visual_pos

**Syntax:**
```rs
pub fn get_visual_pos(text: &str, cursor: usize, width: usize) -> (usize, usize);
```

**Description:**
Calculates the visual line and column coordinates for a given logical character index within a text buffer of fixed display width. It handles wrapping based on character widths and treats newline characters as explicit line breaks.

**Parameters:**
- `text` — The source string containing the characters to be analyzed.
- `cursor` — The logical character index (0-based) within `text` for which the visual position is required.
- `width` — The display width of the container; characters wrapping past this limit move to the next line.

**Returns:**
A tuple `(line, column)` representing the zero-based visual coordinates where the cursor resides. If the index exceeds the string length or width is 0, it returns `(0, 0)`.

**Example:**
```rs
// For text "Hello\nWorld", width=5, cursor at 'W' (index 6):
// Returns (1, 0) because 'H', 'e', 'l', 'l', 'o' wrap to line 0,
// newline moves to line 1.

let pos = get_visual_pos("Hello\nWorld", 6, 5);
assert_eq!(pos, (1, 0));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wrap_text](wrap_text.md)
- [calculate_input_height](calculate_input_height.md)
<!-- OMEN:SEE_ALSO:END -->
