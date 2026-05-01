## allow_tool_for_session

**Syntax:**
```rs
pub async fn allow_tool_for_session(&self, call: &crate::agent::tools::ToolCall)
```

**Description:**
Dynamically updates the current session's whitelist of allowed commands and tools based on the provided tool invocation. If the invoked tool is `execute_command`, it extracts and allows the specific command base; otherwise, it adds the tool name to the allowed list if not already present.

**Parameters:**
- `call` — A reference to the `ToolCall` object containing the tool's name and arguments being executed.

**Returns:**
This is an asynchronous void function (returns `()`).

**Example:**
```rs
// Simulating a call to allow an 'ls' command during execution
let mut call = ToolCall {
    name: "execute_command".to_string(),
    arguments: serde_json::json!({ "command": "/bin/ls -la" }),
};
bus.allow_tool_for_session(&call).await;
// Now '/bin/ls' is in the session_allowed_commands list.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tools](tools.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
