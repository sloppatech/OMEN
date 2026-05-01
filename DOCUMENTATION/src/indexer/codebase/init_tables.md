## init_tables

**Syntax:**
```rs
pub async fn init_tables(&self, client: &Client) -> Result<()>
```

**Description:**
Asynchronously creates the necessary database schema tables and indexes for the codebase indexer if they do not already exist. It sets up storage for artifacts, cache metadata, file chunks, code symbols, references, and imports within a user-defined schema.

**Parameters:**
- `self` — The instance of the indexer struct containing the target schema name.
- `client` — A database client used to execute the table creation commands.

**Returns:**
`Result<()>` indicating success or failure of the initialization process.

**Example:**
```rs
let client = get_db_client().await?;
indexer.init_tables(&client).await?;
// Tables are now ready for indexing operations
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
