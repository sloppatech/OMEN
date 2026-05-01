## create_session

**Syntax:**
```rs
async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError>
```

**Description:**
Creates a new database session by delegating to the underlying `Storage` implementation. It wraps any storage errors into a fatal `DomainError`.

**Parameters:**
- `name` — The identifier for the new session.
- `model` — The name of the data model associated with this session.

**Returns:**
A `Result<String, DomainError>` containing the unique session ID upon success, or a fatal error if creation fails.

**Example:**
```rs
// minimal usage example
let session_id = create_session(&self, "my_session", "UserModel").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [create_session](create_session.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
<!-- OMEN:SEE_ALSO:END -->
