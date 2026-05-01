## perform_action

**Syntax:**
```rs
pub fn perform_action(&mut self, action: BufferAction, context: ActionContext) -> BufferActionResult
```

**Description:**
Executes the specified `BufferAction` within the buffer and returns the resulting status. It handles edits, navigation, undo, and redo operations by delegating to internal methods.

**Parameters:**
- `action` — The type of operation to perform (e.g., Edit, Navigate, Undo, Redo).
- `context` — Contextual data required for navigation actions.

**Returns:**
A `BufferActionResult` indicating whether the buffer state was unchanged or modified by the action.

**Example:**
```rs
// Trigger an edit operation and check if the buffer changed
let result = buffer.perform_action(BufferAction::Edit(event), context);
if result == BufferActionResult::Changed {
    // Handle change logic
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [undo](undo.md)
- [redo](redo.md)
- [execute_event](execute_event.md)
- [execute_navigation](execute_navigation.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
<!-- OMEN:SEE_ALSO:END -->
