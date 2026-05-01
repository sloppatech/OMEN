## detect_completion_signals

**Syntax:**
```rs
pub fn detect_completion_signals(content: &str) -> bool
```

**Description:**
Determines if the provided text contains any predefined phrases indicating that a task has been completed. It performs a case-insensitive search for specific completion keywords within the input string.

**Parameters:**
- `content` — The string to be analyzed for completion signals.

**Returns:**
`true` if the content matches any of the defined completion phrases; otherwise, `false`.

**Example:**
```rs
// Returns true
let is_done = detect_completion_signals("Task complete");

// Returns false
let is_active = detect_completion_signals("Still working on it");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
<!-- OMEN:SEE_ALSO:END -->
