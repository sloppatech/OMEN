## ui_set_mcp_cursor

**Syntax:**
```rs
pub fn ui_set_mcp_cursor(&self, cursor: usize)
```

**Description:**
Sets the mouse cursor position for the MCP (Multi-Cursor Pointer) interface by publishing a `SetMcpCursor` event. This method triggers an immediate UI update via the application's event dispatching system.

**Parameters:**
- `cursor` — The new zero-based index or coordinate representing the desired MCP cursor position.

**Example:**
```rs
// Update the MCP cursor to the 5th position
app.ui_set_mcp_cursor(5);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [publish_event](publish_event.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
<!-- OMEN:SEE_ALSO:END -->
