## RefreshIndexResults

**Syntax:**
```rs
pub struct RefreshIndexResults {
    compute: Vec<PathAndCacheKey>,
    del: Vec<PathAndCacheKey>,
    add_tag: Vec<PathAndCacheKey>,
    remove_tag: Vec<PathAndCacheKey>,
}
```

**Description:**
Represents the results of a codebase index refresh operation, categorizing changes by their type. It separates paths into those requiring computation, deletion, or tag modifications.

**Fields:**
- `compute` — List of path and cache keys that require re-computation.
- `del` — List of path and cache keys to be deleted from the index.
- `add_tag` — List of path and cache keys where tags should be added.
- `remove_tag` — List of path and cache keys where tags should be removed.

**Example:**
```rs
let results = refresh_index(&codebase);
println!("Items to compute: {}", results.compute.len());
println!("Items to delete: {}", results.del.len());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PathAndCacheKey](PathAndCacheKey.md)
- [remove_tag](remove_tag.md)
- [add_tag](add_tag.md)
- [IndexState](IndexState.md)
- [load](load.md)
- [compute_diff](compute_diff.md)
- [compute_cache_key](compute_cache_key.md)
- [CodebaseIndexer](CodebaseIndexer.md)
<!-- OMEN:SEE_ALSO:END -->
