## point_id_for_payload

**Syntax:**
```rs
fn point_id_for_payload(text: &str, payload: &serde_json::Value) -> String;
```

**Description:**
Determines the unique identifier string for a Qdrant point by checking if a stable `id` exists in the provided JSON payload. If an empty or non-string `id` is found in the payload, it generates a default ID based on the input text.

**Parameters:**
- `text` — The source text used to generate a fallback unique identifier if no stable ID is present.
- `payload` — A JSON value containing metadata; expects an optional string field named "id".

**Returns:**
A String representing the final point identifier, either extracted from the payload or generated via `qdrant_point_id`.

**Example:**
```rs
// If "id" is present and valid:
let id = point_id_for_payload("some_text", &json!({"id": "custom-123"})); 
// Returns "custom-123"

// If "id" is missing or empty:
let id = point_id_for_payload("unique_vector_data", &json!({}));
// Returns the result of Self::qdrant_point_id("unique_vector_data")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [qdrant_point_id](qdrant_point_id.md)
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
<!-- OMEN:SEE_ALSO:END -->
