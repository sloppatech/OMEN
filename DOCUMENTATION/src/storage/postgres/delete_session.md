## delete_session

**Syntax:**
```rs
async fn delete_session(&self, session_id: &str) -> Result<()>
```

**Description:**
Asynchronously removes a specific user session by deleting its associated records from both the messages and sessions tables in the PostgreSQL database. This ensures data consistency by clearing related message history along with the session metadata.

**Parameters:**
- `session_id` — The unique identifier of the session to be deleted.

**Returns:**
A `Result<()>` indicating success (`Ok(())`) or a database error (e.g., connection failure, constraint violation).

**Example:**
```rs
// Usage in an async context
let result = storage.delete_session("user_12345").await;
if let Err(e) = result {
    eprintln!("Failed to delete session: {}", e);
} else {
    println!("Session deleted successfully.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [delete_session](delete_session_2.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
