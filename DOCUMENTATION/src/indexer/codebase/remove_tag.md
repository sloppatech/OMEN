## remove_tag

**Syntax:**
```rs
pub async fn remove_tag(&self, client: &Client, path: &str) -> Result<()>
```

**Description:**
Asynchronously removes a tag entry from the `index_catalog` table by deleting the record matching the specified path and artifact ID for the current schema.

**Parameters:**
- `client` — A reference to the database client used to execute the deletion query.
- `path` — The string path of the tag entry to be removed.

**Returns:**
Description of the return value (functions only).
- `Ok(())` — Indicates the tag was successfully deleted or no matching record existed.
- `Err` — Returns an error if the database query fails.

**Example:**
```rs
// minimal usage example
let result = codebase.remove_tag(&client, "/path/to/artifact").await?;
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
