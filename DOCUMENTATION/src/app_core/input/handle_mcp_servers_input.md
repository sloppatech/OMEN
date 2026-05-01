## handle_mcp_servers_input

**Syntax:**
```rs
pub fn handle_mcp_servers_input(key: KeyCode) -> OverlayAction;
```

**Description:**
Processes keyboard input within the MCP servers overlay to determine the appropriate user interface action. It maps specific key presses (navigation, disconnect, connect, escape) to corresponding `OverlayAction` variants.

**Parameters:**
- `key` — The `KeyCode` representing the pressed key that triggered the event.

**Returns:**
An `OverlayAction` indicating the next state or command:
- `CloseAndFocusInput`: Triggered by Escape (`Esc`).
- `CursorUp` / `CursorDown`: Triggers navigation through the list.
- `Connect` / `Disconnect`: Initiates connection actions based on 'c'/'C' or 'd'/'D'.
- `None`: Default action for unrecognized keys.

**Example:**
```rs
// Pressing 'Esc' closes the overlay and focuses the input field
let result = handle_mcp_servers_input(KeyCode::Esc); 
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
