## refresh_models

**Syntax:**
```rs
pub async fn refresh_models(&mut self)
```

**Description:**
Dispatches the `RefreshModels` command to update agent models and updates the Qdrant health status based on configuration. This method acts as a dispatcher, ensuring model refresh is treated as a capability boundary command.

**Parameters:**
None (instance method).

**Returns:**
None (async void operation).

**Example:**
```rs
// Minimal usage example
app.refresh_models().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [dispatch_command](dispatch_command.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
<!-- OMEN:SEE_ALSO:END -->
