## handle_ctrl_k

**Syntax:**
```rs
async fn handle_ctrl_k(&mut self, code: KeyCode)
```

**Description:**
Dispatches keyboard shortcuts starting with Ctrl+K to manage UI visibility toggles and application state. It handles clearing history, toggling panes (Terminal, Artifacts, Debug, Tree, Health), controlling autoscroll behavior, and triggering actions like refreshing models or opening session/config views.

**Parameters:**
- `code` — The specific character key pressed following the Ctrl+K combination (e.g., 'c', 't', 'a').

**Returns:**
None (this is an async void method).

**Example:**
```rs
// Simulate pressing Ctrl+K followed by 't' to toggle terminal pane visibility
let code = KeyCode::Char('t');
app.handle_ctrl_k(code).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_config](save_config.md)
- [publish_event](publish_event.md)
- [ui_set_pane_visible](ui_set_pane_visible.md)
- [open_sessions_list](open_sessions_list.md)
- [refresh_models](refresh_models.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
<!-- OMEN:SEE_ALSO:END -->
