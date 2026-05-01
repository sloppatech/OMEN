## adopt_mcp_from

**Syntax:**
```rs
pub fn adopt_mcp_from(&mut self, source: &Arc<ToolRegistry>)
```

**Description:**
Clones the `mcp` field from a source `ToolRegistry` into the current instance's tools if the internal tool store is not shared (i.e., has no other references). This operation attempts to mutate the existing registry in-place rather than replacing it.

**Parameters:**
- `source` — A reference to an `Arc<ToolRegistry>` containing the source data to adopt.

**Example:**
```rs
// Attempt to adopt MCP configuration from another shared registry
session.adopt_mcp_from(&other_registry);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Session](Session.md)
- [new](new.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
- [begin_user_turn](begin_user_turn.md)
<!-- OMEN:SEE_ALSO:END -->
