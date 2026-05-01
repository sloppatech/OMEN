## SearchResponseGeneric

**Syntax:**
```rs
struct SearchResponseGeneric {
    #[serde(default)]
    result: Vec<SearchResultGeneric>,
}
```

**Description:**
Represents a generic search response from the VectorDB containing an array of search results. The `result` field uses serde's default attribute to handle missing data gracefully during serialization/deserialization.

**Parameters:**
- N/A (Struct definition, not a function)

**Returns:**
- N/A (Struct definition, not a function)

**Example:**
```rs
// Creating and using SearchResponseGeneric
let response = SearchResponseGeneric {
    result: vec![
        SearchResultGeneric { score: 0.95, id: "doc1" },
        SearchResultGeneric { score: 0.87, id: "doc2" },
    ],
};

// Serde serialization handles missing results automatically
let json = serde_json::to_string(&response)?; // {"result": [...]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearchResultGeneric](SearchResultGeneric.md)
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
<!-- OMEN:SEE_ALSO:END -->
