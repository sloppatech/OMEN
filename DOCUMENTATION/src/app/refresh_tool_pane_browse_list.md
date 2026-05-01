## refresh_tool_pane_browse_list

**Syntax:**
```rs
pub fn refresh_tool_pane_browse_list(&mut self)
```

**Description:**
Refreshes the internal tool pane state by retrieving all available tool schemas from the registry and populating the `tools` vector with parsed definitions. It extracts function names, descriptions, and full schemas to create UI-ready objects.

**Parameters:**
- None

**Returns:**
None (void function)

**Example:**
```rs
// Call this method whenever the available tools change in the registry
app_instance.refresh_tool_pane_browse_list();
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
