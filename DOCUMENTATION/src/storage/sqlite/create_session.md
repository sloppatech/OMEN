## create_session

**Syntax:**
```rs
async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError>
```

**Description:**
Creates a new session record in the SQLite database and returns its unique identifier. The operation generates a UUID, captures the current timestamp, and executes an asynchronous blocking task to ensure thread safety.

**Parameters:**
- `name` — The display name for the new session.
- `model` — The model identifier associated with this session.

**Returns:**
A string containing the unique ID of the newly created session, or a `DomainError::Fatal` if the database operation fails.

**Example:**
```rs
let session_id = create_session("New Chat", "llama-3").await?;
// session_id now holds the UUID for the inserted row
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [create_session](create_session_2.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
