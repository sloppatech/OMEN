## rename_session

**Syntax:**
```rs
async fn rename_session(&self, session_id: &str, name: &str) -> anyhow::Result<()>
```

**Description:**
Asynchronously renames an existing session in the SQLite database by executing a blocking update operation. It returns an error if the specified session ID is not found or if the database transaction fails.

**Parameters:**
- `session_id` — The unique identifier of the session to be renamed.
- `name` — The new name to assign to the session.

**Returns:**
Indicates success with `Ok(())`, or an error via `anyhow::Result<()>` if the update fails.

**Example:**
```rs
// Renames a session with ID "sess_123" to "New Session Name"
let result = session_manager.rename_session("sess_123", "New Session Name").await;
if let Err(e) = result {
    eprintln!("Failed to rename session: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [rename_session](rename_session.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
