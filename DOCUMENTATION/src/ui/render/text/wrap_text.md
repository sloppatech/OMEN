## wrap_text

**Syntax:**
```rs
pub fn wrap_text(text: &str, width: usize) -> Vec<String>
```

**Description:**
Splits a multi-line string into lines of text that do not exceed the specified character width. It processes each line individually, preserving empty lines and breaking longer words only at character boundaries if necessary to fit the width constraint.

**Parameters:**
- `text` — The input string containing text to be wrapped; may include newlines.
- `width` — The maximum character width (in display units) for each resulting line.

**Returns:**
A vector of strings where each element represents a line of text fitted within the specified width. If the width is 0, returns a single-element vector containing the original text.

**Example:**
```rs
let input = "Hello\nWorld with long words";
let wrapped = wrap_text(input, 8);
// Result: vec!["Hello", "", "World w", "ith lon", "g words"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [get_visual_pos](get_visual_pos.md)
- [calculate_input_height](calculate_input_height.md)
<!-- OMEN:SEE_ALSO:END -->
