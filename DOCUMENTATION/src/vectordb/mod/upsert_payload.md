## upsert_payload

**Syntax:**
```rs
pub async fn upsert_payload(
    &self, 
    text: &str, 
    payload: serde_json::Value
) -> Result<(), anyhow::Error>
```

**Description:**
Asynchronously inserts or updates a vector point in the Qdrant database by generating embeddings for the provided text and attaching the given JSON payload. The operation skips execution if the feature is disabled, the text is too short, or empty.

**Parameters:**
- `text` — The string content to be indexed; used to generate the embedding vector.
- `payload` — A `serde_json::Value` containing metadata associated with the point.

**Returns:**
- `Ok(())` if the upsert succeeds or is skipped due to configuration constraints.
- `Err(anyhow::Error)` if HTTP communication fails or the Qdrant server returns a non-success status code.

**Example:**
```rs
// Minimal usage example within an async context
let payload = json!({"author": "Alice", "category": "tech"});
match db.upsert_payload("Qdrant is a vector database", payload).await {
    Ok(_) => println!("Payload upserted successfully."),
    Err(e) => eprintln!("Upsert failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [point_id_for_payload](point_id_for_payload.md)
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
<!-- OMEN:SEE_ALSO:END -->
