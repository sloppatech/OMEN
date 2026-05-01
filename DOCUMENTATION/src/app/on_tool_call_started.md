## on_tool_call_started

**Syntax:**
```rs
pub fn on_tool_call_started(&mut self, name: &str, args: &str)
```

**Description:**
Logs a debug message indicating that a tool call has begun, including the tool's name and arguments. This function is used to track tool invocation events within the application.

**Parameters:**
- `name` — The identifier or name of the tool being called.
- `args` — A string representation of the arguments passed to the tool.

**Example:**
```rs
// Minimal usage example in Rust context
let mut app = App::new();
app.on_tool_call_started("search", "{query: 'example'}");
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
