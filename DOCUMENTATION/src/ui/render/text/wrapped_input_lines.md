## wrapped_input_lines

**Syntax:**
```rs
fn wrapped_input_lines(text: &str, width: usize) -> Vec<WrappedInputLine>
```

**Description:**
Takes a block of text and a maximum character width, splitting the text into lines (handling word wrapping and paragraph breaks) and returning a vector containing structured line data with calculated starting offsets.

**Parameters:**
- `text` — The input string content to be wrapped.
- `width` — The maximum desired width (in characters) for each line. If zero, no wrapping occurs.

**Returns:**
A `Vec<WrappedInputLine>` where each entry represents a segment of the original text with its calculated starting character index (`start`).

**Example:**
```rs
let input = "Hello world.\nThis is a test.";
let lines = wrapped_input_lines(input, 10);
// lines now contains structured segments for wrapping and line breaks.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [WrappedInputLine](WrappedInputLine.md)
- [wrap_words](wrap_words.md)
- [wrap_text](wrap_text.md)
- [get_visual_pos](get_visual_pos.md)
- [flush_word](flush_word.md)
- [append_fragment](append_fragment.md)
- [wrap_input_lines](wrap_input_lines.md)
- [get_input_visual_pos](get_input_visual_pos.md)
<!-- OMEN:SEE_ALSO:END -->
