## MemoryHit

**Syntax:**
```rs
pub struct MemoryHit {
    pub score: f32,
    pub text: String,
    pub role: Option<String>,
    pub session_id: Option<String>,
}
```

**Description:**
Represents a single result returned from a vector database search operation. Includes relevance metrics and optional context metadata for filtering or attribution.

**Example:**
```rs
let hit = MemoryHit {
    score: 0.95,
    text: "Helpful response".to_string(),
    role: Some("assistant"),
    session_id: None
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [health_check](health_check.md)
<!-- OMEN:SEE_ALSO:END -->
