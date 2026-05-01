## PostgresStorage

**Syntax:**
```rs
pub struct PostgresStorage {
    client: Arc<Client>,
    schema: String,
}
```

**Description:**
Represents a storage backend implementation for PostgreSQL, encapsulating the database connection and schema configuration. It provides thread-safe access to the specified schema within the target database.

**Example:**
```rs
let storage = PostgresStorage::new(client, "public".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
<!-- OMEN:SEE_ALSO:END -->
