## handle_session_delete_input

**Syntax:**
```rs
pub fn handle_session_delete_input(key: KeyCode, marked_count: usize) -> OverlayAction
```

**Description:**
Processes keyboard input within the session delete overlay to determine the appropriate user interface action. It maps specific key codes and item state counts to corresponding navigation or modification commands.

**Parameters:**
- `key` — The `KeyCode` representing the pressed key (e.g., Esc, Arrow keys, characters).
- `marked_count` — The number of currently selected items in the overlay; used to guard against deleting when no items are marked.

**Returns:**
An `OverlayAction` enum value indicating the action to perform, such as closing the overlay, moving the cursor, toggling marks, or entering delete mode.

**Example:**
```rs
// If 'Esc' is pressed in a session delete view:
let action = handle_session_delete_input(KeyCode::Esc, 0);
// Result: OverlayAction::Close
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
