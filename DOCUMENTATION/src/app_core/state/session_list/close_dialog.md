## close_dialog

**Syntax:**
```rs
pub fn close_dialog(&mut self)
```

**Description:**
Resets the dialog state by disabling delete confirmation and mode flags to false.

**Example:**
```rs
// Reset dialog state on instance
session_list.close_dialog();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionInfo](SessionInfo.md)
- [SessionListState](SessionListState.md)
- [default](default.md)
- [new](new.md)
- [refresh_marked](refresh_marked.md)
- [mark_all](mark_all.md)
- [unmark_all](unmark_all.md)
- [toggle_mark](toggle_mark.md)
<!-- OMEN:SEE_ALSO:END -->
