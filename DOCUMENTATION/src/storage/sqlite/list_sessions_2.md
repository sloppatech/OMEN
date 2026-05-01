## list_sessions

**Syntax:**
```rs
async fn list_sessions(&self) -> anyhow::Result<Vec<(String, String, DateTime<Utc>, Option<String>)>>
```

**Description:**
Retrieves a complete list of all stored sessions from the SQLite database and returns them ordered by creation time descending.

**Returns:**
A vector containing tuples of session ID, name, creation timestamp (UTC), and model identifier, wrapped in an `anyhow::Result`.

**Example:**
```rs
let sessions = storage.list_sessions().await?;
for (id, _, created_at, _) in sessions {
    println!("Session {} created at {}", id, created_at);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [list_sessions](list_sessions.md)
- [SqliteStorage](SqliteStorage.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
