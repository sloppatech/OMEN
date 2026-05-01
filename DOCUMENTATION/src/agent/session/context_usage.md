## context_usage

**Syntax:**
```rs
pub fn context_usage(&self) -> (usize, usize, usize);
```

**Description:**
Returns the current token usage statistics for the active session. It provides a tuple containing the number of tokens currently used, the configured maximum context length, and the safety margin.

**Parameters:**
- None

**Returns:**
A tuple `(used, max, margin)` where:
- `used` — The number of tokens currently consumed by the session.
- `max` — The maximum allowed context length defined in the client configuration.
- `margin` — The safety margin reserved within the context limit as per configuration.

**Example:**
```rs
let (current, limit, buffer) = agent.context_usage();
println!("Used: {}/{}, Safety Margin: {}", current, limit, buffer);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
- [begin_user_turn](begin_user_turn.md)
<!-- OMEN:SEE_ALSO:END -->
