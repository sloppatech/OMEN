## point_id_uses_payload_id_when_present

**Syntax:**
```rs
fn point_id_uses_payload_id_when_present() { ... }
```

**Description:**
Verifies that VectorDb generates consistent point IDs when a payload contains an ID field, regardless of text content differences. Ensures the generated ID is a valid UUID format.

**Parameters:**
None (this is a test function)

**Returns:**
No return value (test assertion verifies behavior)

**Example:**
```rs
// Test verifies point_id_for_payload uses payload ID when present:
let payload = serde_json::json!({"id":"docs:global:fpc:rtl/sysutils.html:0","text":"A"});
let id1 = VectorDb::point_id_for_payload("some text", &payload);
let id2 = VectorDb::point_id_for_payload("different text", &payload);
assert_eq!(id1, id2); // IDs are equal despite different text input
```

**Notes:**
- This test ensures deterministic point ID generation when payload contains an explicit ID field
- The generated UUID can be parsed with `Uuid::parse_str()` for validation

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VectorDb](VectorDb.md)
- [point_id_for_payload](point_id_for_payload.md)
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
<!-- OMEN:SEE_ALSO:END -->
