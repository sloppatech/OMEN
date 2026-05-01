## refresh_marked

**Syntax:**
```rs
pub fn refresh_marked(&mut self)
```

**Description:**
Resets the `marked` collection within the session list state, ensuring all entries are initially unselected. This operation synchronizes the marked status vector with the current length of available sessions.

**Parameters:**
None.

**Example:**
```rs
// Assuming 'session_list' is an instance of the type containing this method
let mut session_list = SessionList::new();
// ... populate self.available ...
session_list.refresh_marked(); 
// All items in session_list.marked are now set to false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionInfo](SessionInfo.md)
- [SessionListState](SessionListState.md)
- [default](default.md)
- [new](new.md)
- [close_dialog](close_dialog.md)
- [mark_all](mark_all.md)
- [unmark_all](unmark_all.md)
- [toggle_mark](toggle_mark.md)
<!-- OMEN:SEE_ALSO:END -->
