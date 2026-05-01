## search_symbol

**Syntax:**
```rs
async fn search_symbol(&self, name: &str) -> Result<Vec<String>, DomainError>
```

**Description:**
Executes an asynchronous query to the PostgreSQL indexer database to find symbols matching a given name. It retrieves up to 50 results containing file path, line number, symbol name, and kind for a specific artifact.

**Parameters:**
- `name` — The substring used to search for matching symbol names (case-insensitive).

**Returns:**
A vector of formatted strings representing found symbols in the format `path:line:symbol_name (kind)`. Returns an error if the database query fails.

**Example:**
```rs
// Usage example
let results = indexer.search_symbol("main").await?;
for result in results {
    println!("{}", result);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [client](client.md)
- [PostgresIndexer](PostgresIndexer.md)
- [connect](connect.md)
- [scan_files](scan_files.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
- [generate_repo_map](generate_repo_map.md)
- [is_indexed](is_indexed.md)
<!-- OMEN:SEE_ALSO:END -->
