## qdrant_point_id

**Syntax:**
```rs
fn qdrant_point_id(key: &str) -> String
```

**Description:**
Generates a deterministic Qdrant point ID from a string key using UUID version 5. This ensures idempotent upserts by mapping the same input keys to identical IDs.

**Parameters:**
- `key` — The input string used as the seed for generating the UUID. Whitespace is trimmed before processing.

**Returns:**
A string representation of the generated UUIDv5, formatted according to Qdrant's requirement for point identifiers.

**Example:**
```rs
// Generates a consistent ID for "user_123" regardless of how many times it is called
let id = qdrant_point_id("user_123"); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
<!-- OMEN:SEE_ALSO:END -->
