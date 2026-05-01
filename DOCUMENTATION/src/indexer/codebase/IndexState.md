## IndexState

**Syntax:**
```rs
pub struct IndexState {
    pub tag_catalog: HashMap<String, PathAndCacheKey>,
    pub global_cache: HashMap<String, PathAndCacheKey>,
}
```

**Description:**
Represents the current state of an index containing mappings for tags and a global cache. It stores associations between string identifiers and their corresponding path and cache keys.

**Parameters:**
- `tag_catalog` — A hash map holding the catalog of tags mapped to their paths and cache keys.
- `global_cache` — A hash map holding the global cache entries mapped by string identifier.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PathAndCacheKey](PathAndCacheKey.md)
- [RefreshIndexResults](RefreshIndexResults.md)
- [load](load.md)
- [compute_diff](compute_diff.md)
- [compute_cache_key](compute_cache_key.md)
- [CodebaseIndexer](CodebaseIndexer.md)
- [new](new.md)
- [init_tables](init_tables.md)
<!-- OMEN:SEE_ALSO:END -->
