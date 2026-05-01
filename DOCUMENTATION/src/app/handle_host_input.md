## handle_host_input

**Syntax:**
```rs
async fn handle_host_input(&mut self, key: KeyEvent)
```

**Description:**
Processes keyboard events within the host input mode to configure the LLM connection parameters. It accepts character inputs for buffer accumulation and interprets `Enter` key sequences in the format "host:port" to update configuration and refresh model lists.

**Parameters:**
- `key` — The `KeyEvent` struct containing the type of keystroke (character, backspace, enter, escape) currently being processed.

**Example:**
```rs
// Simulate pressing Enter after typing "192.168.1.1:3000"
let key = KeyEvent::new(KeyCode::Enter);
app.handle_host_input(key).await; 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_config](save_config.md)
- [ui_set_focus](ui_set_focus.md)
- [refresh_models](refresh_models.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
<!-- OMEN:SEE_ALSO:END -->
