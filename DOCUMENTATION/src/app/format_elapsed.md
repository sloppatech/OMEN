## format_elapsed

**Syntax:**
```rs
fn format_elapsed(d: std::time::Duration) -> String
```

**Description:**
Converts a `std::time::Duration` into a formatted string representation of elapsed time. It displays durations under one second in milliseconds and longer durations in seconds with three decimal places.

**Parameters:**
- `d` — The duration to format.

**Returns:**
A string containing the formatted time, prefixed with a space (e.g., " 42ms" or " 1.234s").

**Example:**
```rs
let d = std::time::Duration::from_millis(150);
let result = format_elapsed(d); // returns " 150ms"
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
