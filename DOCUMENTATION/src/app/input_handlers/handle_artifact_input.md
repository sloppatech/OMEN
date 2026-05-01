## handle_artifact_input

**Syntax:**
```rs
pub(super) fn handle_artifact_input(&mut self, key: KeyEvent)
```

**Description:**
Processes a `KeyEvent` to perform editing actions on the currently active artifact's buffer. It returns early if no artifact is currently active.

**Parameters:**
- `key` — The input event containing the key press or release information to be processed.

**Example:**
```rs
// Simulating an edit operation within the active artifact context
let mut handler = ArtifactHandler::new();
handler.handle_artifact_input(KeyEvent { code: KeyCode::Char('a'), modifiers: KeyModifiers::NONE });
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [next_pane](next_pane.md)
- [prev_pane](prev_pane.md)
- [pane_up](pane_up.md)
- [pane_down](pane_down.md)
- [copy_focused_content](copy_focused_content.md)
- [handle_chat_history_input](handle_chat_history_input.md)
<!-- OMEN:SEE_ALSO:END -->
