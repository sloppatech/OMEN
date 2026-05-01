## new

**Syntax:**
```rs
pub fn new(schema: String, artifact_id: String) -> Self
```

**Description:**
Creates a new instance of the indexer codebase struct with the specified schema and artifact identifier. This constructor initializes all required fields for the codebase object.

**Parameters:**
- `schema` — The database or data model schema definition as a string
- `artifact_id` — Unique identifier for this artifact within the system

**Returns:**
A new instance of Self (the indexer codebase struct) initialized with provided values

**Example:**
```rs
let cb = Codebase::new("schema_v1".to_string(), "my-artifact-001".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PathAndCacheKey](PathAndCacheKey.md)
- [RefreshIndexResults](RefreshIndexResults.md)
- [IndexState](IndexState.md)
- [load](load.md)
- [compute_diff](compute_diff.md)
- [compute_cache_key](compute_cache_key.md)
- [CodebaseIndexer](CodebaseIndexer.md)
- [init_tables](init_tables.md)
<!-- OMEN:SEE_ALSO:END -->
