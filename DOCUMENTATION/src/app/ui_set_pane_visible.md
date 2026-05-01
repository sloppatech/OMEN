## ui_set_pane_visible

**Syntax:**
```rs
pub fn ui_set_pane_visible(&self, pane: crate::app_core::state::ui_chrome::PaneId, visible: bool)
```

**Description:**
Publishes an event to toggle the visibility of a specific UI pane. This function delegates the state change request to the application's event loop via `AppEvent`.

**Parameters:**
- `pane` — The identifier (`PaneId`) of the UI pane to modify.
- `visible` — A boolean flag indicating whether the pane should be shown (`true`) or hidden (`false`).

**Example:**
```rs
// Hide a specific pane by ID
app.ui_set_pane_visible(my_pane_id, false);

// Show the same pane again
app.ui_set_pane_visible(my_pane_id, true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [publish_event](publish_event.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
<!-- OMEN:SEE_ALSO:END -->
