## wrap_text

**Syntax:**
```rs
fn wrap_text(text: &str, width: usize) -> Vec<String>
```

**Description:**
Splits a multi-line text string into a vector of lines, wrapping each line to fit within the specified pixel or character `width`. It processes each segment between newlines independently and preserves empty segments.

**Parameters:**
- `text` — The input string containing characters and newline separators.
- `width` — The maximum width (in character units) allowed for a single wrapped line; if zero, the text is returned as a single element vector.

**Returns:**
A `Vec<String>` containing the broken lines, where each line does not exceed the specified `width`.

**Example:**
```rs
let input = "Hello world!\nShort";
let width = 5;
let result = wrap_text(input, width);
// Result: ["Hell", "o w", "orl", "d!", "Short"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
