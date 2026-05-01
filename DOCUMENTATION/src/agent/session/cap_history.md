[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## cap_history

**Syntax:**
```rs
fn cap_history(&mut self)
```

**Description:**
Limits the session message history to a maximum of 50 messages while preserving the system prompt at index 0. If the history exceeds this limit, excess messages are removed from the tail.

**Example:**
```rs
// Prevent unbounded memory growth during long conversations
session.cap_history();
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
