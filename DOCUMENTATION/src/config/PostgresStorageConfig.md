## PostgresStorageConfig

**Syntax:**
```rs
pub struct PostgresStorageConfig {
    pub url: Option<String>,
    pub schema: String,
    pub connect_timeout_ms: u64,
}
```

**Description:**
Configuration structure for connecting to a PostgreSQL storage backend. It defines the connection URL, target database schema, and network timeout parameters.

**Parameters:**
- `url` — The optional DSN (Data Source Name) string for the database; defaults to `None`.
- `schema` — The name of the database schema to use within PostgreSQL.
- `connect_timeout_ms` — Maximum time in milliseconds to wait for establishing a connection.

**Example:**
```rs
let config = PostgresStorageConfig {
    url: Some("postgres://user:pass@localhost/db".to_string()),
    schema: "public".to_string(),
    connect_timeout_ms: 5000,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
<!-- OMEN:SEE_ALSO:END -->
