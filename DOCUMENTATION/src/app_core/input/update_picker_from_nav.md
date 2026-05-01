## update_picker_from_nav

**Syntax:**
```rs
pub fn update_picker_from_nav(cursor: usize, scroll: usize, nav: PickerNav, options_len: usize) -> (usize, usize)
```

**Description:**
Updates picker cursor and scroll position based on navigation input. Adjusts both values according to the specified navigation action while respecting bounds.

**Parameters:**
- `cursor` — Current selection index in the list  
- `scroll` — Visible viewport offset  
- `nav` — Navigation direction (`Up`, `Down`, `PageUp`, or `PageDown`)  
- `options_len` — Total number of selectable items  

**Returns:**
New cursor and scroll positions as `(usize, usize)` tuple after applying navigation.

**Example:**
```rs
// let (new_cursor, new_scroll) = update_picker_from_nav(5, 10, PickerNav::Down, 20);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [handle_artifact_key](handle_artifact_key.md)
- [OverlayAction](OverlayAction.md)
- [InputEditOp](InputEditOp.md)
<!-- OMEN:SEE_ALSO:END -->
