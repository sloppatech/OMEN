## sync_ui_state

**Syntax:**
```rs
pub async fn sync_ui_state(&mut self)
```

**Description:**
Synchronizes the internal application state with `self.ui_state` for UI rendering, excluding domain logic handled elsewhere. It aggregates current artifact details, tool call logs, session lists, context usage metrics, and pane visibility flags into a unified snapshot.

**Parameters:**
- None (method takes no explicit arguments; operates on `&mut self`).

**Returns:**
Description of the return value: This method is asynchronous (`async`) and returns an empty result (`()`), as it directly mutates `self.ui_state`.

**Example:**
```rs
// Usage within a periodic update loop or event handler
app.sync_ui_state().await;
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
