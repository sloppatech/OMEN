## set_meta

**Syntax:**
```rs
async fn set_meta(&self, key: &str, value: &str) -> anyhow::Result<()>
```

**Description:**
Stores or updates a metadata entry in the `graph_meta` table using an UPSERT operation. If the provided `key` exists, it updates the corresponding `value` and refreshes the `updated_ms` timestamp; otherwise, it inserts a new row.

**Parameters:**
- `key` — The unique identifier string for the metadata entry.
- `value` — The string value to associate with the given key.

**Returns:**
Result indicating success or failure of the database operation.

**Example:**
```rs
// Usage within an async context
graph_store.set_meta("version", "1.0").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tbl](tbl.md)
- [PostgresGraphStore](PostgresGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [init](init.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
