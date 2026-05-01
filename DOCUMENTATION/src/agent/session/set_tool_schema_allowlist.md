## set_tool_schema_allowlist

**Syntax:**
```rs
pub fn set_tool_schema_allowlist(&mut self, allow: Option<HashSet<String>>)
```

**Description:**
Sets or clears the tool schema allowlist for the session. Controls which tools are accessible by specifying their names in an optional HashSet.

**Parameters:**
- `allow` — An optional HashSet of strings representing allowed tool names. Pass None to clear the allowlist entirely.

**Example:**
```rs
// Set specific allowed tools
let mut tools = HashSet::new();
tools.insert("search".to_string());
tools.insert("browse".to_string());
session.set_tool_schema_allowlist(Some(tools));

// Clear all tool restrictions
session.set_tool_schema_allowlist(None);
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
