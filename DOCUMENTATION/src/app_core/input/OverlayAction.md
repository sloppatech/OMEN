## OverlayAction

**Syntax:**
```rs
pub enum OverlayAction {
    None,
    Close,
    CloseAndFocusInput,
    ScrollUp,
    ScrollDown,
    ScrollPageUp,
    ScrollPageDown,
    TabLeft,
    TabRight,
    Refresh,
    CursorUp,
    CursorDown,
    Delete,
    ToggleMark,
    MarkAll,
    UnmarkAll,
    EnterDeleteMode,
    ConfirmDelete,
    CancelDelete,
    SelectConfirm,
    SelectCancel,
    SelectSessionAllow,
    ToggleItem,
    Connect,
    Disconnect,
    ToolSelectLeft,
    ToolSelectRight,
    ToolConfirm,
    ToolAllowSession,
    ToolCancel,
    ToolConfirmIndex(usize),
    DeleteCommand,
    AddCommand,
    EditCommand,
}
```

**Description:**
Defines the set of user actions and navigation commands available within an overlay interface for managing sessions, tools, and items. It includes operations for scrolling, text editing, selection, session control, and command management.

**Parameters:**
- `ToolConfirmIndex(usize)` — A variant carrying a specific index (`usize`) to confirm a tool action targeting that position.

**Returns:**
N/A (Enumeration type).

**Example:**
```rs
// Handling an overlay action in the event loop
match overlay_action {
    OverlayAction::ScrollUp => scroll_view(-1),
    OverlayAction::CloseAndFocusInput => close_overlay(),
    OverlayAction::Connect => establish_connection(),
    _ => {} // Handle other variants as needed
}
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
- [InputEditOp](InputEditOp.md)
<!-- OMEN:SEE_ALSO:END -->
