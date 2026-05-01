## search_symbol

**Syntax:**
```rs
async fn search_symbol(&self, name: &str) -> Result<Vec<String>, DomainError>
```

**Description:**
Performs a symbol lookup in the codebase index, first attempting an exact match and falling back to case-insensitive partial matching if no direct hit is found. The operation requires the index to be built beforehand; otherwise, it returns a fatal error.

**Parameters:**
- `name` — The name of the symbol or substring to search for.

**Returns:**
A vector of strings containing matching symbol identifiers on success, or a `DomainError` if the index has not been initialized.

**Example:**
```rs
// Search for "HttpClient" in the built index
let results = indexer.search_symbol("Httpclient").await?;
println!("Found {} matches", results.len());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexData](IndexData.md)
- [IndexerAdapter](IndexerAdapter.md)
- [new](new.md)
- [scan_directory](scan_directory.md)
- [extract_symbols](extract_symbols.md)
- [build_repo_map](build_repo_map.md)
- [compute_cache_key](compute_cache_key.md)
- [index_codebase](index_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
