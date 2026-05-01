## handle_health_overlay_input

**Syntax:**
```rs
pub fn handle_health_overlay_input(key: KeyEvent) -> OverlayAction
```

**Description:**
Processes a `KeyEvent` received within the health overlay context and returns the corresponding `OverlayAction` to execute. It maps specific key codes like navigation arrows, escape, and refresh keys to their respective actions, defaulting to `None` for unhandled inputs.

**Parameters:**
- `key` — The input event containing the key code to process.

**Returns:**
An `OverlayAction` enum variant indicating the action to perform (e.g., Close, ScrollUp, Refresh) or None if no specific action is triggered.

**Example:**
```rs
// Simulating an ESC press closes the overlay
let result = handle_health_overlay_input(KeyEvent { code: KeyCode::Esc });
// result == OverlayAction::Close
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
