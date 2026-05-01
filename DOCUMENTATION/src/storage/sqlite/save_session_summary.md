## save_session_summary

**Syntax:**
```rs
async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<(), DomainError>
```

**Description:**
Updates the summary text and timestamp for a specific session in the SQLite database. This operation executes on a blocking thread to prevent UI freezing during I/O.

**Parameters:**
- `session_id` — The unique identifier of the session to update.
- `summary` — The new summary text to store for the session.

**Returns:**
A `Result<(), DomainError>` indicating success or failure; returns a `Fatal` error if the operation fails due to database issues or panic.

**Example:**
```rs
// Update a session's summary
let result = storage.save_session_summary("sess_123", "Completed initial setup").await;
if let Err(e) = result {
    // Handle fatal domain error
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_session_summary](save_session_summary_2.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
