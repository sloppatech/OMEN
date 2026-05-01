## sessions_table

**Syntax:**
```rs
fn sessions_table(&self) -> String
```

**Description:**
Returns the fully qualified name of the PostgreSQL sessions table based on the configured schema.

**Returns:**
A formatted string containing the table identifier (e.g., `public.sessions`).

**Example:**
```rs
let table_name = storage.sessions_table();
// result: "my_schema.sessions"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
<!-- OMEN:SEE_ALSO:END -->
