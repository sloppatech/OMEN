## set_focus

**Syntax:**
```rs
fn set_focus(&mut self, focus: Focus)
```

**Description:**
Publishes a UI event to update the application's active focus target.

**Parameters:**
- `focus` — Specifies the new focus state or UI element to receive input priority.

**Example:**
```rs
app.set_focus(Focus::Window(1));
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
