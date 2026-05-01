## sync_from_archon_state

**Syntax:**
```rs
pub async fn sync_from_archon_state(&mut self)
```

**Description:**
This asynchronous function synchronizes the application's local state with the `ArchonState` lock, acting as the single source of truth for session data, UI configuration, model loading status, and event logs. It updates internal fields, manages menu selections safely within bounds, and dispatches specific UI events when new conditions (such as a missing loaded model) are detected.

**Parameters:**
None. This is an instance method on the `App` struct.

**Returns:**
This function does not return a value (`()`).

**Example:**
```rs
// Usage within an async context where `self` is an `&mut App`
app.sync_from_archon_state().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [publish_event](publish_event.md)
- [is_generating](is_generating.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
<!-- OMEN:SEE_ALSO:END -->
