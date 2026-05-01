## update_picker_scroll

**Syntax:**
```rs
pub fn update_picker_scroll(cursor: usize, scroll: usize, page: usize, options_len: usize) -> (usize, usize)
```

**Description:**
Calculates and returns the corrected cursor position and scroll offset for a picker interface based on current state and constraints. It ensures the selected item remains visible within the viewport while respecting valid index bounds.

**Parameters:**
- `cursor` — The current zero-based index of the selected option.
- `scroll` — The current top index (offset) of the visible options list.
- `page` — The number of items visible on the screen (viewport height).
- `options_len` — The total number of available options in the list.

**Returns:**
A tuple `(new_cursor, new_scroll)` where:
- `new_cursor` is the adjusted cursor index clamped to valid range `[0, options_len - 1]`.
- `new_scroll` is the updated offset ensuring the cursor remains visible within the page boundaries.

**Example:**
```rs
// If cursor moves beyond bottom of view (page=5), scroll adjusts to keep it visible
let result = update_picker_scroll(7, 0, 5, 20); // Returns (7, 3)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
- [OverlayAction](OverlayAction.md)
- [InputEditOp](InputEditOp.md)
<!-- OMEN:SEE_ALSO:END -->
