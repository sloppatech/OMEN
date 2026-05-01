## connect

**Syntax:**
```rs
pub async fn connect(url: &str, schema: &str, artifact_id: &str) -> Result<Self, DomainError>
```

**Description:**
Establishes an asynchronous connection to a PostgreSQL database using the provided URL and initializes the necessary index tables. It loads the current indexing state from the database or creates it if it does not exist.

**Parameters:**
- `url` — The PostgreSQL connection string used to establish the link.
- `schema` — The name of the database schema where index tables are located.
- `artifact_id` — A unique identifier for the specific artifact being indexed, used in state tracking.

**Returns:**
A `Result` containing a new instance of `Self` (the indexer struct) on success, or a `DomainError` if the connection fails or initialization encounters a fatal error.

**Example:**
```rs
let result = PostgresIndexer::connect("postgres://localhost", "public", "artifact-123").await;
match result {
    Ok(indexer) => indexer.start_indexing().await,
    Err(e) => eprintln!("Failed to connect: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [client](client.md)
- [PostgresIndexer](PostgresIndexer.md)
- [scan_files](scan_files.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
- [search_symbol](search_symbol.md)
- [generate_repo_map](generate_repo_map.md)
- [is_indexed](is_indexed.md)
<!-- OMEN:SEE_ALSO:END -->
