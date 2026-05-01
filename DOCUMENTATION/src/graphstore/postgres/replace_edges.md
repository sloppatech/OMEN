## replace_edges

**Syntax:**
```rs
async fn replace_edges(&self, src_file_path: &str, edges: Vec<Edge>) -> anyhow::Result<()>
```

**Description:**
Atomically clears all edge records associated with a specific source file and inserts the provided list of new edges. This operation ensures that the `graph_edges` table reflects only the current state of edges for the given file path.

**Parameters:**
- `src_file_path` — The path to the source file; existing edges linked to this path are deleted before insertion.
- `edges` — A vector of `Edge` structs containing the new relationship data to be inserted into the store.

**Returns:**
Description of the return value (functions only).
An `anyhow::Result<()>` indicating success or failure, propagating any database execution errors encountered during deletion or insertion.

**Example:**
```rs
// Minimal usage example
let edges = vec![Edge { src: src_node, dst: dst_node, kind: Kind::Call }];
graph_store.replace_edges("/path/to/file.rs", edges).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tbl](tbl.md)
- [node_to_cols](node_to_cols.md)
- [PostgresGraphStore](PostgresGraphStore.md)
- [new](new.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
