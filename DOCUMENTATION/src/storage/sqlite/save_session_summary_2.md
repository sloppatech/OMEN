## save_session_summary

**Syntax:**
```rs
async fn save_session_summary(&self, session_id: &str, summary: &str) -> anyhow::Result<()>
```

**Description:**
Updates the summary text and timestamp for a specific session in the SQLite database. The operation executes within a blocking task to prevent UI freezing during I/O operations.

**Parameters:**
- `session_id` — Unique identifier of the session record to update.
- `summary` — New summary string content to store.

**Returns:**
Result indicating success or failure of the database update operation.

**Example:**
```rs
// Minimal usage example
let result = db.save_session_summary("sess_123", "Completed setup").await?;
if result.is_ok() { println!("Summary saved."); }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_session_summary](save_session_summary.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
