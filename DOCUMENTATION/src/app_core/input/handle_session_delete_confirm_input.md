## handle_session_delete_confirm_input

**Syntax:**
```rs
pub fn handle_session_delete_confirm_input(key: KeyCode) -> OverlayAction { ... }
```

**Description:**
Processes key events within a session deletion confirmation overlay to determine the appropriate user interface action. It maps specific keys (navigation, 'y'/'n', Enter, and Esc) to corresponding state changes or navigation commands.

**Parameters:**
- `key` — The `KeyCode` input received from the keyboard event handler.

**Returns:**
An `OverlayAction` enum value indicating the result:
- `CursorUp` or `CursorDown` for left/right arrow keys.
- `ConfirmDelete` for 'y', 'Y', or Enter.
- `CancelDelete` for 'n', 'N', or Esc.
- `None` for any other input.

**Example:**
```rs
// Simulate pressing Enter to confirm deletion
let action = handle_session_delete_confirm_input(KeyCode::Enter);
assert_eq!(action, OverlayAction::ConfirmDelete);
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
