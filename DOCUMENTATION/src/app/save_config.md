## save_config

**Syntax:**
```rs
fn save_config(&mut self)
```

**Description:**
Persist the current application configuration to disk and triggers UI reset and state update events. If saving fails, it logs an error message without halting execution.

**Parameters:**
None

**Example:**
```rs
// Called within a menu handler to persist changes and close the dialog
app.save_config();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [publish_event](publish_event.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
