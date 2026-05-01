## ensure_collection

**Syntax:**
```rs
async fn ensure_collection(&self, vector_dim: usize) -> Result<()>
```

**Description:**
Ensures that a collection with the specified dimension exists on the Qdrant server. It attempts to retrieve the collection first and creates it if missing or returns success immediately if it already exists.

**Parameters:**
- `vector_dim` — The number of dimensions (size) for the vector field in the collection.

**Returns:**
`Result<()>` indicating success or failure; returns an error containing HTTP status and response text if creation fails for reasons other than "already exists".

**Example:**
```rs
// Minimal usage example ensuring a collection with 1536 dimensions
let result = client.ensure_collection(1536).await?;
if let Err(e) = result {
    eprintln!("Collection setup failed: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [collection_url](collection_url.md)
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [health_check](health_check.md)
<!-- OMEN:SEE_ALSO:END -->
