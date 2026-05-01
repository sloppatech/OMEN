## load_session

**Syntax:**
```rs
async fn load_session(&mut self, id: &str)
```

**Description:**
Initiates an asynchronous command to load a specific session identified by the provided ID and logs the successful loading event.

**Parameters:**
- `id` — A string slice containing the unique identifier of the session to be loaded.

**Example:**
```rs
// minimal usage example
agent.load_session("sess_12345").await;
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
