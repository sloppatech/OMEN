## save_artifact

**Syntax:**
```rs
fn save_artifact(&mut self)
```

**Description:**
Attempts to persist the currently active artifact's content to its designated file path on disk. If no path is set, it logs a message instructing the user to open a file from the tree first.

**Parameters:**
None (Method operates on `self`).

**Example:**
```rs
// Triggered internally when the user initiates a save action
app.save_artifact(); 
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
