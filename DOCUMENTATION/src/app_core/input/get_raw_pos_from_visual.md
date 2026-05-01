## get_raw_pos_from_visual

**Syntax:**
```rs
pub fn get_raw_pos_from_visual(
    content: &str,
    visual_line: usize,
    visual_col: usize,
    width: usize,
) -> usize;
```

**Description:**
Converts a visual cursor position (line and column) within a content string to the corresponding character index. It handles word wrapping logic based on a specified display width, accounting for variable-width Unicode characters.

**Parameters:**
- `content` — The input text string to search within.
- `visual_line` — The target zero-based line number in the visual representation.
- `visual_col` — The target zero-based column number in the visual representation.
- `width` — The maximum display width per line; characters exceeding this wrap to the next line.

**Returns:**
The character index (not byte index) corresponding to the specified visual position. If the position is beyond the end of the content, returns the count of characters in the string.

**Example:**
```rs
// Convert visual pos (0, 5) on a width-10 line to char index
let idx = get_raw_pos_from_visual("Hello World", 0, 5, 10); 
// Returns: 6 ('W')
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
- [OverlayAction](OverlayAction.md)
- [InputEditOp](InputEditOp.md)
<!-- OMEN:SEE_ALSO:END -->
