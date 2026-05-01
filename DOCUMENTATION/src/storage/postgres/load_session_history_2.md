## load_session_history

**Syntax:**
```rs
async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError>
```

**Description:**
Retrieves the complete history of messages associated with a specific session ID from the Postgres storage layer. It wraps lower-level storage errors into fatal domain errors for consistent error handling.

**Parameters:**
- `session_id` — The unique identifier string for the session whose message history is being requested.

**Returns:**
A `Result` containing a vector of `Message` objects on success, or a `DomainError` wrapping a fatal storage exception if the operation fails.

**Example:**
```rs
// Usage within an async context
let messages = session_manager.load_session_history(&session_id).await?;
for msg in messages {
    println!("Received: {}", msg.content);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_session_history](load_session_history.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
