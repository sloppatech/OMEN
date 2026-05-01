## StorageBackend

**Syntax:**
```rs
pub enum StorageBackend {
    Sqlite,
    Postgres,
}
```

**Description:**
Represents the available storage backends for data persistence configuration. This enumeration allows selecting between SQLite and PostgreSQL as the database backend.

**Parameters:**
Not applicable (enum type).

**Returns:**
Not applicable (enum type).

**Example:**
```rs
// Using StorageBackend in configuration
let config = Config {
    storage_backend: StorageBackend::Sqlite,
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
