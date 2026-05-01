## SnippetManifest

**Syntax:**  
```rs
struct SnippetManifest {
    name: String,
    text: String,
}
```

**Description:**  
Represents metadata for a code snippet, storing its identifier and content.

**Example:**  
```rs
let manifest = SnippetManifest {
    name: "example".to_string(),
    text: "code snippet here".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
- [set_mcp_manager](set_mcp_manager.md)
<!-- OMEN:SEE_ALSO:END -->
