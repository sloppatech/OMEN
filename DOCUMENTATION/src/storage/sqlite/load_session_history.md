## load_session_history

**Syntax:**
```rs
async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError>
```

**Description:**
Retrieves the complete message history for a specific chat session from the SQLite database. The function executes the query within a blocking task to prevent UI thread starvation and deserializes any JSON-encoded tool calls into their struct representations.

**Parameters:**
- `session_id` — A string slice identifying the unique chat session whose history is required.

**Returns:**
A `Result` containing:
- On success: A vector of `Message` objects ordered by timestamp (ascending).
- On failure: A `DomainError::Fatal` wrapping any database or deserialization errors encountered during retrieval.

**Example:**
```rs
// Retrieve messages for a specific session, handling potential fatal errors
match chat_db.load_session_history("session_123").await {
    Ok(messages) => println!("Loaded {} messages", messages.len()),
    Err(err) => eprintln!("Failed to load history: {}", err),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [load_session_history](load_session_history_2.md)
- [SqliteStorage](SqliteStorage.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
