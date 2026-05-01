## save_message

**Syntax:**
```rs
pub async fn save_message(&self, session_id: &str, msg: &Message) -> anyhow::Result<()>
```

**Description:**
Asynchronously persists a chat message to the SQLite database within a specific session. The function clones required data and executes an insert operation on a blocking thread pool to ensure non-blocking I/O performance.

**Parameters:**
- `session_id` — A string slice identifying the conversation session where the message belongs.
- `msg` — A reference to the `Message` struct containing details like role, content, tool calls, and timestamps to be saved.

**Returns:**
Description of the return value (functions only).
- An `anyhow::Result<()>` indicating success or an error if the database insertion fails.

**Example:**
```rs
// Save a message to the SQLite storage
store.save_message("chat_123", &my_message).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_message](save_message.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
