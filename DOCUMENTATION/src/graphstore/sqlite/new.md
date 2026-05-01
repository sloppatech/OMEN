## new

**Syntax:**
```rs
pub fn new(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self>
```

**Description:**
Creates a new instance of the graph store by opening a connection to a SQLite database at the specified file path. Returns an error if the connection cannot be established or the path is invalid.

**Parameters:**
- `path` — A reference to the file system path where the SQLite database file should be opened or created.

**Returns:**
An `anyhow::Result` containing the new graph store instance on success, or an error description if initialization fails.

**Example:**
```rs
let store = GraphStore::new("./data/graph.db")?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
