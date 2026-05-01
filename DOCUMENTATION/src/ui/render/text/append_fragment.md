## append_fragment

**Syntax:**
```rs
fn append_fragment(
    line: &mut String,
    line_w: &mut usize,
    fragment: &str,
    width: usize,
    result: &mut Vec<String>,
)
```

**Description:**
Appends a string fragment to the current line buffer (`line`), managing character width and automatically segmenting the content into new lines if the specified `width` is exceeded.

**Parameters:**
- `line` — The mutable string currently being built for the output line.
- `line_w` — A pointer to the integer tracking the current pixel width of the content in `line`.
- `fragment` — The string fragment to be appended and processed.
- `width` — The maximum allowed character width (in pixels) for any single output line.
- `result` — The mutable vector where completed lines (segments) are stored.

**Example:**
```rs
let mut current_line = String::new();
let mut current_width = 0;
let mut finished_lines: Vec<String> = Vec::new();
// Process a long fragment, causing wrap-around
append_fragment(&mut current_line, &mut current_width, "This is a very long test string that should wrap.", 20, &mut finished_lines);

// Check if the last segment needs to be saved
if !current_line.is_empty() {
    finished_lines.push(std::mem::take(&mut current_line));
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [WrappedInputLine](WrappedInputLine.md)
- [wrap_text](wrap_text.md)
- [get_visual_pos](get_visual_pos.md)
- [wrap_words](wrap_words.md)
- [flush_word](flush_word.md)
- [wrapped_input_lines](wrapped_input_lines.md)
- [wrap_input_lines](wrap_input_lines.md)
- [get_input_visual_pos](get_input_visual_pos.md)
<!-- OMEN:SEE_ALSO:END -->
