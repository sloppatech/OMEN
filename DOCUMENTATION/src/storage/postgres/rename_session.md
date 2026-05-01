## rename_session

**Syntax:**
```rs
async fn rename_session(&self, session_id: &str, name: &str) -> Result<()>
```

**Description:**
Asynchronously updates the name of an existing session in the database. It executes a SQL UPDATE statement targeting the specific sessions table associated with the storage instance.

**Parameters:**
- `session_id` — The unique identifier of the session to rename.
- `name` — The new name string to assign to the session.

**Returns:**
A `Result<()>` indicating success or failure; returns `Ok(())` if the update is performed successfully, otherwise returns an error describing the database operation failure.

**Example:**
```rs
// Rename a session with ID "abc-123" to "My New Session"
storage.rename_session("abc-123", "My New Session").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sessions_table](sessions_table.md)
- [rename_session](rename_session_2.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
