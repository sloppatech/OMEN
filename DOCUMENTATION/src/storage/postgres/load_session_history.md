## load_session_history

**Syntax:**
```rs
async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>>
```

**Description:**
Retrieves the complete message history for a specific session from the PostgreSQL database and reconstructs it into a vector of `Message` objects. It handles deserialization of JSON-encoded tool calls stored in the database.

**Parameters:**
- `session_id` — The unique identifier string used to filter messages belonging to a specific conversation session.

**Returns:**
A `Result` containing a `Vec<Message>` with all records from the specified session ordered by timestamp, or an error if the query fails.

**Example:**
```rs
let history = storage.load_session_history(&session_id).await?;
for msg in history {
    println!("{}: {}", msg.role, msg.content);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_table](messages_table.md)
- [load_session_history](load_session_history_2.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
