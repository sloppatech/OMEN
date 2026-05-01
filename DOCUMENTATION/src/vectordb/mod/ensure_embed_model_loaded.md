## ensure_embed_model_loaded

**Syntax:**
```rs
async fn ensure_embed_model_loaded(&self)
```

**Description:**
Ensures that the configured embedding model is loaded in LM Studio, checking for an existing instance first to avoid redundant loading. It synchronizes the resolved model ID and sets a flag indicating successful initialization.

**Parameters:**
- `self` — The current instance of the vector database module.

**Returns:**
None (this function returns `()`).

**Example:**
```rs
// Minimal usage example within an async context
let db = VectorDb::new(config);
db.ensure_embed_model_loaded().await;
// Model is now guaranteed to be loaded or resolved
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [health_check](health_check.md)
<!-- OMEN:SEE_ALSO:END -->
