## PickerNav

**Syntax:**
```rs
pub enum PickerNav {
    Up,
    Down,
    PageUp,
    PageDown,
}
```

**Description:**
Defines the navigation directions supported by the picker component for moving through selectable items.

**Parameters:**
- `Up` — Move selection to the previous item.
- `Down` — Move selection to the next item.
- `PageUp` — Jump selection up by a full page of items.
- `PageDown` — Jump selection down by a full page of items.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
- [OverlayAction](OverlayAction.md)
- [InputEditOp](InputEditOp.md)
<!-- OMEN:SEE_ALSO:END -->
