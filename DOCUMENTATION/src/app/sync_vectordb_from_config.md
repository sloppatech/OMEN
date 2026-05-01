## sync_vectordb_from_config

**Syntax:**
```rs
async fn sync_vectordb_from_config(&mut self)
```

**Description:**
Initializes or resets the internal vector database instance based on the current configuration settings. It creates a new `VectorDb` client with configured parameters and an LLM studio client if enabled, otherwise clears it.

**Parameters:**
- None

**Returns:**
None (async function)

**Example:**
```rs
// Usage within an async context
let mut app = App::new(config);
app.sync_vectordb_from_config().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
<!-- OMEN:SEE_ALSO:END -->
