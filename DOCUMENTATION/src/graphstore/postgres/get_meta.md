## get_meta

**Syntax:**
```rs
async fn get_meta(&self, key: &str) -> anyhow::Result<Option<String>>
```

**Description:**
Retrieves a metadata value associated with the specified key from the `graph_meta` table. Returns an error if the database query fails, or `None` if no row matches the key.

**Parameters:**
- `key` — The string identifier used to locate the specific metadata entry in the database.

**Returns:**
An `anyhow::Result<Option<String>>`. If successful, returns `Some(value)` containing the stored value, or `None` if the key does not exist.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tbl](tbl.md)
- [PostgresGraphStore](PostgresGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
