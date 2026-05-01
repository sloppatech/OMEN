## execute_tool_call

**Syntax:**
```rs
async fn execute_tool_call(
    &self,
    mut tool_call: crate::agent::tools::ToolCall,
    session_id: Option<&str>,
) -> (String, std::time::Duration)
```

**Description:**  
Executes a tool call with security checks and event tracking. Injects session/origin metadata into arguments, publishes lifecycle events, and returns execution results with timing data.

**Parameters:**
- `tool_call` — Tool invocation details to execute (name + arguments). Modified internally for session tracking.
- `session_id` — Optional context ID for scoped operations. Enables self-modification gating and side effects.

**Returns:**
Tuple of result string (prefixed with "Error: " on failure) and elapsed duration in milliseconds.

**Example:**
```rs
let (result, duration) = app.execute_tool_call(
    ToolCall { name: "context_explain".into(), arguments: json!({"target": "module"}) },
    Some("session_123")
).await;
// result => "Error: invalid module", duration => 42ms
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [tools](tools.md)
- [CommandBus](CommandBus.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
