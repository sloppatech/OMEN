## clamp_cursor

**Syntax:**
```rs
pub fn clamp_cursor(&mut self)
```

**Description:**
Ensures the internal cursor index remains within valid bounds of the available list by clamping it to the last valid position if exceeded.

**Example:**
```rs
state.clamp_cursor();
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
