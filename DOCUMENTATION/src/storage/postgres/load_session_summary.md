## load_session_summary

**Syntax:**
```rs
async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>>
```

**Description:**
Asynchronously retrieves the summary text for a specific session from the database. Returns `None` if no matching session is found or an error occurs during retrieval.

**Parameters:**
- `session_id` — The unique identifier of the session to query.

**Returns:**
A `Result` containing an optional `String`. If successful, it returns `Some(summary)` for existing sessions or `None` if the session ID does not exist; otherwise, it propagates a database error.

**Example:**
```rs
// Assuming `db` is a configured Postgres client and `session_id` is available:
let summary_opt = db.load_session_summary("sess_123").await?;
if let Some(summary) = summary_opt {
    println!("Session summary: {}", summary);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sessions_table](sessions_table.md)
- [load_session_summary](load_session_summary_2.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
