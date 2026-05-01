## session_set_history

**Syntax:**
```rs
pub async fn session_set_history(
    &self,
    history: Vec<crate::llm::Message>,
) -> Result<(), DomainError>
```

**Description:**
Asynchronously replaces the current conversation history of a session with a new list of messages. This function ensures thread-safe updates to the session state.

**Parameters:**
- `history` — A vector of `Message` objects from the `lmstudio` module representing the new conversation history to be set.

**Returns:**
- `Result<(), DomainError>` — Returns `Ok(())` on successful update, or a `DomainError` if the session cannot be retrieved or locked.

**Example:**
```rs
// Minimal usage example
let messages: Vec<Message> = vec![/* ... */];
if let Err(e) = session_context.session_set_history(messages).await {
    eprintln!("Failed to set history: {}", e);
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
