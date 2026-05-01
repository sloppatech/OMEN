## VectorDbConfig

**Syntax:**
```rs
pub struct VectorDbConfig {
    pub enabled: bool,
    pub qdrant_url: String,
    pub collection: String,
    pub embedding_model: String,
    pub embedding_context_length: usize,
    pub top_k: usize,
    pub query_timeout_ms: u64,
    pub min_upsert_length: usize,
}
```

**Description:**
Configuration struct for the vector database connection and search parameters. It defines connection details, model settings, and operational limits for embedding queries.

**Parameters:**
- `enabled` — Flag indicating whether the vector database feature is active.
- `qdrant_url` — The network address of the Qdrant vector database instance.
- `collection` — The name of the specific collection to query within the database.
- `embedding_model` — Identifier for the model used to generate embeddings.
- `embedding_context_length` — Maximum context length passed to LM Studio for the embedding model (default 2048).
- `top_k` — Number of top similar results returned by a search query.
- `query_timeout_ms` — Timeout duration in milliseconds for database queries.
- `min_upsert_length` — Minimum document length required before upserting data to the vector store.

**Returns:**
N/A (Struct definition only).

**Example:**
```rs
// Minimal usage example initializing config with defaults
let config = VectorDbConfig {
    enabled: true,
    qdrant_url: "http://localhost:6333".to_string(),
    collection: "docs".to_string(),
    embedding_model: "all-MiniLM-L6-v2".to_string(),
    ..Default::default() // Uses serde defaults for context_length and min_upsert_length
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
