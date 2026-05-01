## save_session_summary

**Syntax:**
```rs
async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<()>
```

**Description:**
Updates the `summary` and `summary_updated_at` fields for a specific session record in the PostgreSQL database. The method executes an asynchronous update operation within the configured table.

**Parameters:**
- `session_id` — The unique identifier of the session to be updated.
- `summary` — The new summary text to store for the session.

**Returns:**
Description of the return value (functions only).
- Result<()> — Indicates success if the update completes, or an error if the database operation fails.

**Example:**
```rs
// minimal usage example
let result = db_client.save_session_summary("sess_123", "User completed checkout").await;
if let Err(e) = result {
    log_error(&e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sessions_table](sessions_table.md)
- [save_session_summary](save_session_summary_2.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
