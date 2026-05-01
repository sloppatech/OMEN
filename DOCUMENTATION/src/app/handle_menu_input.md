## handle_menu_input

**Syntax:**
```rs
async fn handle_menu_input(&mut self, key: KeyEvent)
```

**Description:**
Processes keyboard events to control the application menu interface. It handles navigation between menus and items, as well as opening, closing, and activating menu actions based on user input.

**Parameters:**
- `key` — The current `KeyEvent` received from the input system containing the key code.

**Example:**
```rs
// Minimal usage example within a handler loop
self.handle_menu_input(key_event).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [publish_event](publish_event.md)
- [ui_set_focus](ui_set_focus.md)
- [dispatch_action](dispatch_action.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
<!-- OMEN:SEE_ALSO:END -->
