## GraphStore

**Syntax:**
```rs
pub trait GraphStore: Send + Sync {
    async fn init(&self) -> anyhow::Result<()>;
    async fn set_meta(&self, key: &str, value: &str) -> anyhow::Result<()>;
    async fn get_meta(&self, key: &str) -> anyhow::Result<Option<String>>;
    async fn upsert_file(&self, node: FileNode) -> anyhow::Result<()>;
    async fn get_file_cache_key(&self, file_path: &str) -> anyhow::Result<Option<String>>;
    async fn replace_symbols(&self, file_path: &str, symbols: Vec<SymbolNode>) -> anyhow::Result<()>;
    async fn replace_edges(&self, src_file_path: &str, edges: Vec<Edge>) -> anyhow::Result<()>;
    async fn query_symbols_by_name(&self, name: &str, limit: usize) -> anyhow::Result<Vec<SymbolNode>>;
    async fn get_file_symbols(&self, file_path: &str) -> anyhow::Result<Vec<SymbolNode>>;
    async fn neighbors(&self, node: &NodeRef, limit: usize) -> anyhow::Result<Vec<(EdgeKind, NodeRef)>>;
    async fn impact_expand(
        &self, seeds: Vec<NodeRef>, max_depth: usize, 
        max_nodes: usize, neighbor_limit: usize
    ) -> anyhow::Result<Vec<ImpactNode>>;
}
```

**Description:**
Trait defining an asynchronous interface for graph storage and traversal operations. Provides methods for metadata management, symbol/file indexing, and deterministic bounded BFS expansion for impact analysis.

**Parameters:**
- `key` — metadata key string
- `value` — metadata value string
- `node` — FileNode or SymbolNode to store/query
- `file_path` — file path identifier
- `symbols` — Vec of SymbolNodes to replace/update
- `edges` — Vec of Edge objects for dependency tracking
- `name` — symbol name for search queries
- `limit` — maximum results limit (usize)
- `seeds` — starting nodes for BFS expansion
- `max_depth` — maximum traversal depth (clamped 0-6)
- `max_nodes` — max return nodes (clamped 1-5000)
- `neighbor_limit` — neighbor fetch cap per node (clamped 1-2000)

**Returns:**
Methods return `anyhow::Result<T>` where T varies by operation: metadata strings, stored counts, or result vectors for queries and expansions. The trait is Send + Sync for concurrent access.

**Example:**
```rs
// Initialize store and perform impact analysis
let store = MyGraphStore::new();
store.init().await?;

let impacted = store.impact_expand(
    vec![start_node],
    3,      // max_depth
    1000,   // max_nodes
    500     // neighbor_limit
).await?;

for node in impacted {
    println!("Depth {}: {:?}", node.depth, node.node);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [impact_expand](impact_expand.md)
<!-- OMEN:SEE_ALSO:END -->
