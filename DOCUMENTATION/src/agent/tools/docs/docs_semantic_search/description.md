## description

**Syntax:**
```rs
pub fn description(&self) -> &str
```

**Description:**
Returns a concise text describing the agent's semantic search capability, which indexes ingested Rust documentation in Qdrant. This method serves as a hybrid retrieval companion to standard `docs_search`.

**Parameters:**
- None

**Example:**
```rs
let desc = agent.description();
// Output: "Semantic search over ingested Rust docs stored in Qdrant (hybrid retrieval companion to docs_search)."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsSemanticSearchTool](DocsSemanticSearchTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
