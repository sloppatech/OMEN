## set_mcp_manager

**Syntax:**
```rs
pub fn set_mcp_manager(&mut self, mcp: Arc<crate::mcp::MCPClientManager>)
```

**Description:**
Assigns a new MCP client manager instance to the application context.

**Parameters:**
- `mcp` — The managed `Arc<MCPClientManager>` instance to set as the current manager.

**Example:**
```rs
let mut app = App::new();
app.set_mcp_manager(Arc::new(MCPClientManager::default()));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
