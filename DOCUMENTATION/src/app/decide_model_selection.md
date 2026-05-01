## decide_model_selection

**Syntax:**
```rs
fn decide_model_selection(
    inventory: &[crate::app_core::interfaces::LlmModelInfo],
    target_model_id: &str,
    embedding_model_id: &str,
) -> ModelSelectionDecision
```

**Description:**
Determines the appropriate action to take when a specific chat model is requested for use. It checks if the target model is already loaded or if other active models require unloading before loading the new one.

**Parameters:**
- `inventory` — A slice of available LLM model information objects representing the current system state.
- `target_model_id` — The ID string of the chat model requested for selection.
- `embedding_model_id` — The ID string of the currently active embedding model to exclude from unload logic.

**Returns:**
A `ModelSelectionDecision` enum value indicating one of three actions:
1. `ActivateAlreadyLoaded`: The target model is already active in memory.
2. `PromptUnloadAndLoad`: A different chat model is loaded; the system should prompt to unload it before loading the new one.
3. `LoadDirect`: No conflicting chat models are loaded; the new model can be loaded immediately.

**Example:**
```rs
let decision = decide_model_selection(&inventory, "llama-2", "text-embedding-ada");
match decision {
    ModelSelectionDecision::ActivateAlreadyLoaded => println!("Model already active"),
    ModelSelectionDecision::PromptUnloadAndLoad => println!("Need to unload other model first"),
    ModelSelectionDecision::LoadDirect => load_model_now("llama-2"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
- [set_mcp_manager](set_mcp_manager.md)
<!-- OMEN:SEE_ALSO:END -->
