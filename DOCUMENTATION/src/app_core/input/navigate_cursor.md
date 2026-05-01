## navigate_cursor

**Syntax:**
```rs
pub fn navigate_cursor(current: usize, min: usize, max: usize, direction: OverlayAction) -> usize
```

**Description:**
Calculates the new cursor position based on navigation actions while respecting minimum and maximum index bounds. If movement is out of bounds, the current position remains unchanged.

**Parameters:**
- `current` — The current cursor index.
- `min` — The minimum allowable index value.
- `max` — The maximum allowable index value.
- `direction` — The movement action (e.g., CursorUp, ToolSelectRight).

**Returns:**
The adjusted cursor index after applying the navigation direction logic.

**Example:**
```rs
// Navigate down from index 0 within bounds [0, 5]
let new_pos = navigate_cursor(0, 0, 5, OverlayAction::CursorDown);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [OverlayAction](OverlayAction.md)
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
<!-- OMEN:SEE_ALSO:END -->
