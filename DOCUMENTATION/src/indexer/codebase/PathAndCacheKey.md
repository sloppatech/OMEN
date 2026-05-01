## PathAndCacheKey

**Syntax:**
```rs
pub struct PathAndCacheKey {
    pub path: String,
    pub cache_key: String,
}
```

**Description:**
Represents a file path paired with its associated cache key for the codebase indexer.

**Example:**
```rs
let entry = PathAndCacheKey {
    path: "src/main.rs".to_string(),
    cache_key: "abc123".to_string()
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RefreshIndexResults](RefreshIndexResults.md)
- [IndexState](IndexState.md)
- [load](load.md)
- [compute_diff](compute_diff.md)
- [compute_cache_key](compute_cache_key.md)
- [CodebaseIndexer](CodebaseIndexer.md)
- [new](new.md)
- [init_tables](init_tables.md)
<!-- OMEN:SEE_ALSO:END -->
