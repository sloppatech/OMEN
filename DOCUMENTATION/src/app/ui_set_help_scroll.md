## ui_set_help_scroll

**Syntax:**
```rs
pub fn ui_set_help_scroll(&self, scroll: u16)
```

**Description:**
Publishes a UI event to update the application's help interface scroll position.

**Parameters:**
- `scroll` — The new scroll offset value (u16).

**Example:**
```rs
app.ui_set_help_scroll(20);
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
