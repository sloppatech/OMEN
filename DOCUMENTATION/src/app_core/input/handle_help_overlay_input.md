## handle_help_overlay_input

**Syntax:**
```rs
pub fn handle_help_overlay_input(key: KeyEvent) -> OverlayAction
```

**Description:**
Processes keyboard events to determine the appropriate action for a help overlay interface. It maps specific keys like Escape, F1, arrow keys, and page navigation to corresponding overlay states or commands.

**Parameters:**
- `key` — The input event containing the key code to evaluate.

**Returns:**
An `OverlayAction` enum indicating whether to close the overlay (`Close`), scroll content up/down (`ScrollUp`, `ScrollDown`), scroll by page (`ScrollPageUp`, `ScrollPageDown`), or perform no action (`None`).

**Example:**
```rs
// Simulating an Escape key press to close the help overlay
let event = KeyEvent::new(KeyCode::Esc);
let action = handle_help_overlay_input(event);
// action is OverlayAction::Close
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
