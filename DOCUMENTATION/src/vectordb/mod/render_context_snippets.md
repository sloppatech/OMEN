## render_context_snippets

**Syntax:**
```rs
pub fn render_context_snippets(&self, hits: &[MemoryHit]) -> String;
```

**Description:**
Formats a list of vector search results into a human-readable string containing relevant past context. It truncates long text snippets and includes metadata such as session ID, role, and similarity score for each hit.

**Parameters:**
- `hits` — A slice of `MemoryHit` objects representing the retrieved search results to be formatted.

**Returns:**
A formatted string listing the top N relevant context snippets (where N is defined by `self.cfg.top_k`), or an empty string if no hits are provided.

**Example:**
```rs
// Given hits with scores and text, this returns:
// Relevant past context (vector search):
// 1. [sess_001 | user | 0.952] The system is initialized...
// 2. [sess_001 | assistant| 0.841] Ready to process request…
let output = context.render_context_snippets(&results);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [new](new.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
<!-- OMEN:SEE_ALSO:END -->
