## get_input_raw_pos_from_visual

**Syntax:**
```rs
fn get_input_raw_pos_from_visual(text: &str, visual_line: usize, visual_col: usize, width: usize) -> usize
```

**Description:**
Calculates the raw character index (position) in the input text that corresponds to a specific visual column and line number. This function accounts for text wrapping when determining the underlying position.

**Parameters:**
- `text` — The complete string content being displayed, including wrapped lines.
- `visual_line` — The zero-based index of the desired line within the visible input area.
- `visual_col` — The zero-based column index on the specified visual line.
- `width` — The maximum character width used for wrapping the input text.

**Returns:**
The raw, zero-based character index in the original `text` string corresponding to the calculated position.

**Example:**
```rs
// Assuming "Hello World" is wrapped into two lines with a max width of 5
let raw_pos = get_input_raw_pos_from_visual("Hello World", 1, 2, 5);
// This would return the index corresponding to 'l' in "World" (e.g., 6)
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
