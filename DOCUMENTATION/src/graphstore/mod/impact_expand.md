## impact_expand

**Syntax:**
```rs
async fn impact_expand(
    &self,
    seeds: Vec<NodeRef>,
    max_depth: usize,
    max_nodes: usize,
    neighbor_limit: usize,
) -> anyhow::Result<Vec<ImpactNode>>
```

**Description:**
Performs a breadth-first search starting from the provided seed nodes to collect related graph entities. It expands up to a specified depth and node limit, returning a list of impact nodes with their traversal paths.

**Parameters:**
- `seeds` — The initial set of `NodeRef` values to start the expansion from.
- `max_depth` — The maximum number of hops (edges) allowed from any seed node; clamped between 0 and 6.
- `max_nodes` — The hard cap on the total number of nodes returned; clamped between 1 and 5000.
- `neighbor_limit` — The maximum number of neighbors to explore per node during expansion; clamped between 1 and 2000.

**Returns:**
A vector of `ImpactNode` structs containing the discovered nodes, their depth relative to seeds, and a reconstructed path (reason path) tracing how each node was reached from a seed.

**Example:**
```rs
let results = graphstore.impact_expand(
    vec![seed_node_1], 
    3,      // max_depth
    500,    // max_nodes
    100     // neighbor_limit
).await?;
println!("Found {} impact nodes", results.len());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GraphStore](GraphStore.md)
<!-- OMEN:SEE_ALSO:END -->
