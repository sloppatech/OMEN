## compute_diff

**Syntax:**
```rs
pub fn compute_diff(
    &self,
    current_files: &HashMap<String, PathAndCacheKey>,
) -> RefreshIndexResults
```

**Description:**
Computes the difference between current filesystem state and the cataloged index to determine what operations are required for a refresh. Returns four categorized lists of files that need processing.

**Parameters:**
- `current_files` — A HashMap mapping file paths to their cached metadata (PathAndCacheKey) representing the current filesystem state

**Returns:**
`RefreshIndexResults` containing:
- `compute` — Files requiring full recomputation
- `del` — Cataloged files no longer present in current_files
- `add_tag` — New or updated files that already exist in global_cache
- `remove_tag` — Files to be removed from the tag catalog

**Example:**
```rs
let results = indexer.compute_diff(&current_file_map);
// results.compute, results.del, results.add_tag, results.remove_tag
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PathAndCacheKey](PathAndCacheKey.md)
- [RefreshIndexResults](RefreshIndexResults.md)
- [new](new.md)
- [remove_tag](remove_tag.md)
- [add_tag](add_tag.md)
- [IndexState](IndexState.md)
- [load](load.md)
- [compute_cache_key](compute_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
