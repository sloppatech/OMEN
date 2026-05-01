## index_codebase

**Syntax:**
```rs
async fn index_codebase(&self) -> Result<(), DomainError>
```

**Description:**
Performs a complete indexing cycle by scanning local files, computing differences against the stored database state, and applying necessary tag updates. Updates internal application state upon successful completion or returns an error on failure.

**Returns:**
Returns `Ok(())` if all file operations and database synchronizations complete successfully; otherwise returns a `DomainError` describing the fatal failure point during scanning or indexing logic.

**Example:**
```rs
// Assuming `indexer_instance` is a valid struct instance implementing this method
let result = indexer_instance.index_codebase().await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [client](client.md)
- [scan_files](scan_files.md)
- [PostgresIndexer](PostgresIndexer.md)
- [connect](connect.md)
- [search_codebase](search_codebase.md)
- [search_symbol](search_symbol.md)
- [generate_repo_map](generate_repo_map.md)
- [is_indexed](is_indexed.md)
<!-- OMEN:SEE_ALSO:END -->
