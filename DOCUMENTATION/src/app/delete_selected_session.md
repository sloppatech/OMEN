## delete_selected_session

**Syntax:**
```rs
async fn delete_selected_session(&mut self)
```

**Description:**
Initiates the deletion of sessions, either multiple marked ones or the currently active session. It removes the selected sessions from storage and refreshes the UI list to reflect the changes. If the deleted session was the current one, a new "New Session" is automatically created.

**Parameters:**
- None (method on `self`)

**Example:**
```rs
// Triggered internally when the user confirms deletion of selected sessions
let _ = app.delete_selected_session().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [publish_event](publish_event.md)
- [dispatch_command](dispatch_command.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
<!-- OMEN:SEE_ALSO:END -->
