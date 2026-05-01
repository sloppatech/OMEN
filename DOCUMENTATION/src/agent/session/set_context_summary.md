## set_context_summary

**Syntax:**
```rs
pub fn set_context_summary(&mut self, summary: Option<String>)
```

**Description:**
Updates the session's context summary and marks the summary as clean.

**Parameters:**
- `summary` — The new summary string, or `None` to reset it to an empty string.

**Example:**
```rs
// Update summary with a new value
session.set_context_summary(Some("User logged in".to_string()));

// Reset summary to default (empty)
session.set_context_summary(None);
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
