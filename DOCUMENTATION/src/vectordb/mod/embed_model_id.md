## embed_model_id

**Syntax:**
```rs
pub fn embed_model_id(&self) -> String
```

**Description:**
Returns the identifier string for the currently resolved embedding model. If a specific model has been dynamically resolved, it returns that; otherwise, it falls back to the default model defined in the configuration.

**Parameters:**
None

**Example:**
```rs
let model_id = vector_db.embed_model_id();
println!("Using model: {}", model_id);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [health_check](health_check.md)
<!-- OMEN:SEE_ALSO:END -->
