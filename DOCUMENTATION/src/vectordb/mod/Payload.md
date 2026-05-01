## Payload

**Syntax:**
```rs
struct Payload {
    text: Option<String>,
    role: Option<String>,
    session_id: Option<String>,
}
```

**Description:**
Represents a payload structure containing optional metadata for vector database entries, including message content, user role, and session context. All fields default to `None` if not provided.

**Parameters:**
- `text` — The content of the message or data entry (optional).
- `role` — The role associated with the entry (e.g., "user", "assistant").
- `session_id` — Identifier for the current session context.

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
