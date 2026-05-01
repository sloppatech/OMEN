## handle_tree_input

**Syntax:**
```rs
pub(super) fn handle_tree_input(app: &mut App, key: KeyEvent)
```

**Description:**
Processes keyboard events to navigate the file tree or interact with selected nodes. It handles up/down arrows for navigation and the Enter key to open files or toggle directories.

**Parameters:**
- `app` — A mutable reference to the application state used to update focus, artifacts, and UI visibility.
- `key` — The `KeyEvent` currently being processed, containing the input code (e.g., Up, Down, Enter).

**Example:**
```rs
// Simulating an Enter key press on a file node (pseudo-code logic)
let mut app = App::new();
app.pane_layout.tree.select_file_node("/path/to/main.rs");
handle_tree_input(&mut app, KeyEvent::new(KeyCode::Enter));
// Result: File content loaded into Artifact pane and focus shifts to it.
```
