## Snippet

**Syntax:**
```rs
pub struct Snippet {
    pub name: String,
    pub text: String,
}
```

**Description:**
Represents a named code snippet containing an identifier and its associated content string. Used for storing reusable segments of source code or text within the application.

**Example:**
```rs
let example = Snippet {
    name: "loop".into(),
    text: "for i in 0..10 {}".into(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
- [set_mcp_manager](set_mcp_manager.md)
<!-- OMEN:SEE_ALSO:END -->
