## SearchResultGeneric

**Syntax:**
```rs
struct SearchResultGeneric {
    #[serde(default)]
    score: Option<f32>,
    #[serde(default)]
    payload: Option<serde_json::Value>,
}
```

**Description:**
Represents a generic vector search result containing an optional similarity score and optional JSON-serializable metadata.

**Example:**
```rs
let result = SearchResultGeneric {
    score: Some(0.92),
    payload: Some(json!({"author": "Alice"})),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
<!-- OMEN:SEE_ALSO:END -->
