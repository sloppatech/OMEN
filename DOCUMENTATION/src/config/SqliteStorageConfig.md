## SqliteStorageConfig

**Syntax:**
```rs
pub struct SqliteStorageConfig {
    #[serde(default)]
    pub path: Option<String>,
}
```

**Description:**
Configuration structure for SQLite storage settings. Holds optional database file path for persistent storage.

**Fields:**
- `path` — Optional path to the SQLite database file; defaults to None when not specified

**Example:**
```rs
// Create a default config without specifying a path
let config = SqliteStorageConfig::default();

// Or create with explicit path
let config = SqliteStorageConfig {
    path: Some("/data/storage.db".to_string()),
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
