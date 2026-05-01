## cancel_generation

**Syntax:**
```rs
pub fn cancel_generation(&mut self)
```

**Description:**
Stops any currently active generation task by aborting its associated handle. This method clears the internal reference to ensure no further operations are attempted on the aborted task.

**Example:**
```rs
// Cancel an ongoing generation process
session.cancel_generation();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
- [begin_user_turn](begin_user_turn.md)
<!-- OMEN:SEE_ALSO:END -->
