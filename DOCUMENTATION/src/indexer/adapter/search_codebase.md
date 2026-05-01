## search_codebase

**Syntax:**
```rs
async fn search_codebase(&self, query: &str, limit: usize) -> Result<Vec<String>, DomainError>
```

**Description:**
Performs a case-insensitive text search across all indexed files in the codebase. Returns a list of matching lines formatted as `path:line_number:content`, or an error if the index has not been built.

**Parameters:**
- `query` — The search string to look for within file contents and line content.
- `limit` — The maximum number of result lines to return before stopping the iteration.

**Returns:**
A vector of formatted strings representing matching lines, or a `DomainError::Fatal` if the index is not built.

**Example:**
```rs
let results = searcher.search_codebase("function", 10).await?;
// results might contain: "src/parser.rs:42: pub fn parse() { ..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [IndexData](IndexData.md)
- [IndexerAdapter](IndexerAdapter.md)
- [scan_directory](scan_directory.md)
- [extract_symbols](extract_symbols.md)
- [build_repo_map](build_repo_map.md)
- [compute_cache_key](compute_cache_key.md)
- [index_codebase](index_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
