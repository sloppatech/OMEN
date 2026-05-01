## redo

**Syntax:**
```rs
pub fn redo(&mut self) -> bool
```

**Description:**
Reapplies the most recently undone edit by popping it from the redo stack and applying its delta to the buffer. Returns `true` if an edit was successfully reapplied, or `false` if no edits remain in the redo stack.

**Parameters:**
None.

**Returns:**
`bool` — true if a redo operation occurred, false otherwise.

**Example:**
```rs
// Attempt to redo the last undone change; returns true only if history exists
let success = buffer.redo();
if !success {
    println!("Nothing left to redo.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [flush_pending_group](flush_pending_group.md)
- [apply_delta](apply_delta.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
<!-- OMEN:SEE_ALSO:END -->
