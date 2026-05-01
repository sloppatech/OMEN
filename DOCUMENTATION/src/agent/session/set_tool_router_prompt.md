[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## set_tool_router_prompt

**Syntax:**
```rs
pub fn set_tool_router_prompt(&mut self, prompt: Option<String>)
```

**Description:**
Updates the tool router configuration by storing an optional prompt and injecting a corresponding system message into the session history. It ensures any previous router injection messages are removed before inserting the new one immediately after the main system prompt.

**Parameters:**
- `prompt` — An optional string containing the new router instructions; if `None`, only old router messages are cleared without adding a new one.

**Returns:**
This function returns no value (void).

**Example:**
```rs
// Initialize with a specific routing instruction
session.set_tool_router_prompt(Some("You must route all queries to the search tool.".to_string()));

// Later, remove the router prompt entirely
session.set_tool_router_prompt(None);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cap_history](cap_history.md)
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [abort_generation](abort_generation.md)
<!-- OMEN:SEE_ALSO:END -->
