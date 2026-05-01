## list_sessions

**Syntax:**
```rs
async fn list_sessions(&self) -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>, DomainError>
```

**Description:**
Retrieves a vector of all active sessions from the storage layer. It aggregates session identifiers, user IDs, creation timestamps, and optional metadata into tuples wrapped in a `Result`. Errors encountered during retrieval are mapped to `DomainError::Fatal` with descriptive messages.

**Parameters:**
- None (invoked on an instance via `&self`).

**Returns:**
A `Result` containing:
- On success: A `Vec` of tuples where each element represents a session: `(session_id, user_id, created_at, optional_metadata)`.
- On failure: A `DomainError::Fatal` describing the storage retrieval issue.

**Example:**
```rs
// Retrieve and iterate over active sessions
match storage.list_sessions().await {
    Ok(sessions) => {
        for (id, user, time, meta) in sessions {
            println!("Session {} by {} at {}", id, user, time);
        }
    }
    Err(e) => eprintln!("Fatal error listing sessions: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [list_sessions](list_sessions.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
