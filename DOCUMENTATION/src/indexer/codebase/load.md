## load

**Syntax:**
```rs
pub async fn load(client: &Client, schema: &str, artifact_id: &str) -> Result<Self>
```

**Description:**
Asynchronously queries the database to retrieve index and global cache entries associated with a specific artifact. It constructs a `Self` instance populated by results from the `index_catalog` and `global_cache` tables within the specified schema.

**Parameters:**
- `client` — A reference to the database client used for executing queries.
- `schema` — The name of the database schema containing the catalog and cache tables.
- `artifact_id` — The unique identifier used to filter rows for both tables.

**Returns:**
A `Result<Self>` containing a new instance initialized with `tag_catalog` (mapping paths to cache keys) and `global_cache` (mapping cache keys to paths), or an error if the query fails.

**Example:**
```rs
let result = load(&db_client, "my_schema", "art-123").await?;
// Use 'result' containing the loaded catalogs.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PathAndCacheKey](PathAndCacheKey.md)
- [new](new.md)
- [RefreshIndexResults](RefreshIndexResults.md)
- [IndexState](IndexState.md)
- [compute_diff](compute_diff.md)
- [compute_cache_key](compute_cache_key.md)
- [CodebaseIndexer](CodebaseIndexer.md)
- [init_tables](init_tables.md)
<!-- OMEN:SEE_ALSO:END -->
