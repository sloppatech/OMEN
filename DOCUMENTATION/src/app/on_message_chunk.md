## on_message_chunk

**Syntax:**
```rs
pub fn on_message_chunk(&mut self, chunk: &str)
```

**Description:**
Processes an incoming message fragment by updating model counters, appending data to debug output, and managing scroll positions for chat history.

**Parameters:**
- `chunk` — The string slice containing the current segment of received message data.

**Example:**
```rs
// Call method on instance when receiving data
app.on_message_chunk("New line of text");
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
