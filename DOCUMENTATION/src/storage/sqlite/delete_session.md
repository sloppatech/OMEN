## delete_session

**Syntax:**
```rs
async fn delete_session(&self, session_id: &str) -> Result<(), DomainError>
```

**Description:**
Removes all messages associated with a specific session and then deletes the session record itself from the SQLite database. This operation executes asynchronously on a blocking thread pool to prevent UI or server starvation.

**Parameters:**
- `session_id` — The unique identifier of the session to be deleted.

**Returns:**
- `Ok(())` — Indicates the deletion was successful.
- `Err(DomainError)` — Indicates a failure occurred, such as database connection issues or invalid data, wrapped in a `Fatal` error type if the operation crashes unexpectedly.

**Example:**
```rs
// Delete session with ID "sess_12345"
match db.delete_session("sess_12345").await {
    Ok(()) => println!("Session and messages deleted successfully."),
    Err(e) => eprintln!("Failed to delete session: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [delete_session](delete_session_2.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
