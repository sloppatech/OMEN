## CodebaseIndexer

**Syntax:**
```rs
pub struct CodebaseIndexer {
    schema: String,
    artifact_id: String,
}
```

**Description:**
Represents the configuration for indexing a codebase, holding the target database schema name and the unique identifier of the associated artifact.

**Parameters:**
- `schema` — The name of the database schema used to store index data.
- `artifact_id` — A unique string identifier corresponding to the specific software artifact being indexed.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PathAndCacheKey](PathAndCacheKey.md)
- [RefreshIndexResults](RefreshIndexResults.md)
- [IndexState](IndexState.md)
- [load](load.md)
- [compute_diff](compute_diff.md)
- [compute_cache_key](compute_cache_key.md)
- [new](new.md)
- [init_tables](init_tables.md)
<!-- OMEN:SEE_ALSO:END -->
