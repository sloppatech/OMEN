## session_history

**Syntax:**
```rs
pub async fn session_history(&self) -> Result<Vec<crate::llm::Message>, DomainError>
```

**Description:**
Retrieves the complete history of messages from the current LLM session. Returns a vector containing all recorded messages or a domain error if the session cannot be accessed.

**Parameters:**
- None (method takes `&self`).

**Returns:**
A `Result` containing:
- `Ok(Vec<crate::llm::Message>)`: A clone of the current message history.
- `Err(DomainError)`: An error if accessing or locking the session fails.

**Example:**
```rs
let messages = bus.session_history().await?;
for msg in messages {
    println!("{}", msg.content);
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
