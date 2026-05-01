## neighbors

**Syntax:**
```rs
async fn neighbors(&self, node: &NodeRef, limit: usize) -> anyhow::Result<Vec<(EdgeKind, NodeRef)>>
```

**Description:**  
Retrieves neighboring nodes for a given graph entry by querying outgoing and incoming edges (treated as undirected), with the edge count per direction clamped between 1 and 500. Database operations run in a blocking task to avoid async runtime contention.

**Parameters:**
- `node` — Reference to the graph node whose neighbors are queried  
- `limit` — Maximum edges per direction (outgoing/incoming); internally clamped to [1, 500]  

**Returns:**  
A vector of `(EdgeKind, NodeRef)` pairs representing neighbors via outgoing or incoming edges within the clamped limit. Returns an error if database queries fail.

**Example:**
```rs
let neighbors = graph.neighbors(&node_ref, 10).await?;
for (kind, neighbor) in neighbors {
    println!("Neighbor: {:?} -> {:?}", kind, neighbor);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [SqliteGraphStore](SqliteGraphStore.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
