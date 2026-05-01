## upsert_text

**Syntax:**
```rs
pub async fn upsert_text(&self, session_id: &str, role: &str, text: &str) -> Result<()>
```

**Description:**
Asynchronously indexes a chat message into the vector database (Qdrant) after generating its embedding, provided configuration constraints are met. If the feature is disabled or the text is too short/empty, the function returns immediately without error.

**Parameters:**
- `session_id` — The unique identifier for the current conversation session.
- `role` — The role of the speaker (e.g., "user" or "assistant") associated with the message.
- `text` — The content of the message to be indexed.

**Returns:**
A `Result<()>` indicating success, or an error if the HTTP request to Qdrant fails.

**Example:**
```rs
// Minimal usage example in a hypothetical async context
let result = vector_db.upsert_text("sess_123", "user", "Hello, how are you?").await;
match result {
    Ok(()) => println!("Message indexed successfully."),
    Err(e) => eprintln!("Indexing failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
- [qdrant_point_id](qdrant_point_id.md)
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
<!-- OMEN:SEE_ALSO:END -->
