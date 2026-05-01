## session_context_usage

**Syntax:**
```rs
pub async fn session_context_usage(&self) -> Result<(usize, usize, usize), DomainError>
```

**Description:**
Asynchronously retrieves the current usage statistics for the active session context by locking the internal session state. Returns a tuple containing three size metrics or a `DomainError` if the session cannot be accessed.

**Parameters:**
- None.

**Returns:**
A `Result` containing a tuple `(usize, usize, usize)` representing the usage counts (e.g., total commands, successful operations, failed operations) on success, or a `DomainError` if retrieval fails.

**Example:**
```rs
let stats = app_context.session_context_usage().await?;
println!("Usage: {:?}", stats);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
