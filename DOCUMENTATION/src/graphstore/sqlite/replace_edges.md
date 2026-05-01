## replace_edges

**Syntax:**
```rs
async fn replace_edges(&self, src_file_path: &str, edges: Vec<Edge>) -> anyhow::Result<()>
```

**Description:**
Replaces all graph edge records associated with a specific source file path by first deleting existing entries and then inserting the provided new edges. This operation is executed within a database transaction on a blocking thread to ensure atomicity while avoiding blocking the async runtime.

**Parameters:**
- `src_file_path` — The absolute or relative path of the source file whose edges are being replaced.
- `edges` — A vector of `Edge` structs containing the new edge definitions (source node, destination node, and kind) to insert into the database.

**Returns:**
A result indicating success (`Ok(())`) or failure if a database error occurs during deletion, insertion, or transaction commit.

**Example:**
```rs
// Replaces all edges for "main.rs" with two new dependency relationships.
let new_edges = vec![
    Edge { src: Node::file("lib", 10), dst: Node::file("utils", 5), kind: Kind::Use },
    Edge { src: Node::file("lib", 20), dst: Node::type_def("Config"), kind: Kind::Implements },
];
graph_store.replace_edges("src/main.rs", new_edges).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [node_to_cols](node_to_cols.md)
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [cols_to_node](cols_to_node.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
