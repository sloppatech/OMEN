## get_file_cache_key

**Syntax:**
```rs
async fn get_file_cache_key(&self, file_path: &str) -> anyhow::Result<Option<String>>
```

**Description:**
Retrieves the cache key associated with a specific file path from the `graph_files` table in the PostgreSQL database. Returns an empty result if no matching record is found for the given path.

**Parameters:**
- `file_path` — The string representation of the file path to look up in the database.

**Returns:**
An `anyhow::Result<Option<String>>`. On success, it yields `Some(String)` containing the cache key if found, or `None` if the path does not exist. The result is an error if the database query fails.

**Example:**
```rs
let cache_key = graph_store.get_file_cache_key("/data/example.bin").await?;
match cache_key {
    Some(key) => println!("Cache key found: {}", key),
    None => println!("File not in cache"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tbl](tbl.md)
- [PostgresGraphStore](PostgresGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
