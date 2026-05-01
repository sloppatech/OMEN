## populate_artifact_from_tool

**Syntax:**
```rs
fn populate_artifact_from_tool(&mut self, call: &ToolCall)
```

**Description:**
Extracts a file path from a `ToolCall` argument and loads the corresponding file content into the active artifact state. If successful, it updates the UI to display the newly loaded artifacts pane.

**Parameters:**
- `call` — A reference to a `ToolCall` containing tool arguments (e.g., "file_write", "search_replace") from which the file path is extracted.

**Example:**
```rs
// Simulate loading an artifact when a user executes a file write command
let call = ToolCall {
    name: "file_write".to_string(),
    arguments: serde_json::json!({"path": "/src/main.rs"}),
};
app.populate_artifact_from_tool(&call);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ui_set_pane_visible](ui_set_pane_visible.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
<!-- OMEN:SEE_ALSO:END -->
