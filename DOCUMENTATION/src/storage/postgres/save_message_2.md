## save_message

**Syntax:**
```rs
async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError>
```

**Description:**
Asynchronously saves a message to the PostgreSQL storage backend for the specified session. It wraps any underlying storage errors into a fatal `DomainError`.

**Parameters:**
- `session_id` — A string slice identifying the current user session.
- `msg` — A reference to the `Message` struct containing data to be persisted.

**Returns:**
A `Result<(), DomainError>` indicating success or a fatal error if persistence fails.

**Example:**
```rs
let status = storage.save_message("sess_123", &message).await;
if let Err(e) = status {
    log_error(format!("Fatal save failure: {}", e));
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_message](save_message.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [load_session_history](load_session_history.md)
<!-- OMEN:SEE_ALSO:END -->
