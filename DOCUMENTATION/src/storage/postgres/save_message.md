## save_message

**Syntax:**
```rs
async fn save_message(&self, session_id: &str, msg: &Message) -> Result<()>
```

**Description:**
Stores a message within the PostgreSQL `messages` table for a specific session. It serializes tool call data to JSON before persisting the record with a UTC timestamp.

**Parameters:**
- `session_id` — The unique identifier of the chat session associated with this message.
- `msg` — A reference to the `Message` struct containing the role, content, and optional tool details to be saved.

**Returns:**
An empty `Ok(())` on success or a `Result` error indicating database failure.

**Example:**
```rs
// Minimal usage example
let result = storage.save_message(&session_id, &message).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_table](messages_table.md)
- [save_message](save_message_2.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [load_session_history](load_session_history.md)
<!-- OMEN:SEE_ALSO:END -->
