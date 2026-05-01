## set_meta

**Syntax:**
```rs
pub async fn set_meta(&self, key: &str, value: &str) -> anyhow::Result<()>
```

**Description:**
Stores or updates a metadata entry in the SQLite graph store. The operation inserts a new record for the given key if it does not exist, or updates the existing `value` and `updated_ms` timestamp if the key is already present.

**Parameters:**
- `key` — A string reference representing the unique identifier of the metadata entry.
- `value` — A string reference containing the data to be stored for the given key.

**Returns:**
An `anyhow::Result<()>` indicating success or failure of the database operation.

**Example:**
```rs
// Store a new metadata entry
graph_store.set_meta("version", "1.0.5").await?;

// Update an existing metadata entry (timestamp is refreshed automatically)
graph_store.set_meta("version", "2.0.0").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [init](init.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
