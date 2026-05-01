## apply_tool_result_guards

**Syntax:**
```rs
fn apply_tool_result_guards(&mut self, tool_call: &ToolCall, result: &str)
```

**Description:**
Analyzes the outcome of a tool execution to enforce safety constraints and prevent infinite loops. It updates internal state tracking for recent calls, error counts, and step limits, injecting system warnings into the history when specific risky patterns are detected.

**Parameters:**
- `tool_call` — The `ToolCall` instance being executed, containing the tool name and arguments used to identify repeated or cyclic behavior.
- `result` — A string representing the raw output of the tool execution; used to detect error prefixes (e.g., "Error:") for consecutive failure tracking.

**Example:**
```rs
// Simulating a scenario where a tool fails repeatedly, triggering Guard 3
let mut session = AgentSession::new();
session.apply_tool_result_guards(&ToolCall { name: "get_weather".into(), arguments: "{}".into() }, "Error: API timeout");
// If called two more times with the same error, a system message is pushed to history warning about 3 consecutive failures.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [hash_args](hash_args.md)
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
