## handle_session_normal_input

**Syntax:**
```rs
pub fn handle_session_normal_input(key: KeyCode) -> OverlayAction;
```

**Description:**
Maps a standard session key code to the corresponding overlay action. This function interprets user input during normal operation, such as navigation or confirmation commands.

**Parameters:**
- `key` — The `KeyCode` representing the pressed key (e.g., Arrow keys, Enter, Esc).

**Returns:**
An `OverlayAction` indicating the requested UI behavior, such as moving the cursor, confirming selection, or entering delete mode.

**Example:**
```rs
// Simulating a user pressing 'Esc' in normal session mode
let action: OverlayAction = handle_session_normal_input(KeyCode::Esc);
// Result: OverlayAction::CloseAndFocusInput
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
