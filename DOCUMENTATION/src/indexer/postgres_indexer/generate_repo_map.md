## generate_repo_map

**Syntax:**
```rs
async fn generate_repo_map(&self) -> Result<String, DomainError>
```

**Description:**
Executes a database query to retrieve distinct file paths associated with the current artifact and constructs a newline-separated string containing those paths. This method is used to generate a repository map for indexing purposes.

**Parameters:**
- None (uses `&self` to access schema, client, and artifact_id).

**Returns:**
A `Result<String>` containing the formatted list of file paths on success, or a `DomainError::Fatal` if the database query fails.

**Example:**
```rs
// Usage within an async function context
let repo_content = indexer.generate_repo_map().await?;
println!("Repository map:\n{}", repo_content);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [client](client.md)
- [PostgresIndexer](PostgresIndexer.md)
- [connect](connect.md)
- [scan_files](scan_files.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
- [search_symbol](search_symbol.md)
- [is_indexed](is_indexed.md)
<!-- OMEN:SEE_ALSO:END -->
