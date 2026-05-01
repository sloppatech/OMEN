## session_arc

**Syntax:**
```rs
async fn session_arc(&self) -> Result<Arc<TokioMutex<Session>>, DomainError>
```

**Description:**
Retrieves a shared reference to the current session wrapped in an `Arc` and `TokioMutex`. Returns a fatal domain error if the session has not been initialized.

**Parameters:**
- None

**Returns:**
A `Result` containing either the `Arc<TokioMutex<Session>>` or a `DomainError::Fatal` indicating the session is missing.

**Example:**
```rs
// Minimal usage example
let session = bus.session_arc().await?;
// Use `session` to lock and access the inner Session data
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
