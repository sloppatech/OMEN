## draw_sessions

**Syntax:**
```rs
pub fn draw_sessions(
    frame: &mut Frame,
    area: Rect,
    available_sessions: &[(String, String, String)],
    sessions_marked: &[bool],
    session_cursor: usize,
    session_delete_mode: bool,
    session_delete_confirm: bool,
    session_delete_confirm_sel: usize,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a modal popup for managing sessions, displaying a list of available sessions with optional deletion markers. It supports distinct visual states for selection, marking, and confirmation dialogs based on the provided flags.

**Parameters:**
- `frame` — The rendering context used to draw widgets.
- `area` — The screen rectangle where the popup window is positioned.
- `available_sessions` — Slice of session data tuples containing ID, model, and name strings.
- `sessions_marked` — Slice of booleans indicating which sessions are currently selected for deletion.
- `session_cursor` — The index of the currently highlighted list item.
- `session_delete_mode` — Flag to enable marking sessions with checkboxes in the list.
- `session_delete_confirm` — Flag to display a confirmation dialog asking "Delete...?".
- `session_delete_confirm_sel` — Index (0 for Yes, 1 for No) of the selected option in the confirmation prompt.
- `theme` — The theme object providing styles and colors for UI elements.

**Returns:**
None (void function).

**Example:**
```rs
// Usage within a render loop
draw_sessions(
    &mut frame,
    Rect::new(20, 10, 40, 20),
    &sessions_list,
    &marked_flags,
    cursor_index,
    false, // delete mode off
    false, // confirm dialog off
    0,     // no selection in confirm
    theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_config_picker](draw_config_picker.md)
- [draw_mcp_servers](draw_mcp_servers.md)
<!-- OMEN:SEE_ALSO:END -->
