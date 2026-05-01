## messages_table

**Syntax:**
```rs
fn messages_table(&self) -> String;
```

**Description:**
Returns the fully qualified name of the PostgreSQL table used for storing messages. The result combines the configured schema name with the literal table suffix "messages".

**Parameters:**
- None

**Returns:**
A `String` containing the formatted table identifier in the form `{schema}.messages`.

**Example:**
```rs
// Assuming self.schema is set to "public":
let table_name = instance.messages_table(); 
// Result: "public.messages"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [sessions_table](sessions_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
- [list_sessions](list_sessions.md)
<!-- OMEN:SEE_ALSO:END -->
