## handle_tool_pane

**Syntax:**
```rs
pub(super) async fn handle_tool_pane(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes keyboard input for the tool pane interface, managing tool invocation overlays, inspection modes, and navigation between tool logs and browse lists.

**Parameters:**
- `app` — A mutable reference to the main application state.
- `key` — The incoming key event to be processed.

**Returns:**
`true` if the key event was handled by the tool pane logic; otherwise, `false`.

**Example:**
```rs
// Example of handling a key event within the main input loop
if handle_tool_pane(&mut app, event).await {
    // Event consumed by tool pane
} else {
    // Pass event to other components
}
```
