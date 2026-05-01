## refresh

**Syntax:**
```rs
pub async fn refresh(&self, client: &Client, current_files: HashMap<String, PathAndCacheKey>) -> Result<RefreshIndexResults>
```

**Description:**
Synchronizes the index with the current state of files by computing differences and applying necessary changes to delete removed files and update tags accordingly.

**Parameters:**
- `client` — The client used for database operations (file storage, tagging)
- `current_files` — A HashMap mapping file paths to their PathAndCacheKey metadata representing the current filesystem state

**Returns:**
RefreshIndexResults containing information about deleted items, removed tags, and added tags after synchronization completes.

**Example:**
```rs
// Minimal usage example
let results = codebase.refresh(&client, current_files).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PathAndCacheKey](PathAndCacheKey.md)
- [RefreshIndexResults](RefreshIndexResults.md)
- [IndexState](IndexState.md)
- [load](load.md)
- [compute_diff](compute_diff.md)
- [delete_file](delete_file.md)
- [remove_tag](remove_tag.md)
- [add_tag](add_tag.md)
<!-- OMEN:SEE_ALSO:END -->
