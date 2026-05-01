## move_up

**Syntax:**
```rs
pub fn move_up(&mut self)
```

**Description:**
Decrements the `cursor` index by one, provided it is greater than zero. This method allows navigation to the previous item in a list without moving past the first element.

**Parameters:**
None

**Example:**
```rs
// Assuming session_list.cursor is currently 5:
session_list.move_up();
// session_list.cursor is now 4

// If cursor was already 0, it remains unchanged:
session_list.move_up();
// session_list.cursor stays at 0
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
