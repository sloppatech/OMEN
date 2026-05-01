## save_session_summary

**Syntax:**
```rs
async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<(), DomainError>
```

**Description:**
Saves a textual summary for a specific user session by delegating to the underlying storage implementation and converting errors to fatal domain errors.

**Parameters:**
- `session_id` — The unique identifier of the session.
- `summary` — The textual content representing the session state or history.

**Returns:**
A `Result<(), DomainError>` indicating success or a fatal error if the operation fails.

**Example:**
```rs
// Minimal usage example
let result = session_manager.save_session_summary(&id, &content).await;
if let Err(e) = result {
    // Handle fatal domain error
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_session_summary](save_session_summary.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
