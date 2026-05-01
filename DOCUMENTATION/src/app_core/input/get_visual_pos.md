## get_visual_pos

**Syntax:**
```rs
pub fn get_visual_pos(content: &str, raw_pos: usize, width: usize) -> (usize, usize);
```

**Description:**
Calculates the visual line and column coordinates corresponding to a given character index within a text buffer, accounting for automatic wrapping at a specified maximum width. It treats newlines as explicit line breaks that reset the column counter.

**Parameters:**
- `content` — The source string containing characters and potential newlines.
- `raw_pos` — The zero-based character index (not byte index) in `content` to convert.
- `width` — The maximum number of columns per visual line; if 0, returns `(0, 0)`.

**Returns:**
A tuple containing the calculated `visual_line` and `visual_col` for the specified position.

**Example:**
```rs
// Given content "Hello\nWorld", width = 5, raw_pos = 6 ('W')
// Returns (1, 0) because 'W' starts a new line after '\n' at index 5.
let pos = get_visual_pos("Hello\nWorld", 6, 5); 
assert_eq!(pos, (1, 0));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
- [OverlayAction](OverlayAction.md)
- [InputEditOp](InputEditOp.md)
<!-- OMEN:SEE_ALSO:END -->
