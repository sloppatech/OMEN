## new

**Syntax:**
```rs
pub fn new(cfg: VectorDbConfig, llm: OpenAiCompatClient) -> Self
```

**Description:**
Constructs and initializes a new `VectorDb` instance with the provided configuration and language model client. It also sets up an HTTP client and internal synchronization primitives for embedding management.

**Parameters:**
- `cfg` — The vector database configuration settings (`VectorDbConfig`).
- `llm` — The LLM client instance for interacting with the OpenAI-compatible backend (`OpenAiCompatClient`).

**Returns:**
A fully initialized `Self` (i.e., `VectorDb`) ready for use.

**Example:**
```rs
let config = VectorDbConfig::default();
let llm_client = OpenAiCompatClient::new("http://localhost:1234");
let db = VectorDb::new(config, llm_client);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [health_check](health_check.md)
<!-- OMEN:SEE_ALSO:END -->
