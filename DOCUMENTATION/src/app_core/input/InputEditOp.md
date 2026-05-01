## InputEditOp

**Syntax:**
```rs
pub enum InputEditOp {
    InsertChar(char),
    Backspace,
    Clear,
    Set(String),
}
```

**Description:**
Represents the available operations for modifying text content within an input field.

**Example:**
```rs
// Create a new insertion operation
let op = InputEditOp::InsertChar('a');
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
- [OverlayAction](OverlayAction.md)
<!-- OMEN:SEE_ALSO:END -->
