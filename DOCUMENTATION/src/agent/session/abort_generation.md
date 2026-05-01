## abort_generation

**Syntax:**
```rs
pub fn abort_generation(&mut self);
```

**Description:**
Initiates the termination of the current generation process by delegating to `cancel_generation`. This method is used when the agent session needs to stop an ongoing operation immediately.

**Parameters:**
- None

**Example:**
```rs
// Stop the current generation in a mutable session reference
session.abort_generation();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cancel_generation](cancel_generation.md)
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [begin_user_turn](begin_user_turn.md)
<!-- OMEN:SEE_ALSO:END -->
