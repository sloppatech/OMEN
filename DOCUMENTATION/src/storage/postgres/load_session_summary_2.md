## load_session_summary

**Syntax:**
```rs
async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>, DomainError>
```

**Description:**
Retrieves the summary string for a specific session identified by `session_id`. It wraps the underlying storage operation and converts any storage errors into fatal domain errors.

**Parameters:**
- `session_id` — The unique identifier of the session to retrieve.

**Returns:**
An `Option<String>` containing the session summary if found, or `None` if no such session exists. Errors are returned as a `DomainError::Fatal`.

**Example:**
```rs
let result = storage.load_session_summary("sess_12345").await;
match result {
    Ok(Some(summary)) => println!("Session summary: {}", summary),
    Ok(None) => println!("No session found"),
    Err(e) => panic!("Fatal error loading session: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_session_summary](load_session_summary.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
