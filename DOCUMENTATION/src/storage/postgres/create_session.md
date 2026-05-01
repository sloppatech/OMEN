## create_session

**Syntax:**
```rs
async fn create_session(&self, name: &str, model: &str) -> Result<String>
```

**Description:**
Creates a new session record in the database with a generated UUID and returns its unique identifier.

**Parameters:**
- `name` — The name of the session to be created.
- `model` — The model identifier associated with the session.

**Returns:**
A string containing the unique session ID (UUID) on success.

**Example:**
```rs
let id = session.create_session("my_session", "latest").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sessions_table](sessions_table.md)
- [create_session](create_session_2.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
<!-- OMEN:SEE_ALSO:END -->
