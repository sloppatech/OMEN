## collection_url

**Syntax:**
```rs
fn collection_url(&self) -> String
```

**Description:**  
Generates the full URL path for accessing a specific Qdrant collection by combining the base server URL with the collection identifier.

**Parameters:**
- `&self` — The instance containing configuration data (`qdrant_url` and `collection`)

**Returns:**  
A formatted string containing the complete HTTP(S) endpoint for the collection (e.g., "http://localhost:6333/collections/my_collection")

**Example:**
```rs
// Given config with qdrant_url="https://qdrant.io/" and collection="products"
let url = db.collection_url(); 
// Result: "https://qdrant.io/collections/products"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [ensure_collection](ensure_collection.md)
- [health_check](health_check.md)
<!-- OMEN:SEE_ALSO:END -->
