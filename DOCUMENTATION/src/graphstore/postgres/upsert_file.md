## upsert_file

**Syntax:**
```rs
async fn upsert_file(&self, node: FileNode) -> anyhow::Result<()>
```

**Description:**
Performs an UPSERT operation on the `graph_files` PostgreSQL table, inserting a new file entry or updating existing metadata based on the path.

**Parameters:**
- `node` — The `FileNode` struct containing the file path, language, cache key, and modification time.

**Returns:**
Returns `Ok(())` upon successful database write, or an error if the connection fails or constraints are violated.

**Example:**
```rs
// Upsert file metadata into the graph store
graph_store.upsert_file(file_node).await?;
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
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
