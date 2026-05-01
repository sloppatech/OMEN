## delete_session

**Syntax:**
```rs
async fn delete_session(&self, session_id: &str) -> anyhow::Result<()>
```

**Description:**
Asynchronously deletes all messages and the corresponding entry for a specific session from the SQLite database. The operation is executed on a background thread pool to avoid blocking the async runtime.

**Parameters:**
- `session_id` — The unique identifier of the session to be deleted.

**Returns:**
- `anyhow::Result<()>` — Returns an empty result on success, or an error if the database operations fail.

**Example:**
```rs
// Delete a specific session by its ID
db.delete_session("sess_12345").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [delete_session](delete_session.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
