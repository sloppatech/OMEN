## get_visual_pos

**Syntax:**
```rs
fn get_visual_pos(text: &str, cursor: usize, width: usize) -> (usize, usize)
```

**Description:**
Calculates the visual line and column position of a specific character index within a text string, accounting for multiline wrapping based on a maximum line width. It treats newlines as explicit breaks and handles variable-width characters using Unicode width calculations.

**Parameters:**
- `text` — The input string containing the characters to analyze.
- `cursor` — The zero-based byte or character index within `text` whose visual position is being requested.
- `width` — The maximum allowed visual width (in character units) for a single line; text exceeding this wraps to the next line.

**Returns:**
A tuple `(line, col)` where:
- `line` is the zero-based index of the visual row containing the cursor.
- `col` is the zero-based column index within that row.
If the width is 0 or the text is empty, it returns `(0, 0)`.

**Example:**
```rs
// Given a terminal width of 4 and text "AB\nC":
// "A" (pos 0) -> (0, 0)
// "B" (pos 1) -> (0, 1)
// "\n" acts as wrap.
// "C" (pos 2) -> (1, 0)

let pos = get_visual_pos("AB\nC", 2, 4);
assert_eq!(pos, (1, 0));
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
