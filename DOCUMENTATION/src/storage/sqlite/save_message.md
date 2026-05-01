## save_message

**Syntax:**
```rs
async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError>
```

**Description:**
Asynchronously persists a message to the SQLite database within a background blocking task. It serializes optional tool call data and records the current UTC timestamp before inserting the record.

**Parameters:**
- `session_id` — The unique identifier for the conversation session.
- `msg` — The `Message` object containing role, content, tool calls, and metadata to be stored.

**Returns:**
An empty result on success, or a `DomainError::Fatal` if the database operation fails or if the background task panics.

**Example:**
```rs
// Assuming 'storage' is an instance of the SQLite storage manager
let message = Message {
    role: Role::User,
    content: "Hello".to_string(),
    ..Default::default()
};

if let Err(e) = storage.save_message("sess_123", &message).await {
    eprintln!("Failed to save message: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [save_message](save_message_2.md)
- [SqliteStorage](SqliteStorage.md)
- [new](new.md)
- [create_session](create_session.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
- [load_session_summary](load_session_summary.md)
- [save_session_summary](save_session_summary.md)
<!-- OMEN:SEE_ALSO:END -->
