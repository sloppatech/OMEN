## block_prefix_info

**Syntax:**
```rs
fn block_prefix_info(
    kind: &LineKind,
    line: &str,
    comment_style: Style,
    header_style: Style,
    text_style: Style,
) -> (usize, &'static str, Style);
```

**Description:**
Determines the leading whitespace to skip, the visual prefix character to display, and the appropriate style for a given line based on its content type. This function is used to format block elements like headers, lists, and code fences in a terminal-like renderer.

**Parameters:**
- `kind` — The specific type of line being processed (e.g., Header, ListItem, CodeFence).
- `line` — The raw string content of the line, which may be analyzed to determine header depth or list markers.
- `comment_style` — The rendering style used for comments and code fences.
- `header_style` — The rendering style used for section headers.
- `text_style` — The default rendering style used for regular prose and list items.

**Returns:**
A tuple containing:
1. `usize`: The number of characters from the start of `line` to skip before displaying content.
2. `&'static str`: A static string literal representing the visual prefix (e.g., "━━ ", "  • ").
3. `Style`: The style identifier assigned to this specific block element.

**Example:**
```rs
// Example for a Header line with level 1
let result = block_prefix_info(&LineKind::Header, "# Title", comment_style, header_style, text_style);
// Result: (2, "━━ ", header_style)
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
