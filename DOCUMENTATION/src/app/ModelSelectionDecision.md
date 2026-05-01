## ModelSelectionDecision

**Syntax:**
```rs
enum ModelSelectionDecision {
    ActivateAlreadyLoaded,
    PromptUnloadAndLoad,
    LoadDirect,
}
```

**Description:**
Defines the possible actions the application takes when a model selection is required during runtime.

**Example:**
```rs
match decision {
    ModelSelectionDecision::ActivateAlreadyLoaded => use_loaded(),
    ModelSelectionDecision::PromptUnloadAndLoad => handle_prompt(),
    ModelSelectionDecision::LoadDirect => load_new(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
- [set_mcp_manager](set_mcp_manager.md)
<!-- OMEN:SEE_ALSO:END -->
