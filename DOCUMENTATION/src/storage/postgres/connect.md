## connect

**Syntax:**
```rs
pub async fn connect(url: &str, schema: &str, connect_timeout_ms: u64) -> Result<Self>
```

**Description:**
Establishes an asynchronous connection to a PostgreSQL database with a specified schema and timeout. Validates the schema identifier before attempting to connect and spawns a background task to monitor the connection lifecycle.

**Parameters:**
- `url` — The full connection string for the PostgreSQL server.
- `schema` — The target database schema name; must be a valid identifier.
- `connect_timeout_ms` — Maximum time in milliseconds allowed to establish the initial TCP/TLS handshake before timing out.

**Returns:**
A `Result<Self>` containing an initialized `PgStorage` instance on success, or an error if validation fails or the connection times out.

**Example:**
```rs
let storage = PgStorage::connect(
    "postgres://user:pass@localhost/db",
    "public",
    5000
).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [init](init.md)
- [validate_ident](validate_ident.md)
- [PostgresStorage](PostgresStorage.md)
- [sessions_table](sessions_table.md)
- [messages_table](messages_table.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
- [load_session_history](load_session_history.md)
<!-- OMEN:SEE_ALSO:END -->
