## wrap_input_lines

**Syntax:**
```rs
wrap_input_lines(text: &str, width: usize) -> Vec<String>
```

**Description:**
Wraps a given continuous input string into multiple lines, ensuring no line exceeds the specified maximum column width.

**Parameters:**
- `text` — The continuous block of text to be wrapped.
- `width` — The maximum character width (in columns) allowed for any resulting line.

**Returns:**
A vector of strings (`Vec<String>`), where each string represents a single, formatted line of the wrapped input text.

**Example:**
```rs
let long_text = "This is a very long sentence that needs to be broken up.";
let lines = wrap_input_lines(long_text, 10);
// lines will contain ["This is a", "very long", "sentence ", etc.]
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
- [get_input_visual_pos](get_input_visual_pos.md)
<!-- OMEN:SEE_ALSO:END -->
