## take_context_summary_if_dirty

**Syntax:**
```rs
pub fn take_context_summary_if_dirty(&mut self) -> Option<String>
```

**Description:**
Returns the current context summary as a string if it has been marked as dirty, and clears the dirty flag. Returns `None` if the summary is not dirty or is empty.

**Parameters:**
- None (operates on the instance's internal state).

**Returns:**
`Option<String>` — The context summary wrapped in `Some` if available and dirty; otherwise `None`.

**Example:**
```rs
// If the session has a dirty summary, it is returned and marked clean.
let summary = session.take_context_summary_if_dirty();
if let Some(msg) = summary {
    println!("New context: {}", msg);
} else {
    println!("No new context available.");
}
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
