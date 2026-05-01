## flush_pending_group

**Syntax:**
```rs
fn flush_pending_group(&mut self)
```

**Description:**
Commit the current pending edit group to the undo stack if the buffer has changed since the group started. This operation converts the text diff into delta records, saves cursor states for potential undo/redo, and clears the redo stack to invalidate any subsequent operations within this group.

**Parameters:**
- None

**Returns:**
None (Void function).

**Example:**
```rs
// Example of calling flush_pending_group on an editor instance
let mut buffer = EditorBuffer::new();
buffer.start_editing_group(/* ... */);
buffer.insert_text("Hello"); // Simulate changes
buffer.flush_pending_group(); // Commit to undo stack
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [to_text](to_text.md)
- [lines_from_text](lines_from_text.md)
- [compute_text_delta](compute_text_delta.md)
- [from_text](from_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
<!-- OMEN:SEE_ALSO:END -->
