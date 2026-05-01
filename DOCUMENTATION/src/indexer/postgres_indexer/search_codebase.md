## search_codebase

**Syntax:**
```rs
async fn search_codebase(&self, query: &str, limit: usize) -> Result<Vec<String>, DomainError>
```

**Description:**
Executes a full-text search against indexed code chunks in the configured PostgreSQL schema for a specific artifact. Returns formatted results containing file paths, line numbers, and content snippets matching the query ordered by relevance.

**Parameters:**
- `query` — The text string to search for within the indexed content using simple text search.
- `limit` — The maximum number of results to retrieve from the database.

**Returns:**
A vector of strings formatted as "path:line_number:content" on success, or a DomainError if the database query execution fails.

**Example:**
```rs
let matches = indexer.search_codebase("implementation details", 10).await?;
for result in matches {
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
- [search_symbol](search_symbol.md)
- [generate_repo_map](generate_repo_map.md)
- [is_indexed](is_indexed.md)
<!-- OMEN:SEE_ALSO:END -->
