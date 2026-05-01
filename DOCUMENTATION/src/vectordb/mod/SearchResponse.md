## SearchResponse

**Syntax:**
```rs
struct SearchResponse {
    #[serde(default)]
    result: Vec<SearchResult>,
}
```

**Description:**
Represents the response payload returned from a vector search operation. It encapsulates the list of matching results and handles missing fields gracefully via Serde defaults to prevent deserialization errors.

**Example:**
```rs
// Deserialize JSON into SearchResponse
let resp: SearchResponse = serde_json::from_str(json_input)?;
for item in &resp.result {
    println!("Matched: {}", item.id);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearchResult](SearchResult.md)
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
<!-- OMEN:SEE_ALSO:END -->
