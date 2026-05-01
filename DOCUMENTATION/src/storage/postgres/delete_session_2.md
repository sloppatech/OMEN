## delete_session

**Syntax:**
```rs
async fn delete_session(&self, session_id: &str) -> Result<(), DomainError>
```

**Description:**
Deletes a specific user session from the storage layer. This method wraps the underlying `Storage::delete_session` call and converts any storage errors into fatal domain errors.

**Parameters:**
- `session_id` — The unique identifier of the session to be deleted.

**Returns:**
A `Result` indicating success or failure; returns `Ok(())` if the session was successfully deleted, or a `DomainError::Fatal` containing the error message if deletion fails.

**Example:**
```rs
// Usage within an async context
let storage = MyStorage::new();
storage.delete_session("user-session-123").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [delete_session](delete_session.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
