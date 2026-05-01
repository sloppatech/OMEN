## wrap_words

**Syntax:**
```rs
fn wrap_words(text: &str, width: usize) -> Vec<String>
```

**Description:**
Wraps a given block of text into lines that do not exceed the specified character width, handling word boundaries and paragraph breaks correctly.

**Parameters:**
- `text` — The input string content to be wrapped.
- `width` — The maximum desired width (in characters) for each output line.

**Returns:**
A vector of strings, where each element represents a single wrapped line of the original text.

**Example:**
```rs
let text = "This is a long paragraph.\nAnother line.";
let lines = wrap_words(text, 10);
// lines will contain ["This is a", "long para", "graph.", "", "Another li"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [flush_word](flush_word.md)
- [WrappedInputLine](WrappedInputLine.md)
- [wrap_text](wrap_text.md)
- [get_visual_pos](get_visual_pos.md)
- [append_fragment](append_fragment.md)
- [wrapped_input_lines](wrapped_input_lines.md)
- [wrap_input_lines](wrap_input_lines.md)
- [get_input_visual_pos](get_input_visual_pos.md)
<!-- OMEN:SEE_ALSO:END -->
