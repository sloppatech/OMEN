## init

**Syntax:**
```rs
async fn init(&self) -> anyhow::Result<()>
```

**Description:**
Initializes the SQLite database schema by creating all required tables (`graph_meta`, `graph_files`, `graph_symbols`, `graph_edges`) and their associated indexes. This method executes the setup logic on a blocking thread to ensure non-blocking performance for the async runtime.

**Parameters:**
- None (instance method)

**Returns:**
`Ok(())` if schema initialization succeeds, or an `anyhow::Error` if database operations fail.

**Example:**
```rs
let store = GraphStore::new(db_path).await?;
store.init().await?; // Creates tables and indexes on first use
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
