## search

**Syntax:**
```rs
pub async fn search(&self, query: &str) -> Result<Vec<MemoryHit>>
```

**Description:**
Performs a semantic vector search against the Qdrant collection using the provided query string. It returns a list of `MemoryHit` objects containing matching text snippets and metadata, or an empty list if embedding is disabled or no matches are found.

**Parameters:**
- `query` — The input string used to generate the embedding for similarity comparison.

**Returns:**
A `Result` containing a vector of `MemoryHit` structures on success, or an error describing HTTP failures or missing embeddings.

**Example:**
```rs
// Minimal usage example
let hits = db.search("How do I reset my password?").await?;
for hit in hits {
    println!("Match: {} (score: {})", hit.text, hit.score);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [SearchResponse](SearchResponse.md)
- [GenericHit](GenericHit.md)
<!-- OMEN:SEE_ALSO:END -->
