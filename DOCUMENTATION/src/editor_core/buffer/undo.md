## undo

**Syntax:**
```rs
pub fn undo(&mut self) -> bool
```

**Description:**
Reverts the most recent edit operation by applying its inverse delta and restoring cursor positions. Pushes the current state to the redo stack, or returns false if no edits are available to undo.

**Parameters:**
- None

**Returns:**
`true` if an edit was successfully reversed; `false` if the undo stack is empty.

**Example:**
```rs
if editor.undo() {
    println!("Last action undone.");
} else {
    println!("Nothing to undo.");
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
