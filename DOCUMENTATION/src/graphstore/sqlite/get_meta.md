## get_meta

**Syntax:**
```rs
async fn get_meta(&self, key: &str) -> anyhow::Result<Option<String>>
```

**Description:**
Retrieves a metadata string value associated with the specified key from the SQLite database. The query is executed synchronously within a blocking thread to prevent UI or async runtime blocking while accessing the connection lock.

**Parameters:**
- `key` — The unique identifier (string) used to look up the corresponding metadata entry in the `graph_meta` table.

**Returns:**
An `anyhow::Result` containing an `Option<String>`. Returns `Some(value)` if a matching row exists, or `None` if no key is found. Returns an error if the database query fails.

**Example:**
```rs
// Retrieve metadata for "version"
let meta: Option<String> = graph_store.get_meta("version").await?;
if let Some(v) = meta {
    println!("Version: {}", v);
} else {
    println!("No version metadata found.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
