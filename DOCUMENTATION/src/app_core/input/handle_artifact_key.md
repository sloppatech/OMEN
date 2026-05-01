## handle_artifact_key

**Syntax:**
```rs
pub fn handle_artifact_key(key: KeyEvent, _ctx: &ActionContext) -> Option<BufferAction>
```

**Description:**
Parses a `KeyEvent` to determine the appropriate buffer action based on key codes and modifier flags (Ctrl, Alt, Shift). Returns an optional `BufferAction` representing navigation or editing commands, or `None` if no recognized shortcut is found.

**Parameters:**
- `key` — The input event containing the key code and current modifiers state.
- `_ctx` — Reference to the action context; currently unused in this implementation but required by the function signature.

**Returns:**
An `Option<BufferAction>` wrapping the identified command (e.g., Undo, Redo, InsertChar, Navigation) or `None`.

**Example:**
```rs
// Simulating a Ctrl+Z key event to trigger undo
let ctrl_z = KeyEvent { code: KeyCode::Char('z'), modifiers: KeyModifiers::CONTROL, .. };
let action = handle_artifact_key(ctrl_z, &ctx);
// action is Some(BufferAction::Undo)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [OverlayAction](OverlayAction.md)
- [InputEditOp](InputEditOp.md)
<!-- OMEN:SEE_ALSO:END -->
