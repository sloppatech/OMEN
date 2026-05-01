## MemoryConfig

**Syntax:**
```rs
pub struct MemoryConfig {
    pub enabled: bool,
    pub embed_to_vectordb: bool,
    pub vectordb_collection: String,
    pub vectordb_top_k: usize,
    pub max_context_items: usize,
}
```

**Description:**
Defines the configuration parameters for memory management and vector database integration. It controls whether features are active, specifies target collections, and sets limits for context retention.

**Parameters:**
- `enabled` — Flags whether the memory system is currently active or inactive.
- `embed_to_vectordb` — Determines if content should be embedded and stored within the vector database.
- `vectordb_collection` — The name of the specific collection in the vector database to use for storage.
- `vectordb_top_k` — The maximum number of top results to retrieve from the vector database during queries.
- `max_context_items` — The upper limit on the number of items allowed within the processing context window.

**Returns:**
None (This is a data structure definition).

**Example:**
```rs
// Minimal usage example initializing MemoryConfig
let config = MemoryConfig {
    enabled: true,
    embed_to_vectordb: false,
    vectordb_collection: String::from("default"),
    vectordb_top_k: 5,
    max_context_items: 1024,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
<!-- OMEN:SEE_ALSO:END -->
