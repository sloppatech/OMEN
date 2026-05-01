## session_set_llm_reasoning_mode

**Syntax:**
```rs
pub async fn session_set_llm_reasoning_mode(&self, enabled: bool) -> Result<(), DomainError>
```

**Description:**
Enables or disables the reasoning mode for the current LLM client within the active session. This function is asynchronous and requires acquiring a lock on the session state to modify the client configuration safely.

**Parameters:**
- `enabled` — A boolean flag indicating whether to enable (`true`) or disable (`false`) the reasoning mode.

**Returns:**
A `Result<(), DomainError>` that completes successfully when the mode is updated, or returns a `DomainError` if the session cannot be accessed or locked.

**Example:**
```rs
// Enable reasoning mode for the current session
let result = app_session.session_set_llm_reasoning_mode(true).await;
if let Err(e) = result {
    // Handle domain error
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
