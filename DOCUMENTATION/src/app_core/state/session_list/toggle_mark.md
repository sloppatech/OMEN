## toggle_mark

**Syntax:**
```rs
pub fn toggle_mark(&mut self);
```

**Description:**
Toggles the marked state of the item currently selected by the cursor. If a mark exists for the current cursor position, its boolean value is inverted; otherwise, no action is taken.

**Parameters:**
- None

**Example:**
```rs
// Invert the mark status of the currently focused session in the list
session_list.toggle_mark();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionInfo](SessionInfo.md)
- [SessionListState](SessionListState.md)
- [default](default.md)
- [new](new.md)
- [close_dialog](close_dialog.md)
- [refresh_marked](refresh_marked.md)
- [mark_all](mark_all.md)
- [unmark_all](unmark_all.md)
<!-- OMEN:SEE_ALSO:END -->
