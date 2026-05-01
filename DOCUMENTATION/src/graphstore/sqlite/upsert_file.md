## upsert_file

**Syntax:**
```rs
async fn upsert_file(&self, node: FileNode) -> anyhow::Result<()>
```

**Description:**
Inserts a new file record into the `graph_files` table or updates an existing one if a conflict occurs on the `path` column. This operation is executed asynchronously using a blocking task to prevent SQLite locking issues within Tokio.

**Parameters:**
- `node` — The `FileNode` struct containing the file's `path`, `lang`, `cache_key`, and `modified_ms`.

**Returns:**
An error result if the database operation fails; otherwise, returns `Ok(())` upon successful insertion or update.

**Example:**
```rs
let node = FileNode {
    path: "/src/main.rs".to_string(),
    lang: "rust",
    cache_key: "abc123",
    modified_ms: 1700000000,
};

graph_store.upsert_file(node).await?;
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
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
