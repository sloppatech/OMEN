## annotate_and_wrap

**Syntax:**
```rs
fn annotate_and_wrap(text: &str, width: usize) -> Vec<(LineKind, String)>
```

**Description:**
Splits a text block into semantic line segments and wraps long lines to fit the specified `width`. It identifies Markdown elements like code fences, headers, lists, and prose, returning them as annotated pairs.

**Parameters:**
- `text` — The input string containing raw text or Markdown content to process.
- `width` — The maximum character width for wrapping prose lines; set to 0 to disable wrapping.

**Returns:**
A vector of tuples where each tuple contains a `LineKind` (identifying the line type) and the original or wrapped string content.

**Example:**
```rs
let input = "## Heading\nThis is a long sentence that should wrap at 20 chars.";
let result = annotate_and_wrap(input, 20);
// Result contains tuples for Header ("## Heading") and wrapped Prose lines.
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
