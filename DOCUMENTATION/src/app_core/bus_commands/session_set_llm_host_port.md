## session_set_llm_host_port

**Syntax:**
```rs
pub async fn session_set_llm_host_port(&self, host: String, port: u16) -> Result<(), DomainError>
```

**Description:**
Asynchronously updates the LLM client configuration within the current session to use the specified host and port. This operation acquires a lock on the session before modifying the underlying client settings.

**Parameters:**
- `host` — The hostname or IP address of the LLM service.
- `port` — The TCP port number for the LLM service connection.

**Returns:**
- `Result<(), DomainError>` — Returns `Ok(())` on success, or a `DomainError` if the session fails to initialize or acquire the lock.

**Example:**
```rs
// Set the LLM host and port in an active session
session_set_llm_host_port("192.168.1.50", 8080).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
