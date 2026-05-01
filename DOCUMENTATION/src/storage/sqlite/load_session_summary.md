## load_session_summary

**Syntax:**
```rs
async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>, DomainError>
```

**Description:**
Asynchronously retrieves the stored summary for a specific session from the SQLite database. The query is executed on a blocking thread pool to prevent UI freezing, returning `None` if no matching session exists.

**Parameters:**
- `session_id` — The unique identifier of the session to retrieve.

**Returns:**
A `Result` containing:
- `Some(String)` — The summary text if the session is found.
- `None` — If no session matches the provided ID.
- `DomainError::Fatal` — If a database or execution error occurs.

**Example:**
```rs
// Retrieve and print the summary for a known session
match load_session_summary("sess_12345").await {
    Ok(Some(summary)) => println!("Summary: {}", summary),
    Ok(None) => println!("Session not found."),
    Err(e) => eprintln!("Fatal error: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_session_summary](load_session_summary_2.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
