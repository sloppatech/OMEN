## SearchResult

**Syntax:**
```rs
struct SearchResult {
    #[serde(default)]
    score: Option<f32>,
    #[serde(default)]
    payload: Option<Payload>,
}
```

**Description:**  
Encapsulates search results with an optional relevance score and associated payload data. Both fields default to `None` during deserialization if omitted due to serde attributes.

**Example:**
```rs
let result = SearchResult {
    score: Some(0.95),
    payload: Some(MyPayload::new()),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Payload](Payload.md)
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
<!-- OMEN:SEE_ALSO:END -->
