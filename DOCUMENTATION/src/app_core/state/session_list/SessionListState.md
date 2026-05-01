## SessionListState

**Syntax:**
```rs
pub struct SessionListState {
    pub cursor: usize,
    pub available: Vec<SessionInfo>,
    pub delete_confirm: bool,
    pub delete_confirm_sel: usize,
    pub delete_mode: bool,
    pub marked: Vec<bool>,
}
```

**Description:**
Represents the runtime state for a session list UI component, managing navigation cursors, deletion workflows, and item selection markers.

**Parameters:**
- `cursor` — Index of the currently focused or highlighted session in the list.
- `available` — Vector containing the full collection of available `SessionInfo` objects.
- `delete_confirm` — Boolean flag indicating whether a delete confirmation dialog is currently active.
- `delete_confirm_sel` — Index of the specific item selected for deletion during the confirmation phase.
- `delete_mode` — Boolean flag indicating whether the UI is in an active state allowing for bulk deletions or individual removals.
- `marked` — Vector of boolean flags corresponding to the `available` list, tracking which sessions are currently marked (e.g., for batch operations).

**Example:**
```rs
// Initializing a new session list state with default values
let mut state = SessionListState {
    cursor: 0,
    available: vec![],
    delete_confirm: false,
    delete_confirm_sel: 0,
    delete_mode: false,
    marked: vec![],
};

// Enabling delete mode and marking the first item
state.delete_mode = true;
if !state.available.is_empty() {
    state.marked.resize(state.available.len(), false);
    state.marked[0] = true;
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionInfo](SessionInfo.md)
- [default](default.md)
- [new](new.md)
- [close_dialog](close_dialog.md)
- [refresh_marked](refresh_marked.md)
- [mark_all](mark_all.md)
- [unmark_all](unmark_all.md)
- [toggle_mark](toggle_mark.md)
<!-- OMEN:SEE_ALSO:END -->
