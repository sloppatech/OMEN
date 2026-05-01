## open_sessions_list

**Syntax:**
```rs
async fn open_sessions_list(&mut self)
```

**Description:**
Initializes the session list UI by resetting internal state flags and cursor, makes the sessions pane visible, sets focus to it, and dispatches a command to load the list of existing sessions (excluding the current one).

**Parameters:**
- None.

**Returns:**
None (this is an asynchronous method returning `()`).

**Example:**
```rs
// Usage within an async context
self.open_sessions_list().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ui_set_focus](ui_set_focus.md)
- [ui_set_pane_visible](ui_set_pane_visible.md)
- [dispatch_command](dispatch_command.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
<!-- OMEN:SEE_ALSO:END -->
