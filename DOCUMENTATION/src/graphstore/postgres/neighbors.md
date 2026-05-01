## neighbors

**Syntax:**
```rs
async fn neighbors(&self, node: &NodeRef, limit: usize) -> anyhow::Result<Vec<(EdgeKind, NodeRef)>>
```

**Description:**
Retrieves connected nodes from the graph store by querying both outgoing and incoming edges in the PostgreSQL database. The requested limit is automatically clamped to a maximum of 500 results per direction before execution.

**Parameters:**
- `node` — Reference to the node for which neighbors are being sought.
- `limit` — Maximum number of connections to retrieve, validated between 1 and 500.

**Returns:**
Result containing a vector of tuples pairing edge kinds with neighboring node references (`File` or `Symbol`).

**Example:**
```rs
let neighbors = store.neighbors(&target_node, 10).await?;
for (kind, neighbor) in neighbors { /* process */ }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [tbl](tbl.md)
- [node_to_cols](node_to_cols.md)
- [PostgresGraphStore](PostgresGraphStore.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
