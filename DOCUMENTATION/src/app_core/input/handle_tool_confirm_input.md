## handle_tool_confirm_input

**Syntax:**
```rs
pub fn handle_tool_confirm_input(key: KeyCode, current_index: usize) -> OverlayAction;
```

**Description:**
Maps specific key presses to corresponding `OverlayAction` variants for tool interaction. It handles directional navigation, confirmation, session toggling, and index-based confirmation actions.

**Parameters:**
- `key` — The input event representing a key press (e.g., Left/Right arrows, characters 'y', 's', 'n', or Enter).
- `current_index` — The zero-based index of the currently selected tool option to use when confirming via the Enter key.

**Returns:**
An `OverlayAction` indicating the appropriate response: navigation (`ToolSelectLeft`, `ToolSelectRight`), confirmation (`ToolConfirm`), session state change (`ToolAllowSession`, `ToolCancel`), index-specific confirmation (`ToolConfirmIndex`), or no action (`None`).

**Example:**
```rs
// Simulating a user pressing 'Enter' on the second tool option (index 1)
let result = handle_tool_confirm_input(KeyCode::Enter, 1);
// Result: OverlayAction::ToolConfirmIndex(1)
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
