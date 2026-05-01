## add_tag

**Syntax:**
```rs
pub async fn add_tag(&self, client: &Client, path: &str, cache_key: &str) -> Result<()>
```

**Description:**
Asynchronously records or updates artifact metadata in the database catalog table. It handles conflicts by updating existing entries with new cache keys and modification times if the artifact ID and path match an existing record.

**Parameters:**
- `client` — The active database client connection used to execute the query.
- `path` — The file system path of the artifact to index.
- `cache_key` — A unique identifier representing the current cache state of the artifact.

**Returns:**
A result indicating whether the database operation succeeded or failed.

**Example:**
```rs
// Register a new artifact version in the catalog
codebase.add_tag(&db_client, "/src/indexer.rs", "cache_0x123").await?;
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
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
