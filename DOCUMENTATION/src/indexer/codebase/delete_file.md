## delete_file

**Syntax:**
```rs
pub async fn delete_file(&self, client: &Client, path: &str) -> Result<()>
```

**Description:**
Removes all records associated with a specific file path from the index catalog and related tables (chunks, code symbols, symbol refs) within the current schema. This function executes multiple database queries to ensure data consistency across the codebase indexing system.

**Parameters:**
- `client` — A reference to the PostgreSQL client used to execute SQL commands.
- `path` — The file path string identifying the file entries to be deleted from the database.

**Returns:**
A `Result<()>` indicating success or containing an error if any of the deletion queries fail.

**Example:**
```rs
// Assuming 'self' is a valid Codebase instance and 'client' is initialized
let result: Result<()> = codebase.delete_file(&db_client, "/src/main.rs").await;
if let Err(e) = result {
    eprintln!("Failed to delete file entries: {}", e);
}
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
