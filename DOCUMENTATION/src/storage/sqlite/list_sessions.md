## list_sessions

**Syntax:**
```rs
async fn list_sessions(&self) -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>, DomainError>
```

**Description:**
Retrieves a list of all stored sessions from the SQLite database in reverse chronological order. The function executes synchronously on a background thread pool to avoid blocking the async runtime and handles various timestamp formats for robustness.

**Returns:**
A `Result` containing a vector of tuples, where each tuple represents a session with the following fields:
1.  `id`: The unique identifier string.
2.  `name`: The human-readable name of the session.
3.  `created_at`: The creation timestamp parsed as UTC.
4.  `model`: An optional string representing the associated model (if any).

**Example:**
```rs
let sessions = storage.list_sessions().await?;
for (id, name, date, model) in sessions {
    println!("Session {}: {} created at {}", id, name, date);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [list_sessions](list_sessions_2.md)
- [SqliteStorage](SqliteStorage.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
