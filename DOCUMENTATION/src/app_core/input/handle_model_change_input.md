## handle_model_change_input

**Syntax:**
```rs
pub fn handle_model_change_input(key: KeyCode, modifiers: KeyModifiers) -> OverlayAction
```

**Description:**
Processes keyboard input events to determine navigation and selection actions for model change overlays. Maps specific keys and modifier combinations to predefined overlay commands.

**Parameters:**
- `key` — The current key code pressed (e.g., Left, Right, Enter).
- `modifiers` — The active modifier state (e.g., Control) used to detect shortcuts like Ctrl+C.

**Returns:**
An `OverlayAction` indicating the resulting command: cursor movement, confirmation, cancellation, or no action (`None`).

**Example:**
```rs
let action = handle_model_change_input(KeyCode::Char('y'), KeyModifiers::NONE);
// Returns OverlayAction::SelectConfirm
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
