## move_down

**Syntax:**
```rs
pub fn move_down(&mut self);
```

**Description:**
Increments the cursor index by one if it is not already at the last available item in the list. This function safely handles empty lists or single-item scenarios using saturation arithmetic to prevent overflow.

**Parameters:**
- `self` — The mutable session list instance where the cursor position will be updated.

**Example:**
```rs
// Move the selection down one step in a list of sessions
let mut session_list = SessionList::new();
session_list.move_down(); 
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
