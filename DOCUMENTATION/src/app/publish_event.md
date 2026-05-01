## publish_event

**Syntax:**
```rs
pub fn publish_event(&self, event: AppEvent)
```

**Description:**
Publishes the specified application event to the registry's event bus. This broadcasts the event to all registered subscribers within the application context.

**Parameters:**
- `event` — The `AppEvent` instance containing data or a message type to broadcast.

**Example:**
```rs
// Triggering a configuration update event
app.publish_event(AppEvent::ConfigUpdated);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
