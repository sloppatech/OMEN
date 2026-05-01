## get_file_cache_key

**Syntax:**
```rs
async fn get_file_cache_key(&self, file_path: &str) -> anyhow::Result<Option<String>>
```

**Description:**
Retrieves the cache key associated with a specific file path from the SQLite graph store. The function executes this query on a background thread to prevent blocking the async runtime.

**Parameters:**
- `file_path` — The string path of the file for which to retrieve the cache key.

**Returns:**
An `Ok` result containing an optional string with the cache key if found, or `None` if no matching file exists; returns an error if the database operation fails.

**Example:**
```rs
let key = store.get_file_cache_key("/path/to/file.txt").await?;
if let Some(cache_id) = key {
    println!("Cache ID: {}", cache_id);
} else {
    println!("File not found in cache.");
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
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
