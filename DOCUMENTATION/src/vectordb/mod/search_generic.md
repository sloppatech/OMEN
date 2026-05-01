## search_generic

**Syntax:**
```rs
pub async fn search_generic(
    &self, 
    query: &str, 
    limit: usize, 
    filter: Option<serde_json::Value>
) -> Result<Vec<GenericHit>>
```

**Description:**
Performs a vector similarity search against the configured Qdrant collection using an LLM-generated embedding for the provided query. Returns up to `limit` matching items filtered by optional JSON criteria, or an empty list if the search is disabled or the query is empty.

**Parameters:**
- `query` — The text string to generate an embedding from and search against.
- `limit` — The maximum number of results to return (automatically clamped between 1 and 50).
- `filter` — An optional JSON value used to restrict the search scope within Qdrant.

**Returns:**
A vector of `GenericHit` objects containing the similarity score, extracted text content, and full payload for each match found. Returns an empty vector immediately if the database is disabled or the input query is whitespace-only.

**Example:**
```rs
// Search for documents related to "machine learning" with a max result count of 10
let hits = db.search_generic("machine learning", 10, None).await?;
for hit in hits {
    println!("Score: {}, Text: {}", hit.score, hit.text);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GenericHit](GenericHit.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [SearchResponseGeneric](SearchResponseGeneric.md)
- [MemoryHit](MemoryHit.md)
<!-- OMEN:SEE_ALSO:END -->
