## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of `SessionList` with default field values, initializing cursors and state flags to their inactive defaults.

**Parameters:**
None

**Example:**
```rs
let list = SessionList::default();
// list.cursor is 0, list.delete_mode is false, collections are empty
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [SessionInfo](SessionInfo.md)
- [SessionListState](SessionListState.md)
- [close_dialog](close_dialog.md)
- [refresh_marked](refresh_marked.md)
- [mark_all](mark_all.md)
- [unmark_all](unmark_all.md)
- [toggle_mark](toggle_mark.md)
<!-- OMEN:SEE_ALSO:END -->
