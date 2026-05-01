## pg_connect

**Syntax:**
```rs
pub(crate) async fn pg_connect(config: &Config) -> Result<(tokio_postgres::Client, String)>
```

**Description:**
Establishes an asynchronous connection to a PostgreSQL database using the provided configuration, returning both a client handle and the target schema name. It enforces a strict timeout on the connection attempt and spawns a background task to monitor the connection lifecycle.

**Parameters:**
- `config` — A reference to a `Config` struct containing the required database URL, schema name, and connection timeout settings.

**Returns:**
A `Result` tuple containing:
1.  `tokio_postgres::Client`: The active client instance for executing queries.
2.  `String`: The database schema name extracted from the configuration.

**Example:**
```rs
// Usage within an async context
let (client, schema_name) = pg_connect(&config).await?;
println!("Connected to schema: {}", schema_name);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
- [ReadTracker](ReadTracker.md)
<!-- OMEN:SEE_ALSO:END -->
