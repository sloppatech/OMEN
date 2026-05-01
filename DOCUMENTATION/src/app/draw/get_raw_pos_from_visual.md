## get_raw_pos_from_visual

**Syntax:**
```rs
fn get_raw_pos_from_visual(text: &str, v_line: usize, v_col: usize, width: usize) -> usize;
```

**Description:**
Calculates the byte offset (character index) corresponding to a specific visual cursor position (`v_line`, `v_col`) within a text string, accounting for line wrapping at a specified screen column `width`. It handles multi-width Unicode characters and returns the count of characters in the text if the requested position is beyond the end.

**Parameters:**
- `text` — The source text to analyze.
- `v_line` — The target visual row index (0-based).
- `v_col` — The target column index on that visual row (0-based).
- `width` — The maximum screen width allowed before a line wraps; if 0, returns 0 immediately.

**Returns:**
The character index in the original string where the visual cursor should be placed, or the total number of characters if the position exceeds the text content.

**Example:**
```rs
// Wraps "Hello World" (width 5) at line 1, col 2 -> returns offset for 'W'
let idx = get_raw_pos_from_visual("Hello\nWorld", 0, 2, 5); // Returns 2 ('l')
// Wraps logic: "Hello" takes 5 chars. Next visual line starts with 'W'.

// If width is small (e.g., 3), "Hello" wraps after "Hel".
let idx = get_raw_pos_from_visual("Hello", 0, 4, 3); 
// Returns index of the character at visual col 4 on line 0.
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
