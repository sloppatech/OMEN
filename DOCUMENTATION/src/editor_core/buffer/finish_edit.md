## finish_edit

**Syntax:**
```rs
fn finish_edit(&mut self, kind: EditKind, had_pending: bool)
```

**Description:**
Finalizes the current edit operation and updates the buffer's pending group state based on whether content actually changed or if a structural edit occurred. It clears the pending group if no changes were detected and no previous edits existed, or timestamps the group for non-structural edits.

**Parameters:**
- `kind` — The type of edit being finished (`EditKind::Structural` triggers an immediate flush).
- `had_pending` — Indicates whether a pending group already existed before this call.

**Example:**
```rs
// Simulates finishing a standard text insertion that modified the buffer content
buffer.finish_edit(EditKind::Text, false); 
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
