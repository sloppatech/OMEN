## execute_model_change

**Syntax:**
```rs
pub async fn execute_model_change(&mut self, model_id: &str)
```

**Description:**
Changes the active chat LLM by unloading any currently loaded non-embedding models, updating configuration and registry settings, then initiating a load for the new target model. It also refreshes the available models list upon completion.

**Parameters:**
- `model_id` — The identifier string of the target model to load (must not be an embedding model).

**Returns:**
This function returns `()`; it performs its actions asynchronously via internal command dispatching.

**Example:**
```rs
// Switch from "llama-2" to "mistral-7b"
app.execute_model_change("mistral-7b").await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_config](save_config.md)
- [dispatch_command](dispatch_command.md)
- [refresh_models](refresh_models.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
<!-- OMEN:SEE_ALSO:END -->
