## StorageConfig

**Syntax:**
```rs
pub struct StorageConfig {
    #[serde(default)]
    pub backend: StorageBackend,
    #[serde(default)]
    pub sqlite: SqliteStorageConfig,
    #[serde(default)]
    pub postgres: PostgresStorageConfig,
}
```

**Description:**
Represents the configuration for various storage backends, including SQLite and PostgreSQL. Each field allows default values to be applied if not explicitly specified during deserialization.

**Parameters:**
- `backend` — The primary storage backend type being used (`StorageBackend`).
- `sqlite` — Configuration specific to the SQLite storage implementation (`SqliteStorageConfig`).
- `postgres` — Configuration specific to the PostgreSQL storage implementation (`PostgresStorageConfig`).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StorageBackend](StorageBackend.md)
- [SqliteStorageConfig](SqliteStorageConfig.md)
- [PostgresStorageConfig](PostgresStorageConfig.md)
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
<!-- OMEN:SEE_ALSO:END -->
