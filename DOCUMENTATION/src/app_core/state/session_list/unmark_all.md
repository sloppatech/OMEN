## unmark_all

**Syntax:**
```rs
pub fn unmark_all(&mut self)
```

**Description:**
Resets all items in the session list by setting their marked status to `false`. This method reinitializes the internal `marked` vector to match the length of the available sessions.

**Parameters:**
- None

**Returns:**
None (void function).

**Example:**
```rs
// Reset marking state for all sessions in the list
session_list.unmark_all();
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
- [toggle_mark](toggle_mark.md)
<!-- OMEN:SEE_ALSO:END -->
