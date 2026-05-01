## DocsConfig

**Syntax:**
```rs
pub struct DocsConfig {
    pub embed_to_vectordb: bool,
    pub vectordb_collection: String,
    pub vectordb_top_k: usize,
    pub chunk_chars: usize,
    pub min_embed_length: usize,
}
```

**Description:**
Configuration struct defining parameters for document embedding and vector database storage. It controls chunking size, collection names, search depth, and filtering thresholds for item embedding into Qdrant.

**Parameters:**
- `embed_to_vectordb` — Flag indicating whether documents should be embedded and stored in the vector database.
- `vectordb_collection` — Name of the target collection within the vector database (e.g., Qdrant).
- `vectordb_top_k` — Number of top similar results to retrieve during vector search queries.
- `chunk_chars` — Maximum number of characters allowed per text chunk before splitting.
- `min_embed_length` — Minimum total character count required for an item to be considered for embedding; items below this are stored locally only.

**Example:**
```rs
let config = DocsConfig {
    embed_to_vectordb: true,
    vectordb_collection: "docs_main".to_string(),
    vectordb_top_k: 5,
    chunk_chars: 1024,
    min_embed_length: 500,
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
