## load_session_summary

**Syntax:**
```rs
async fn load_session_summary(&self, session_id: &str) -> anyhow::Result<Option<String>>
```

**Description:**
Asynchronously retrieves the summary text for a specific session from the SQLite database. The operation executes on a blocking thread to prevent UI freezing and returns an optional string wrapped in a result type to handle potential I/O errors.

**Parameters:**
- `session_id` — The unique identifier of the session to retrieve the summary for.

**Returns:**
- A `Result` containing `Some(summary)` if found, or `None` if no matching session exists; returns an error if the database query fails.

**Example:**
```rs
// Minimal usage example
let conn = SqliteStorage::new(&db_path).await?;
if let Ok(Some(summary)) = conn.load_session_summary("sess_123").await {
    println!("Session summary: {}", summary);
} else if let Err(e) = conn.load_session_summary("sess_123").await {
    eprintln!("Failed to load session: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_session_summary](load_session_summary.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
