## on_tool_call_failed

**Syntax:**
```rs
pub fn on_tool_call_failed(&mut self, name: &str, args: &str, error: &str)
```

**Description:**
Logs a formatted message indicating that a tool call has failed, including the tool name, arguments, and the specific error encountered.

**Parameters:**
- `name` — The identifier or name of the tool that failed to execute.
- `args` — The string representation of the arguments passed to the failing tool.
- `error` — A description of the error that occurred during execution.

**Example:**
```rs
// Simulates a failure for a search_tool with specific query and an invalid API response
self.on_tool_call_failed("search_tool", "query='rust docs'", "404 Not Found");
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
