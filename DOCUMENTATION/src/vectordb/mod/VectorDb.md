## VectorDb

**Syntax:**
```rs
pub struct VectorDb {
    cfg: VectorDbConfig,
    llm: OpenAiCompatClient,
    http: reqwest::Client,
    embed_loaded: Arc<AtomicBool>,
    resolved_embed_model: Arc<Mutex<Option<String>>>,
}
```

**Description:**
Represents the core database handler responsible for managing vector operations via an LLM client and HTTP interface. It maintains configuration, connection states, and thread-safe flags to track embedding model initialization status.

**Parameters:**
- None (Constructor is not defined in this snippet; usage requires instantiation).

**Returns:**
N/A (This is a struct definition).

**Example:**
```rs
// Minimal instantiation example assuming factory functions exist
let db = VectorDb {
    cfg: config,
    llm: client,
    http: reqwest_client,
    embed_loaded: Arc::new(AtomicBool::new(false)),
    resolved_embed_model: Arc::new(Mutex::new(None)),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [health_check](health_check.md)
<!-- OMEN:SEE_ALSO:END -->
