## GenericHit

**Syntax:**
```rs
pub struct GenericHit {
    pub score: f32,
    pub text: String,
    pub payload: serde_json::Value,
}
```

**Description:**  
Represents a vector database search result containing similarity score, matched text content, and optional metadata.

**Example:**
```rs
let hit = GenericHit {
    score: 0.95,
    text: "example document".to_string(),
    payload: serde_json::json!({"id": 123}),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [health_check](health_check.md)
<!-- OMEN:SEE_ALSO:END -->
