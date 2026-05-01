## is_generating

**Syntax:**
```rust
pub fn is_generating(&self) -> bool;
```

**Description:**
Returns the current status of the application's generation process. Indicates whether a generation operation is currently in progress by reading the `generating` flag from the UI state.

**Parameters:**
- None

**Returns:**
`true` if a generation process is active, otherwise `false`.

**Example:**
```rust
if app.is_generating() {
    println!("Generation is still running...");
}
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
