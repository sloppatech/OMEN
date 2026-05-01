## begin_edit

**Syntax:**
```rs
fn begin_edit(&mut self, kind: EditKind) -> bool
```

**Description:**
Initiates a new undo edit group or extends an existing one based on the specified operation type and elapsed time thresholds.

**Parameters:**
- `kind` — The category of the current edit operation (e.g., Structural).

**Returns:**
True if a pending undo group already existed before this call; otherwise false.

**Example:**
```rs
let was_pending = buffer.begin_edit(EditKind::Typing);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [to_text](to_text.md)
- [flush_pending_group](flush_pending_group.md)
- [from_text](from_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
<!-- OMEN:SEE_ALSO:END -->
