## rename_session

**Syntax:**
```rs
async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError>
```

**Description:**
Asynchronously renames an existing session to a new identifier within the storage backend. It wraps the underlying `Storage::rename_session` call and converts any resulting errors into a fatal `DomainError`.

**Parameters:**
- `session_id` — The unique identifier of the session to be renamed.
- `name` — The new name or identifier to assign to the session.

**Returns:**
An empty result (`Result<(), ...>`) indicating success, or a `Fatal` domain error if the operation fails (e.g., session not found).

**Example:**
```rs
let status = storage.rename_session("sess_123", "new_session_name").await;
match status {
    Ok(_) => println!("Session renamed successfully."),
    Err(e) => eprintln!("Fatal error: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [rename_session](rename_session.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
