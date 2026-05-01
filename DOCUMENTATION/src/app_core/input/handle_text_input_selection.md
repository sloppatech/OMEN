## handle_text_input_selection

**Syntax:**
```rs
pub fn handle_text_input_selection(
    key: KeyEvent,
    cursor: usize,
    selection: Option<(usize, usize)>,
    char_count: usize,
    content: &str,
    width: u16,
    height: u16,
) -> (usize, Option<(usize, usize)>);
```

**Description:**
Processes keyboard navigation events to update the cursor position within a multi-line text buffer and manages selection ranges when the Shift modifier is active. It handles arrow keys for character-level movement, PageUp/Down for viewport scrolling, and maintains visual alignment by converting between raw indices and visual coordinates based on the provided content width.

**Parameters:**
- `key` — The input event containing the key code (e.g., Left, Right, Up, Down) and modifier flags.
- `cursor` — The current cursor position index within the text content.
- `selection` — Optional tuple representing the start and end indices of an active selection range.
- `char_count` — Total number of characters in the input content.
- `content` — Reference to the full text string being edited.
- `width` — The display width (number of columns) used for calculating visual line breaks.
- `height` — The display height (number of rows) used for page navigation calculations.

**Returns:**
A tuple containing:
1. The updated cursor position index.
2. The new selection range (`Some((start, end))`) if a selection is active or created, otherwise `None`.

**Example:**
```rs
// Move down one visual line and extend selection if Shift is held
let (new_cursor, new_selection) = handle_text_input_selection(
    KeyEvent { code: KeyCode::Down, modifiers: KeyModifiers::SHIFT },
    100,
    Some((10, 50)),
    200,
    "Some long text content...",
    40, // width
    10, // height
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
- [OverlayAction](OverlayAction.md)
- [InputEditOp](InputEditOp.md)
<!-- OMEN:SEE_ALSO:END -->
