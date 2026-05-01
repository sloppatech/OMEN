## rename_session

**Syntax:**
```rs
async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError>
```

**Description:**
Asynchronously renames an existing session in the SQLite database by updating its `name` field. This operation executes the update logic on a background thread to avoid blocking the async runtime.

**Parameters:**
- `session_id` — The unique identifier of the session to be renamed.
- `name` — The new name to assign to the specified session.

**Returns:**
Result indicating success or failure, containing either an empty unit value on success or a `DomainError::Fatal` if the operation encounters a critical database error.

**Example:**
```rs
// Renames a session with ID "abc-123" to "New Session Name"
rename_session("abc-123", "New Session Name").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [rename_session](rename_session_2.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
