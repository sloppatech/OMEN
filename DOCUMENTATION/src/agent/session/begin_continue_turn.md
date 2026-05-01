## begin_continue_turn

**Syntax:**
```rs
pub fn begin_continue_turn(&mut self) -> Message;
```

**Description:**
Creates and returns a `Message` instructing the agent to resume exactly where it left off without repeating previous content. It also appends this message to the session history and triggers a history capacity check.

**Parameters:**
- None

**Returns:**
A `Message` object with the role "user" containing the instruction to continue the turn.

**Example:**
```rs
let next_step = session.begin_continue_turn();
// The agent will receive 'next_step' as its input for the continuation.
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
- [set_tool_router_prompt](set_tool_router_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
