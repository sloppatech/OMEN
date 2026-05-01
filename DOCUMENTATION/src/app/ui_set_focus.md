## ui_set_focus

**Syntax:**
```rs
pub fn ui_set_focus(&self, focus: Focus)
```

**Description:**
Queues an application event to update the current UI input focus target.

**Parameters:**
- `focus` — The new focus state or control identifier to apply.

**Example:**
```rs
app.ui_set_focus(Focus::First);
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
