## flush_word

**Syntax:**
```rs
fn flush_word(
    line: &mut String,
    line_w: &mut usize,
    space: &mut String,
    space_w: &mut usize,
    word: &str,
    word_w: usize,
    width: usize,
    result: &mut Vec<String>,
)
```

**Description:**
Appends a given `word` fragment to the current line buffer (`line`), managing necessary spacing and handling word wrapping if the content exceeds the defined display width. This function updates the internal state trackers (`line_w`, `space_w`) and collects completed lines into `result`.

**Parameters:**
- `line`: The mutable string buffer representing the text currently being built on this line.
- `line_w`: The current calculated character width of the content in `line`.
- `space`: The string representation of the required space separator before the word.
- `space_w`: The calculated width of the space separator.
- `word`: The text fragment (word) to be added to the line.
- `word_w`: The precalculated width of the `word`.
- `width`: The maximum allowed character width for any single line.
- `result`: A mutable vector where completed lines are collected and stored.

**Example:**
```rs
// Assuming 'line', 'space', etc., are initialized state variables:
let mut temp_line = String::new();
let mut current_width = 0;
// ... setup other required parameters (space, result, width)

flush_word(
    &mut temp_line, &mut current_width, 
    &mut space_str, &mut space_w, 
    "Hello", "5", 80, &mut output_lines);

// After calling flush_word, 'temp_line' contains the updated content, 
// and any completed lines are moved into 'output_lines'.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [append_fragment](append_fragment.md)
- [WrappedInputLine](WrappedInputLine.md)
- [wrap_text](wrap_text.md)
- [get_visual_pos](get_visual_pos.md)
- [wrap_words](wrap_words.md)
- [wrapped_input_lines](wrapped_input_lines.md)
- [wrap_input_lines](wrap_input_lines.md)
- [get_input_visual_pos](get_input_visual_pos.md)
<!-- OMEN:SEE_ALSO:END -->
