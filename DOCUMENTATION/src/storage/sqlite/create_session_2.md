## create_session

**Syntax:**
```rs
async fn create_session(&self, name: &str, model: &str) -> anyhow::Result<String>
```

**Description:**
Creates a new session record in the SQLite database and returns its generated UUID. The operation is executed on a background thread pool to prevent blocking the async runtime.

**Parameters:**
- `name` — The human-readable name assigned to the session.
- `model` — The identifier of the model associated with this session.

**Returns:**
A string containing the unique UUID (`id`) generated for the new session upon successful insertion.

**Example:**
```rs
let id = create_session("My Session", "llama-7b").await?;
// id now holds a value like "550e8400-e29b..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [create_session](create_session.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
