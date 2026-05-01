## init

**Syntax:**
```rs
async fn init(&self) -> Result<()>
```

**Description:**
Initializes the PostgreSQL database schema by creating necessary tables and indexes for session management, message history, memory items, documentation storage, and SCP artifacts.

**Returns:**
Returns an error if any SQL execution fails during initialization; otherwise returns success (`Ok(())`).

**Example:**
```rs
// Initialize storage schema before performing operations
storage.init().await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
<!-- OMEN:SEE_ALSO:END -->
