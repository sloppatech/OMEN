## load_session_history

**Syntax:**
```rs
async fn load_session_history(&self, session_id: &str) -> anyhow::Result<Vec<Message>>
```

**Description:**
Retrieves the complete message history for a specified session from the SQLite database. The function executes an asynchronous blocking task to query and deserialize stored messages ordered by timestamp.

**Parameters:**
- `session_id` — A string slice representing the unique identifier of the chat session to retrieve.

**Returns:**
A vector of `Message` objects containing role, content, tool calls, call IDs, and names, sorted in ascending order by timestamp. Returns an error if the database connection fails or query execution encounters issues.

**Example:**
```rs
// Retrieve history for a specific session
let messages = load_session_history("session_123").await?;
for msg in &messages {
    println!("{}: {}", msg.role, msg.content);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [load_session_history](load_session_history.md)
- [SqliteStorage](SqliteStorage.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
